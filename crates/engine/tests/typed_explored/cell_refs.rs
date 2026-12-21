//! The explored worlds of the functions in `engine_typed::cell_refs`: what each takes, which callees answer made-up words and
//! the constants it reads.

use super::explore::Arg::{Float, Object, Of, Small, Word};
use super::worlds;

worlds! {
    fn_005f3a20: 0x005f_3a20, [Object(0), Object(1)], floats: true,
        answers: [0x0043_b2b0, 0x0040_6d00, 0x00a3_07c0, 0x0040_4dc0, 0x0041_3f40, 0x005f_38d0, 0x0048_af40, 0x00ec_7ec0, 0x0040_6d30, 0x0044_a670, 0x005f_3870, 0x00ec_a6d3, 0x005f_4b70, 0x0043_b9d0, 0x005f_2820, 0x0046_16c0, 0x00ad_8050, 0x00ec_a573, 0x00aa_13e0, 0x005f_21c0, 0x0043_81b0, 0x005f_4d00, 0x005f_3780, 0x00ec_408c],
        data: [(0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000), (0x0101_db88, 0x0000_0000), (0x0101_db8c, 0x403e_0000), (0x0104_84f0, 0x0000_0000), (0x0104_84f4, 0x406f_4000), (0x0109_b220, 0x0000_0000)];
    bg_auto_water_gather_line_segments: 0x0049_c930, [Object(0)], floats: true,
        answers: [0x0054_6fb0, 0x0049_f1c0, 0x0084_54f0, 0x0053_5b90, 0x0049_f640, 0x0049_f690, 0x0049_f1f0, 0x0049_ef60, 0x006b_9a10, 0x0049_f210, 0x0049_f510, 0x0049_f190, 0x0053_6d80, 0x0049_f560, 0x0049_f670],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_5f5c, 0xff7f_ffff), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff)];
    bg_auto_water_generate_polygons: 0x0049_db60, [Object(0)], floats: true,
        answers: [0x0049_f1c0, 0x0049_f210, 0x0049_f3c0, 0x0049_e2f0, 0x0049_f270, 0x0054_6fb0, 0x0053_5b30, 0x00c4_cba0, 0x00c4_cf00, 0x00c4_cf80, 0x0076_b660, 0x0049_e3e0, 0x0049_eed0, 0x0049_f590],
        data: [(0x0101_3ea4, 0x3c23_d70a), (0x0101_5f5c, 0xff7f_ffff), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff)];
    bg_auto_water_generate_placeable_water: 0x0049_e410, [Object(0)], floats: true,
        answers: [0x0054_6fb0, 0x0053_5b30, 0x0043_8170, 0x00a5_b950, 0x0043_81b0, 0x0055_a2f0, 0x00aa_13e0, 0x00b6_abb0, 0x0043_9410, 0x00b5_7e30, 0x0049_ec80, 0x0054_7770, 0x0058_0130, 0x0057_5690, 0x00b4_e150, 0x00c3_7ec0, 0x0040_8840, 0x00c3_5e00, 0x004a_ddc0, 0x00c4_6970, 0x0043_9920, 0x00a5_9c60, 0x0054_8230, 0x0048_4490, 0x0056_c8f0, 0x0049_e3e0, 0x0049_f590],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_5f5c, 0xff7f_ffff), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff)];
    fn_0049eed0: 0x0049_eed0, [Object(0), Object(1)], floats: true,
        answers: [0x00c4_e0a0],
        data: [];
    bg_auto_water_which_cell_edge: 0x0049_ef60, [Object(0), Float, Float, Float], floats: true,
        answers: [0x0054_6fb0, 0x0053_5b30],
        data: [];
    fn_0049f7d0: 0x0049_f7d0, [Object(0), Word, Word, Word], floats: false,
        answers: [],
        data: [];
    fn_005548a0: 0x0055_48a0, [Small], floats: false,
        answers: [0x0045_43c0, 0x0055_4960],
        data: [];
    fn_00545560: 0x0054_5560, [Object(0), Object(1)], floats: false,
        answers: [0x005a_e3d0],
        data: [];
    fn_00545590: 0x0054_5590, [Object(0), Object(1)], floats: false,
        answers: [0x0090_5330],
        data: [];
    fn_005456b0: 0x0054_56b0, [Object(0), Object(1)], floats: false,
        answers: [0x005a_e3d0],
        data: [];
    fn_005456e0: 0x0054_56e0, [Object(0), Object(1)], floats: false,
        answers: [0x0090_5330],
        data: [];
    fn_00559a70: 0x0055_9a70, [Object(0), Object(1)], floats: false,
        answers: [],
        data: [];
    fn_004dc120: 0x004d_c120, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    fn_004dc360: 0x004d_c360, [], floats: true,
        answers: [0x00b6_31d0, 0x00ec_25e0, 0x0070_2330, 0x004d_c560, 0x004d_c590, 0x004d_c540, 0x00e7_3eb0, 0x004d_c330, 0x00a6_2030, 0x00b5_78a0, 0x00c5_2520, 0x004d_c5c0, 0x004d_c650, 0x0070_2250, 0x0070_22c0, 0x0070_53f0],
        data: [(0x00fd_f2a4, 0x00d8_1280), (0x00fd_f2e8, 0x00d8_12d2), (0x00fd_f2ec, 0x00d8_12e4), (0x00fd_f310, 0x00d8_12be), (0x0101_de30, 0x0000_0000), (0x0101_de34, 0x3fe8_0000)];
    fn_004dc710: 0x004d_c710, [Word], floats: true,
        answers: [0x004d_ce30, 0x004d_cdb0, 0x004d_c330, 0x004d_cbe0, 0x0040_8840, 0x00b4_f710],
        data: [(0x00fd_f2b0, 0x00d8_12aa), (0x0101_6408, 0x4000_0000), (0x0101_640c, 0x3f84_7ae1), (0x0102_1790, 0x6000_0000), (0x0102_1794, 0x3ff5_5555), (0x0102_1798, 0x0000_0000), (0x0102_179c, 0x3ff4_0000)];
    fn_004dcef0: 0x004d_cef0, [], floats: true,
        answers: [0x004d_d130, 0x00ec_408c],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_e568, 0x0000_0000), (0x0101_e56c, 0x406f_e000), (0x0102_17d0, 0x0000_0000), (0x0102_17d4, 0x40ef_ffe0)];
    fn_004dd150: 0x004d_d150, [Float, Float], floats: true,
        answers: [0x00ec_9ac0],
        data: [];
    fn_004dd2c0: 0x004d_d2c0, [Word, Object(0), Object(1), Object(2)], floats: false,
        answers: [0x00ec_61c0, 0x0040_3d30, 0x004d_d270, 0x004d_d2a0],
        data: [(0x00fd_f0a8, 0x00d8_0f32), (0x00fd_f0ac, 0x00d8_0f40), (0x00fd_f0b0, 0x00d8_0f52)];
    fn_004de100: 0x004d_e100, [], floats: true,
        answers: [0x004d_d2c0, 0x004d_d2a0, 0x00ec_9d4a, 0x00ec_408c],
        data: [(0x00fd_f2f0, 0x00d8_12f4), (0x0102_1928, 0x0000_0000), (0x0102_192c, 0x4008_0000)];
    fn_005497c0: 0x0054_97c0, [Object(0), Object(1), Word, Word, Object(2), Of(&[0, 1, 0x6b00, 0x100])], floats: false,
        answers: [0x0042_2120, 0x0041_3f40, 0x0063_3c90, 0x006c_62d0, 0x0045_cec0, 0x00c5_b1c0, 0x008c_7aa0, 0x0054_abd0, 0x0054_a050, 0x0056_9ae0, 0x00c3_9a80, 0x0045_c620, 0x00c3_3cf0, 0x00c3_4890, 0x0054_97a0, 0x00c5_b370],
        data: [];
    fn_0054a070: 0x0054_a070, [Object(0), Object(1), Small, Small], floats: false,
        answers: [0x0054_97a0, 0x0042_1e10, 0x0063_3c90, 0x0066_b0d0, 0x0055_95e0, 0x0055_94e0, 0x0054_97c0, 0x0042_07b0, 0x0042_0bc0, 0x004b_9ba0, 0x0055_9120, 0x0057_c850, 0x0045_cec0, 0x0056_95a0, 0x0054_5960, 0x0056_9ae0, 0x0056_9620, 0x0084_4700, 0x0054_aa80, 0x00c5_b370, 0x0054_5b30, 0x00c3_4890, 0x008c_7aa0, 0x0054_abd0, 0x00c5_b1c0, 0x0054_a050, 0x0054_aa60, 0x0055_96e0, 0x0042_2120, 0x00c5_ae70],
        data: [];
    tes_object_cell_calc_ref_center_point: 0x0054_c030, [Object(0), Object(1)], floats: true,
        answers: [0x0054_1ac0, 0x0040_8840, 0x0041_0220, 0x0057_5830, 0x0054_cfd0],
        data: [(0x0101_62c0, 0x4000_0000), (0x0101_6970, 0x7f7f_ffff), (0x0102_efb8, 0x0000_0000), (0x0102_efbc, 0x40dd_4c00), (0x0102_efc0, 0x454b_2000), (0x0102_efc4, 0x0080_0000)];
    fn_004a3c20: 0x004a_3c20, [Object(0)], floats: false,
        answers: [0x004a_3d00],
        data: [];
    fn_004a3da0: 0x004a_3da0, [Object(0), Object(1)], floats: false,
        answers: [0x004a_3e00, 0x00ec_408c],
        data: [];
    fn_004a3eb0: 0x004a_3eb0, [Object(0), Object(1)], floats: false,
        answers: [0x004a_3e00, 0x00ec_408c],
        data: [];
    fn_004a3f10: 0x004a_3f10, [Object(0), Object(1)], floats: true,
        answers: [],
        data: [];
    fn_004a42a0: 0x004a_42a0, [], floats: false,
        answers: [0x0049_fef0, 0x004a_4650, 0x004a_0490, 0x004e_d900],
        data: [];
    fn_004a4340: 0x004a_4340, [Object(0)], floats: false,
        answers: [0x004a_0370, 0x00c4_edf0, 0x004a_4410, 0x004a_03c0],
        data: [];
    fn_00528110: 0x0052_8110, [Object(0)], floats: false,
        answers: [0x0052_8cb0, 0x0090_6570, 0x0044_cbf0],
        data: [];
    exterior_cell_loader_try_cancel_tasks: 0x0052_81f0, [Object(0)], floats: false,
        answers: [0x0052_8cb0, 0x0090_6570, 0x0052_8870, 0x0044_cbf0],
        data: [];
    fn_00528870: 0x0052_8870, [Object(0), Object(1), Word], floats: false,
        answers: [0x0044_9190, 0x0092_c870, 0x0044_e050, 0x0044_dd60, 0x0040_fca0],
        data: [];
    fn_005289b0: 0x0052_89b0, [Object(0), Object(1)], floats: false,
        answers: [0x0040_fca0],
        data: [];
    fn_00436720: 0x0043_6720, [Object(0)], floats: false,
        answers: [],
        data: [];
    extra_radius_compare: 0x0043_6bd0, [Object(0), Object(1)], floats: true,
        answers: [0x00ec_43fb],
        data: [];
    extra_radiation_compare: 0x0043_6c40, [Object(0), Object(1)], floats: true,
        answers: [0x00ec_43fb],
        data: [];
    grid_cell_array_detach: 0x004b_a6b0, [Object(0), Word, Word], floats: false,
        answers: [0x0055_2bd0],
        data: [];
    fn_0053e290: 0x0053_e290, [Object(0), Word, Word, Object(1), Object(2)], floats: true,
        answers: [0x0053_4080, 0x0053_4050, 0x0053_d2e0, 0x0053_e210],
        data: [(0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6968, 0x0000_0000), (0x0101_696c, 0x40a0_0000)];
    fn_0053f1e0: 0x0053_f1e0, [Object(0), Object(1), Object(2)], floats: true,
        answers: [0x0053_4240],
        data: [(0x0102_e430, 0x0000_0000), (0x0102_e434, 0x4060_0000)];
    fn_00540bc0: 0x0054_0bc0, [Object(0), Word, Word], floats: false,
        answers: [0x00c9_08c0],
        data: [];
    fn_004483a0: 0x0044_83a0, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    fn_004483e0: 0x0044_83e0, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    fn_0043b3b0: 0x0043_b3b0, [Object(0), Object(1)], floats: false,
        answers: [],
        data: [];
    model_loader_output_model_map_contents: 0x0044_3270, [Object(0), Object(1), Small], floats: false,
        answers: [0x0044_c640, 0x0040_6d00, 0x00ec_6130, 0x0040_6f60, 0x0040_37d0, 0x00ec_408c],
        data: [];
    fn_004a4f80: 0x004a_4f80, [Object(0), Word], floats: true,
        answers: [0x004a_5280],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000)];
    fn_004a5040: 0x004a_5040, [Object(0), Word], floats: true,
        answers: [0x004a_6370],
        data: [(0x0101_6248, 0x3f00_0000)];
    fn_004a5100: 0x004a_5100, [Float, Word], floats: true,
        answers: [0x004a_7150, 0x004a_78e0],
        data: [];
    bgs_primitive_sphere_set_radius: 0x004a_78e0, [Object(0), Float], floats: true,
        answers: [0x0040_8840, 0x00a6_7090, 0x004a_5200, 0x00a5_9c60, 0x00a5_a040],
        data: [];
    fn_00567490: 0x0056_7490, [Object(0), Float], floats: true,
        answers: [0x0044_4ed0, 0x00aa_42e0, 0x00aa_54a0, 0x0040_6d00, 0x00ec_a573, 0x0044_0490, 0x00a5_9c60, 0x0093_06d0, 0x0063_3c90, 0x0096_2450, 0x00aa_5610],
        data: [(0x0101_3ea4, 0x3c23_d70a), (0x0101_6408, 0x4000_0000), (0x0101_640c, 0x3f84_7ae1), (0x0101_7b78, 0x4120_0000), (0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000), (0x010a_2720, 0x0000_0004)];
    tes_object_refr_get_target_type: 0x0057_9280, [Object(0)], floats: false,
        answers: [0x0055_d520, 0x0044_a670, 0x0057_9620, 0x0087_f3d0, 0x0049_97b0],
        data: [];
    fn_0056d640: 0x0056_d640, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    tes_object_refr_init_havok_for_primitive_trigger: 0x0056_d7e0, [Object(0)], floats: true,
        answers: [0x0041_fbe0, 0x0045_43c0, 0x0056_ded0, 0x0056_7490, 0x0044_0490, 0x00a5_9c60, 0x0056_fa00, 0x0042_11a0, 0x004d_9ae0, 0x0056_e4e0, 0x004a_3e00, 0x00aa_13e0, 0x0056_e550, 0x0066_b0d0, 0x0056_d730, 0x0056_e610, 0x0056_e950, 0x0056_e090, 0x0056_e2d0, 0x0056_df20, 0x0056_ea90, 0x0056_d580, 0x00c4_2f70, 0x00a5_bca0, 0x00c8_5c10, 0x0056_d2c0, 0x00ec_408c],
        data: [(0x0101_2054, 0xbf80_0000)];
    fn_0056ded0: 0x0056_ded0, [Object(0)], floats: false,
        answers: [],
        data: [];
    ni2hk: 0x0056_df80, [Object(0), Object(1)], floats: false,
        answers: [0x0056_dff0, 0x004a_3e00, 0x00ec_408c],
        data: [];
    fn_0056dff0: 0x0056_dff0, [Object(0), Object(1)], floats: false,
        answers: [],
        data: [];
    door_teleport_data_door_teleport_data: 0x0043_a160, [Object(0)], floats: true,
        answers: [],
        data: [(0x0101_6450, 0x7f7f_ffce)];
    door_teleport_data_init_item: 0x0043_a590, [Object(0), Object(1)], floats: true,
        answers: [0x0048_4e60, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb],
        data: [];
    fn_0043a8f0: 0x0043_a8f0, [Object(0)], floats: false,
        answers: [],
        data: [];
    fn_00586340: 0x0058_6340, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    fn_00586500: 0x0058_6500, [Object(0), Object(1), Float, Float, Float], floats: true,
        answers: [0x00ec_658f, 0x0040_37f0, 0x0046_1bc0, 0x0054_7110, 0x004f_6800, 0x004f_7030, 0x004f_35b0, 0x004f_8360, 0x0040_48e0, 0x0040_8a80],
        data: [];
    tes_world_space_adjust_map_marker_coord: 0x0058_8e40, [Object(0), Object(1), Small], floats: true,
        answers: [],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6248, 0x3f00_0000)];
}
