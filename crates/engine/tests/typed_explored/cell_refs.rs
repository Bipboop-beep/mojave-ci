//! The explored worlds of the functions in `engine_typed::cell_refs`: what each takes, which callees answer made-up words and
//! the constants it reads.

use super::explore::Arg::{Float, Object, Of, Small, Word};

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
    bgs_decal_manager_update_simple_decals: 0x004a_0030, [Object(0)], floats: true,
        answers: [0x004a_0370, 0x004a_04c0, 0x0068_de30, 0x0041_3f40, 0x0068_be90, 0x0068_dea0, 0x004a_4500, 0x0045_cec0],
        data: [(0x0101_622c, 0x3e80_0000)];
    fn_004a03f0: 0x004a_03f0, [Object(0)], floats: false,
        answers: [0x004a_2d50, 0x0049_f590, 0x004a_0490],
        data: [];
    bgs_decal_manager_issue_decal_occlusion_query: 0x004a_04c0, [Object(0), Object(1)], floats: true,
        answers: [0x00c4_b600, 0x0043_f8d0, 0x00a5_9c60, 0x004b_3890, 0x0045_8e20, 0x0041_3f40, 0x00b6_e110, 0x0066_b0d0, 0x00b6_b260, 0x00b6_b8d0, 0x00c4_ecf0, 0x00c4_ed70, 0x004a_0dd0, 0x004a_0eb0, 0x004a_0fd0, 0x00b6_bee0, 0x00b6_c0d0, 0x00c4_edb0, 0x00b6_b790, 0x004a_0f60],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_8f5c, 0x41f0_0000), (0x0101_b268, 0x4248_0000), (0x0101_e2bc, 0x3dcc_cccd), (0x0101_e2c0, 0x0000_0000), (0x0101_e2c4, 0x4049_0000)];
    fn_004a0c90: 0x004a_0c90, [Object(0), Float], floats: true,
        answers: [],
        data: [];
    fn_004a1060: 0x004a_1060, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    bgs_decal_manager_add_decal: 0x004a_10d0, [Object(0), Object(1), Word, Of(&[0, 1, 0x6b00, 0x100])], floats: true,
        answers: [0x0045_7990, 0x004a_1a70, 0x0040_6d00, 0x004a_2070, 0x004a_0c10, 0x0062_2a70, 0x0045_43c0, 0x0062_31a0, 0x0062_2f80, 0x0062_3290, 0x0062_3370, 0x0056_f930, 0x0049_c680, 0x0076_b660, 0x004e_d900, 0x004a_1a30, 0x00ec_408c],
        data: [(0x00fd_f0a0, 0x00d8_0efc), (0x00fd_f0a4, 0x00d8_0f16), (0x0101_62c0, 0x4000_0000), (0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000), (0x0101_e33c, 0x42a0_0000), (0x0101_e340, 0x4200_0000), (0x0101_e3d0, 0xa0b5_ed8d), (0x0101_e3d4, 0x3eb0_c6f7)];
    fn_004a19d0: 0x004a_19d0, [Object(0)], floats: false,
        answers: [],
        data: [];
    bgs_decal_manager_add_geometry_decal_recurse: 0x004a_1a70, [Object(0), Object(1)], floats: true,
        answers: [0x0041_3f40, 0x00ec_8a19, 0x0043_b300, 0x00aa_13e0, 0x0068_ad20, 0x004a_1ff0, 0x0063_3c90, 0x0057_c590, 0x0045_cec0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_004a1f90: 0x004a_1f90, [Object(0), Object(1), Object(2)], floats: true,
        answers: [],
        data: [];
    bgs_decal_manager_add_projected_decal_recurse: 0x004a_2070, [Object(0), Object(1)], floats: true,
        answers: [0x0063_3c90, 0x0043_b300, 0x0066_b0d0, 0x0045_cec0, 0x0041_3f40, 0x00ec_8a19, 0x00a5_9d30, 0x0045_bad0, 0x00aa_13e0, 0x004e_e120, 0x0068_3900, 0x0059_e300, 0x00a5_ecb0, 0x00a5_b950, 0x004a_2c00, 0x0063_1540, 0x00a5_9c60, 0x0097_3fd0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_004a2d50: 0x004a_2d50, [Object(0)], floats: true,
        answers: [0x0071_b160, 0x0047_6b70, 0x0062_2a70, 0x0062_33c0, 0x0045_43c0, 0x004a_3c20, 0x0062_31a0, 0x004b_3890, 0x0045_8e20, 0x004a_3da0, 0x004a_3eb0, 0x004a_3a70, 0x00c8_4f10, 0x004a_3970, 0x0045_7620, 0x00c7_fa90, 0x0056_f930, 0x0045_19d0, 0x004a_37b0, 0x004a_4240, 0x0040_6cc0, 0x004a_3fe0, 0x004a_3bc0, 0x00ec_408c],
        data: [(0x0101_7868, 0x41a0_0000), (0x0101_8f5c, 0x41f0_0000), (0x0101_e568, 0x0000_0000), (0x0101_e56c, 0x406f_e000), (0x0101_e570, 0x4080_0000), (0x0101_e574, 0x4240_0000), (0x0101_e578, 0xc1a0_0000)];
    fn_004a37b0: 0x004a_37b0, [Object(0)], floats: true,
        answers: [],
        data: [(0x0101_e570, 0x4080_0000), (0x0101_e57c, 0x4180_0000), (0x0101_e580, 0x4170_0000)];
    biped_anim_init_root: 0x004a_ad00, [Object(0), Object(1)], floats: false,
        answers: [0x004a_ae30, 0x0063_3c90, 0x0041_3f40, 0x0045_cec0],
        data: [];
    biped_anim_recursively_remove_all_decal_placement_vector_data_from_weapon_bone: 0x004a_b130, [Object(0), Object(1)], floats: false,
        answers: [0x00a5_bdd0, 0x0049_c680, 0x00a5_be90],
        data: [];
    fn_004ab250: 0x004a_b250, [Object(0), Object(1), Word], floats: false,
        answers: [0x0040_3d30, 0x0061_51f0, 0x004a_bad0],
        data: [];
    fn_004ab500: 0x004a_b500, [Object(0), Small], floats: false,
        answers: [],
        data: [];
    fn_004ab750: 0x004a_b750, [Object(0), Object(1), Small], floats: false,
        answers: [0x004a_b400, 0x004a_eed0, 0x0040_6f60, 0x0043_8170, 0x00a5_b950, 0x0043_81b0, 0x008b_0b00, 0x0095_0a60, 0x008b_70d0, 0x0049_94f0, 0x008a_16d0, 0x0040_37d0],
        data: [];
    fn_004abad0: 0x004a_bad0, [Object(0), Object(1), Object(2), Word], floats: false,
        answers: [0x0048_0db0, 0x00ec_43fb, 0x004a_f950, 0x0048_0af0, 0x004a_aff0, 0x004a_af90, 0x004a_fa20, 0x00ec_408c],
        data: [];
    fn_004abd30: 0x004a_bd30, [Object(0), Word, Object(1), Word], floats: false,
        answers: [0x0052_8cb0, 0x00ec_43fb, 0x004a_ee60, 0x004a_fa50, 0x0044_3d30, 0x0048_0db0, 0x0048_0ce0, 0x0044_4040, 0x0092_c820, 0x004a_bfe0, 0x0044_cbf0],
        data: [];
    biped_anim_queue_skin_texture: 0x004a_c130, [Object(0), Object(1), Word, Word, Word], floats: false,
        answers: [0x0061_4640, 0x0044_36c0, 0x00b4_f5e0, 0x00ec_408c],
        data: [];
    biped_anim_load_biped_parts: 0x004a_c1e0, [Object(0), Small], floats: true,
        answers: [0x0065_70e0, 0x0040_3d30, 0x004a_f490, 0x004a_b020, 0x004b_d820, 0x004b_d8d0, 0x004a_b750, 0x0070_9c20, 0x0057_1760, 0x004a_ede0, 0x0048_cee0, 0x0044_7080, 0x004a_d050, 0x0063_3c90, 0x004b_5bf0, 0x0045_7ba0, 0x0066_b0d0, 0x00a5_d2c0, 0x0048_afe0, 0x004b_7660, 0x004a_d290, 0x004a_e790, 0x00ec_782f, 0x00a5_d510, 0x0060_3ad0, 0x0065_a970, 0x0043_f8d0, 0x0045_cec0, 0x00ec_5fce, 0x004a_e250, 0x0095_0a60, 0x008a_16d0, 0x008b_70d0, 0x0040_6f60, 0x0043_8170, 0x00a5_b950, 0x0043_81b0, 0x004a_f240, 0x0055_d520, 0x0042_e8c0, 0x005e_4730, 0x0040_37d0, 0x004a_d270, 0x00a5_a040],
        data: [(0x0101_6b78, 0xbfc9_0fdb)];
    biped_anim_apply_skinned_objects: 0x004a_d290, [Object(0), Object(1), Word, Small, Small, Object(2)], floats: false,
        answers: [0x0065_3270, 0x0063_3c90, 0x0045_cec0, 0x0049_10d0, 0x004a_ae30, 0x0066_b0d0, 0x004a_d4a0],
        data: [];
    biped_anim_attach_skinned_object: 0x004a_d4a0, [Object(0), Object(1), Object(2), Word, Small, Small, Object(3)], floats: false,
        answers: [0x0063_3c90, 0x004a_dd70, 0x004a_e790, 0x00aa_13e0, 0x00a5_ecb0, 0x00a5_bdd0, 0x00a5_be90, 0x00a5_bc40, 0x0047_00d0, 0x004a_ff00, 0x004a_fc50, 0x0045_cec0, 0x0041_3f40, 0x0044_a670, 0x00ec_7ec0, 0x0040_c0e0, 0x004a_fad0, 0x004a_dd50, 0x0040_4dc0, 0x0040_37d0, 0x00ec_782f, 0x00a5_d510, 0x0066_b0d0, 0x00a5_d680, 0x004a_dde0, 0x004a_ddc0, 0x0060_3ad0, 0x0065_a970, 0x00ec_5fce, 0x004a_f490, 0x004a_de00, 0x004a_de20, 0x00ec_408c],
        data: [];
    biped_anim_attach_to_skeleton: 0x004a_de40, [Object(0), Object(1), Object(2), Small], floats: false,
        answers: [0x0041_3f40, 0x004a_de00, 0x0044_a670, 0x00ec_7ec0, 0x004a_dd70, 0x004a_ff00, 0x0043_b300, 0x0063_3c90, 0x004a_fc50, 0x0045_cec0, 0x004a_de20],
        data: [];
    biped_anim_attach_to_parent: 0x004a_e250, [Object(0), Object(1), Object(2), Object(3), Word, Word], floats: true,
        answers: [0x00a5_bdd0, 0x0065_3270, 0x004a_de00, 0x0056_f930, 0x004b_5b20, 0x0041_3f40, 0x00b5_eeb0, 0x004a_ae30, 0x00c6_c0e0, 0x00a5_a040, 0x004a_dd70, 0x0044_0490, 0x0043_8170, 0x0043_81b0, 0x00c6_a2e0, 0x0043_b610, 0x004a_e6a0, 0x0043_b4f0, 0x00c6_a350],
        data: [];
    biped_anim_attach_helmet: 0x004a_eb20, [Object(0), Object(1), Object(2), Word], floats: false,
        answers: [0x004a_d290, 0x004a_e250, 0x0040_6f60, 0x0043_8170, 0x00a5_b950, 0x0043_81b0, 0x004a_f240, 0x0040_37d0, 0x00a5_a040],
        data: [];
    biped_anim_load_and_attach_add_on: 0x004a_eed0, [Object(0), Object(1), Word, Object(2), Object(3)], floats: true,
        answers: [0x0044_7080, 0x004a_d050, 0x0063_3c90, 0x004b_5bf0, 0x0045_7ba0, 0x0066_b0d0, 0x00a5_d2c0, 0x0048_afe0, 0x004b_7660, 0x004a_f240, 0x0057_8060, 0x00a5_bdd0, 0x00a5_bfa0, 0x00a5_bc40, 0x0043_b300, 0x0049_10d0, 0x0041_3f40, 0x004a_e250, 0x004a_ae30, 0x00a5_a040, 0x0045_cec0, 0x004a_d270],
        data: [];
    biped_anim_get_skin_biped_object: 0x004a_f360, [Object(0), Object(1)], floats: false,
        answers: [0x004a_f290, 0x0041_3f40, 0x0044_a670, 0x00ec_7ec0],
        data: [];
    biped_anim_adjust_skin_complexion: 0x004a_f490, [Object(0), Object(1), Small], floats: false,
        answers: [0x004a_f290, 0x004a_f360, 0x00ec_782f, 0x00ec_43fb, 0x0063_3c90, 0x0060_3ad0, 0x0061_49b0, 0x0065_3270, 0x00b4_f5e0, 0x00b5_5840, 0x0045_cec0, 0x004a_f8a0, 0x0044_1130, 0x00ec_5fce, 0x00ec_408c],
        data: [];
    fn_004afc80: 0x004a_fc80, [Object(0)], floats: false,
        answers: [0x0063_3c90, 0x0045_cec0, 0x006e_5cc0, 0x005e_0ba0, 0x004b_0220],
        data: [];
    fn_005e0ba0: 0x005e_0ba0, [Word], floats: false,
        answers: [0x00ec_782f],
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
        answers: [0x006e_bde0, 0x0052_8cb0, 0x0090_6570, 0x0044_cbf0],
        data: [];
    exterior_cell_loader_try_cancel_tasks: 0x0052_81f0, [Object(0)], floats: false,
        answers: [0x006e_bde0, 0x0052_8cb0, 0x0090_6570, 0x0052_8870, 0x0044_cbf0],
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
    fn_004d4f70: 0x004d_4f70, [Object(0), Word, Word], floats: false,
        answers: [0x0040_3d30],
        data: [];
    lip_synch_anim_load_from_file_ov2: 0x004d_5350, [Word], floats: false,
        answers: [0x0046_2d80, 0x0040_1030, 0x004d_5880, 0x004d_5570],
        data: [(0x010a_2480, 0x0000_0000)];
    fn_004d5570: 0x004d_5570, [Word, Word], floats: true,
        answers: [0x004d_5850, 0x004d_4f70],
        data: [];
    fn_004d5880: 0x004d_5880, [Word, Word, Word, Word], floats: false,
        answers: [0x0046_2d80, 0x0040_3d30],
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
    multi_bound_marker_data_extents_equal: 0x0043_90c0, [Object(0), Object(1)], floats: true,
        answers: [],
        data: [];
    ni_alpha_property_update_flags: 0x0043_9360, [Object(0), Small, Small, Word], floats: false,
        answers: [],
        data: [];
    multi_bound_marker_data_create_for_ref: 0x0043_9490, [Object(0)], floats: true,
        answers: [0x0040_8840, 0x00aa_13e0, 0x00c3_7ec0, 0x0056_9880, 0x00c3_6310, 0x0056_fa00, 0x00c3_5e00, 0x004a_ddc0],
        data: [(0x0101_6408, 0x4000_0000), (0x0101_640c, 0x3f84_7ae1)];
    multi_bound_marker_data_intersects_cell: 0x0043_9940, [Object(0), Word, Word], floats: true,
        answers: [0x0040_1050, 0x0056_9880, 0x0056_fa00, 0x004b_1e80, 0x00ec_408c],
        data: [];
    tes_object_refr_get_marker_used: 0x0056_7f80, [Object(0), Word, Small], floats: false,
        answers: [0x0041_0220],
        data: [];
    tes_object_refr_set_marker_used: 0x0056_8020, [Object(0), Word, Small], floats: false,
        answers: [0x0041_0220, 0x0041_0020, 0x0040_ff60],
        data: [];
    tes_object_refr_has_free_marker: 0x0056_8260, [Object(0), Small], floats: false,
        answers: [0x0056_82c0],
        data: [];
    tes_object_refr_get_first_free_marker_index: 0x0056_82c0, [Object(0), Small], floats: false,
        answers: [0x0041_0220],
        data: [];
    fn_00568480: 0x0056_8480, [Object(0)], floats: false,
        answers: [0x0056_8020, 0x0056_8150],
        data: [];
    tes_object_refr_get_marker_at_index: 0x0056_8500, [Object(0), Word, Object(1)], floats: true,
        answers: [0x00c5_4400, 0x0056_fa00, 0x00a5_82f0, 0x00c5_4550],
        data: [(0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000)];
    tes_object_refr_get_closest_free_marker: 0x0056_86b0, [Object(0), Object(1), Small, Small, Object(2), Object(3), Small], floats: true,
        answers: [0x00c5_4400, 0x00ec_5ec0, 0x0056_7f80, 0x0056_fa00, 0x00a5_82f0, 0x0045_7990, 0x00c5_4550, 0x0041_0220, 0x00ec_408c],
        data: [(0x0101_6970, 0x7f7f_ffff), (0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000)];
    tes_object_refr_get_extra_lock: 0x0056_91f0, [Object(0)], floats: false,
        answers: [0x0052_7080, 0x0056_8e50],
        data: [];
    fn_005692d0: 0x0056_92d0, [Object(0)], floats: false,
        answers: [0x0041_8b40],
        data: [];
    fn_00569350: 0x0056_9350, [Object(0), Word], floats: false,
        answers: [0x0041_ac30],
        data: [];
    find_emittance_property: 0x0056_9410, [Object(0)], floats: false,
        answers: [0x00a5_9d30],
        data: [];
    tes_object_refr_check_uses_external_emittance: 0x0056_94c0, [Object(0)], floats: false,
        answers: [0x0056_9580, 0x0056_9410],
        data: [];
    fn_005695a0: 0x0056_95a0, [Object(0), Object(1)], floats: false,
        answers: [],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_00569670: 0x0056_9670, [Object(0), Object(1), Object(2), Small], floats: false,
        answers: [0x0045_bad0, 0x0065_3270, 0x00a6_7360, 0x00a6_7410, 0x0052_4c40, 0x00a6_73d0],
        data: [];
    tes_object_refr_redraw_ref_links: 0x0056_9cb0, [Object(0), Small, Object(1)], floats: false,
        answers: [0x0057_c440, 0x0057_c850, 0x0057_c780, 0x0055_94e0, 0x0056_9b80, 0x0056_9be0, 0x0041_e500, 0x0043_8af0],
        data: [];
    tes_object_refr_draw_activate_ref_link: 0x0056_9df0, [Object(0), Small], floats: true,
        answers: [0x0043_8170, 0x0043_81b0, 0x004d_ef90, 0x0041_e780, 0x0056_fa00, 0x004b_45b0, 0x004b_4500, 0x004b_3890, 0x00aa_13e0, 0x00a5_ecb0, 0x00a5_b950, 0x00a5_a040, 0x00a5_9c60],
        data: [];
    fn_0056a290: 0x0056_a290, [Object(0), Object(1)], floats: true,
        answers: [0x0041_eda0, 0x0041_e9e0, 0x0057_3170, 0x0054_55c0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_0056a4a0: 0x0056_a4a0, [Object(0), Word], floats: true,
        answers: [0x0056_a8d0, 0x0041_f050, 0x004a_37b0, 0x0063_3c90, 0x0047_6b70, 0x004a_3fe0, 0x0045_cec0],
        data: [(0x0101_e568, 0x0000_0000), (0x0101_e56c, 0x406f_e000), (0x0101_e574, 0x4240_0000), (0x0102_49d8, 0x42b4_0000), (0x0102_e430, 0x0000_0000), (0x0102_e434, 0x4060_0000)];
    fn_00572d50: 0x0057_2d50, [Object(0), Word], floats: false,
        answers: [0x0056_1d90, 0x0041_b440],
        data: [];
    tes_object_refr_activate: 0x0057_3170, [Object(0), Word, Small, Word, Word], floats: true,
        answers: [0x0041_e310, 0x0070_52f0, 0x0055_d520, 0x0041_eb60, 0x0041_e7b0, 0x0048_2720, 0x00ec_623a, 0x0070_3c00, 0x0057_2d30, 0x0057_2d50, 0x0057_2e10, 0x0056_5870, 0x008b_c980, 0x0042_13c0, 0x0041_0140, 0x0056_8e50, 0x0054_af80, 0x0056_a290, 0x0095_2c30, 0x00ec_408c],
        data: [(0x0101_62c0, 0x4000_0000)];
    tes_object_refr_move_ref_to_new_space: 0x0057_3800, [Object(0), Word, Word], floats: true,
        answers: [0x0093_06d0, 0x0057_5d70, 0x0042_2c20, 0x0041_b320, 0x0041_b2a0, 0x0056_53d0, 0x0058_8030, 0x0054_8230, 0x008c_7aa0, 0x0087_b270, 0x0056_20e0, 0x0058_7ff0, 0x0058_75a0, 0x0054_ca90, 0x0096_e870, 0x0093_34b0, 0x0084_9730, 0x0087_b2b0, 0x0087_b230],
        data: [];
    fn_00573f40: 0x0057_3f40, [Object(0)], floats: true,
        answers: [0x0048_4af0, 0x0054_5590, 0x0041_e310, 0x0090_6dc0, 0x0096_d450, 0x0044_5750, 0x0096_e870, 0x0057_9ac0, 0x0044_4ed0, 0x0045_8be0, 0x0044_4850, 0x0057_25f0, 0x00b5_f080, 0x008a_6ce0, 0x0095_2c30, 0x0056_b190, 0x0056_ac90, 0x0056_aa70, 0x0041_dc20, 0x0057_4400, 0x0041_dbd0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    tes_object_refr_disable: 0x0057_4400, [Object(0)], floats: false,
        answers: [0x0041_e310, 0x0057_6760, 0x0048_4af0, 0x008c_2b60, 0x0082_4970, 0x008c_ddd0, 0x0093_a660, 0x0096_7350, 0x0096_e6f0, 0x0056_56d0, 0x0054_5560, 0x008b_01c0, 0x0096_d470, 0x0096_f600, 0x0088_1680, 0x0088_d640, 0x0056_8020, 0x0058_6170, 0x006f_cfa0, 0x0095_2c30, 0x0056_ac90, 0x0056_aa70, 0x0041_dbd0, 0x0057_3f40, 0x0041_df90, 0x0041_de40, 0x0057_2270, 0x0063_f7b0, 0x0057_9ac0, 0x0083_5980],
        data: [];
    tes_object_refr_set_location_on_reference: 0x0057_5830, [Object(0), Object(1)], floats: true,
        answers: [0x0056_53d0, 0x0058_7c80, 0x0057_5d70, 0x0058_7e40, 0x00c6_bd00, 0x00a5_a040, 0x00a5_9c60, 0x0058_7d10],
        data: [(0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff), (0x0102_41b0, 0xe000_0000), (0x0102_41b4, 0xc7ef_ffff), (0x0103_0ec8, 0x0000_0000), (0x0103_0ecc, 0xc14f_4000), (0x0103_0ed0, 0x0000_0000), (0x0103_0ed4, 0x414f_4000)];
    tes_object_refr_set_location_on_reference_z: 0x0057_5b70, [Object(0), Float], floats: true,
        answers: [0x0057_5830],
        data: [];
    tes_object_refr_add_objectto_container: 0x0057_6130, [Object(0), Word, Word, Word], floats: false,
        answers: [0x0041_8660, 0x0056_7790, 0x0041_aed0, 0x0041_c8d0, 0x0096_f450, 0x0088_1620, 0x0047_0470, 0x0047_02f0, 0x0057_4fa0],
        data: [];
    tes_object_refr_clamp_to_ground: 0x0057_6470, [Object(0)], floats: true,
        answers: [0x0055_47c0, 0x0057_5830],
        data: [];
    fn_005764f0: 0x0057_64f0, [Word, Word], floats: false,
        answers: [0x0056_f930, 0x0048_1f30, 0x00c6_6ff0],
        data: [];
    fn_0055a430: 0x0055_a430, [Object(0)], floats: false,
        answers: [0x0057_acc0, 0x0045_38e0, 0x0082_f1f0, 0x0086_8270, 0x0057_5d70, 0x0058_6170, 0x006f_cf30, 0x0045_43c0, 0x0053_80d0, 0x0066_b0d0, 0x0057_6760, 0x008d_15b0, 0x0086_23a0, 0x0056_a9f0, 0x0041_dda0, 0x0056_ac90, 0x0056_aa10, 0x0041_de00, 0x0041_e0d0, 0x0041_df90, 0x0041_de40, 0x0056_7790, 0x0056_7c50, 0x0041_e310, 0x0041_e340, 0x0041_f170, 0x0041_f4c0, 0x0041_f650, 0x005a_a5d0, 0x0090_5330, 0x0096_3d60, 0x0097_6680, 0x0096_f600, 0x0097_5320, 0x0097_8660, 0x0097_49b0, 0x0055_ac40, 0x0047_7410, 0x0056_9b80, 0x0041_e600, 0x0041_e500, 0x0056_9ba0, 0x0041_e780, 0x0041_ef20, 0x0041_eda0, 0x0041_e960, 0x0056_4930, 0x0055_ad20, 0x0054_ca90, 0x0056_53d0, 0x0057_5dc0, 0x0056_4bc0, 0x006c_0720, 0x006c_0c80, 0x006c_1060, 0x0070_38b0, 0x0096_2cd0, 0x0041_03b0, 0x0048_3630],
        data: [];
    tes_object_refr_save: 0x0055_ae70, [Object(0)], floats: true,
        answers: [0x0048_55a0, 0x0048_5680, 0x0048_5910, 0x0041_2970, 0x0057_2d30, 0x0048_56d0, 0x0069_3dc0, 0x0048_5990],
        data: [(0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000)];
    tes_object_refr_load: 0x0055_af90, [Object(0), Object(1)], floats: false,
        answers: [0x0048_5110, 0x0041_d460, 0x0056_b0b0, 0x0040_fae0, 0x0041_d390, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0041_44a0, 0x0047_27f0, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb, 0x0057_2d50, 0x0069_3dc0, 0x0047_26f0, 0x0041_fe90, 0x0040_6f60, 0x0040_37d0, 0x00ec_408c],
        data: [];
    fn_0055b9c0: 0x0055_b9c0, [Object(0), Object(1)], floats: true,
        answers: [0x0085_3130, 0x00ec_43fb, 0x0056_a9f0, 0x0056_aa10, 0x0056_aa70, 0x0056_aa90, 0x0041_dcd0, 0x0056_9b20, 0x0056_9b40, 0x0056_9b80, 0x0056_9ba0, 0x0041_e530, 0x0042_0bc0, 0x0042_0a60, 0x0042_0130, 0x0042_0160, 0x0041_e780, 0x0041_e7f0, 0x0041_ea30, 0x0041_edd0, 0x0041_eb60, 0x0041_eba0, 0x0041_f050, 0x0056_a470, 0x0056_a990, 0x0056_a9b0, 0x0056_8e50, 0x0056_8e70],
        data: [];
    tes_object_refr_create_duplicate_form: 0x0055_c050, [Object(0), Word, Object(1)], floats: false,
        answers: [0x0041_0220, 0x00ec_43fb, 0x0041_0020, 0x0048_67a0, 0x0040_ff60, 0x0056_5480],
        data: [];
    tes_object_refr_copy: 0x0055_c3e0, [Object(0), Object(1)], floats: true,
        answers: [0x00ec_43fb, 0x0056_a9f0, 0x0041_dda0, 0x0056_5480, 0x0048_51b0, 0x0040_1460, 0x0041_8770, 0x0056_8cb0, 0x0056_9580, 0x0056_fa00, 0x00c6_bd00, 0x00a5_9c60, 0x0054_8230, 0x0045_6520, 0x0054_ca90, 0x0056_8e50, 0x0056_8f30, 0x0056_9b80, 0x0041_e600, 0x0056_9be0, 0x0041_e780, 0x0041_ef20, 0x0056_9df0, 0x0041_f170, 0x0041_f4c0, 0x0041_f650, 0x0041_f810, 0x0041_8250, 0x004e_8030, 0x00a5_9d30, 0x0057_c730, 0x0041_f840, 0x0041_1ec0, 0x0049_c680, 0x004e_d8c0, 0x00b5_eed0, 0x0041_e530, 0x0056_9cb0, 0x0041_edd0, 0x0056_a1e0, 0x0056_7490, 0x0045_1ef0, 0x0044_0490, 0x0050_d810, 0x0057_2d30, 0x0047_aec0, 0x00a5_a040, 0x0057_ada0, 0x0056_8e70, 0x0056_9140, 0x0041_ae70, 0x0056_7770, 0x0056_7c50, 0x0041_dcd0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_7d00, 0x3a83_126f)];
    fn_0055d480: 0x0055_d480, [Object(0)], floats: false,
        answers: [0x0047_4cb0, 0x0042_16f0],
        data: [];
    fn_0055d520: 0x0055_d520, [Object(0)], floats: false,
        answers: [0x0048_2720],
        data: [];
    tes_object_refr_get_form_detailed_string: 0x0055_d540, [Object(0), Object(1)], floats: false,
        answers: [0x00ec_623a, 0x0057_5d70, 0x0040_6f60, 0x0040_37d0, 0x00ec_408c],
        data: [];
    tes_object_refr_init_item: 0x0055_d760, [Object(0)], floats: true,
        answers: [0x004f_f150, 0x0043_b2b0, 0x0041_6be0, 0x0041_b550, 0x0048_73d0, 0x0041_9970, 0x0041_8770, 0x0041_9ad0, 0x0056_9840, 0x0042_1f30, 0x0056_7490, 0x0057_5d70, 0x0058_78d0, 0x0057_22c0, 0x008a_1800, 0x0096_d470, 0x0088_4350, 0x0056_afc0, 0x0047_ce10, 0x0064_7f00, 0x0057_2c80, 0x0056_a9f0, 0x0056_aa70, 0x0048_4af0, 0x0056_ac00, 0x004b_1480, 0x0041_0220, 0x0041_0140, 0x004b_f220, 0x004d_1440, 0x004d_1610, 0x004d_1960, 0x0041_aeb0, 0x0056_5730, 0x0058_6170, 0x006f_cfa0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000)];
    fn_0055e250: 0x0055_e250, [Object(0), Object(1)], floats: false,
        answers: [0x0055_48a0, 0x00ec_43fb, 0x0056_53d0],
        data: [];
    fn_0055e5e0: 0x0055_e5e0, [Object(0), Object(1), Object(2)], floats: false,
        answers: [0x0054_4210, 0x0056_53d0],
        data: [];
    fn_0055e730: 0x0055_e730, [Object(0), Word], floats: false,
        answers: [0x0041_8520, 0x004d_3960, 0x0042_2c40, 0x0055_f880, 0x0056_0350, 0x0048_39c0],
        data: [];
    tes_object_refr_save_game: 0x0055_e940, [Object(0), Word], floats: false,
        answers: [0x0048_4c20, 0x0085_79b0, 0x0041_8520, 0x004d_3ab0, 0x0042_35e0, 0x0055_f880, 0x0048_4ce0, 0x0055_f900, 0x0056_0350, 0x0056_04b0, 0x0048_39c0],
        data: [];
    tes_object_refr_load_game: 0x0055_ec40, [Object(0), Word, Word], floats: true,
        answers: [0x0048_4c50, 0x0048_4580, 0x0085_79e0, 0x0048_39c0, 0x0056_a9f0, 0x0056_aa70, 0x0048_4af0, 0x0057_1b50, 0x0041_aeb0, 0x008a_dc50, 0x004b_f220, 0x004d_3cc0, 0x0042_69c0, 0x0042_4960, 0x0048_4d00, 0x0085_f2b0, 0x0085_f5a0, 0x0056_7490, 0x0041_b3a0, 0x0041_b470, 0x0041_b440, 0x0042_2920],
        data: [(0x0101_5f5c, 0xff7f_ffff)];
    fn_0055f240: 0x0055_f240, [Object(0), Word], floats: false,
        answers: [0x0048_4580, 0x0044_5750, 0x0045_8be0, 0x0044_4850, 0x0055_f970, 0x0042_67d0, 0x0057_1b50, 0x0057_4920, 0x0041_b3a0, 0x0041_b470, 0x0041_b440, 0x0057_2d30, 0x0047_aec0, 0x0057_7330, 0x0057_9ac0],
        data: [];
    fn_0055f5f0: 0x0055_f5f0, [Object(0), Word, Word], floats: false,
        answers: [0x0056_a9f0, 0x0056_aa70, 0x0048_4af0, 0x004b_f220, 0x004d_4030, 0x0042_6020],
        data: [];
    tes_object_refr_finish_init_load_game: 0x0055_f780, [Object(0), Word, Word], floats: true,
        answers: [0x004b_f220, 0x004d_1960, 0x0056_fa00, 0x00c6_9f50, 0x00a5_9c60, 0x0042_6720],
        data: [];
    fn_0055f970: 0x0055_f970, [Object(0)], floats: true,
        answers: [0x0042_28f0, 0x0040_4dc0, 0x0065_3270, 0x0043_8170, 0x0047_a520, 0x0043_81b0, 0x004b_5bf0, 0x0048_fef0, 0x0047_aab0, 0x00a5_9c60],
        data: [(0x0102_f510, 0x7f7f_ffff)];
    fn_0055ffa0: 0x0055_ffa0, [Object(0), Object(1), Float], floats: true,
        answers: [0x0085_79e0, 0x0040_6d30, 0x0040_3d30, 0x0041_3f40, 0x0040_8b20, 0x0047_aab0, 0x004e_fbc0, 0x004b_5c80, 0x00a5_9c90, 0x00a5_9c60, 0x00ec_408c],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000), (0x0102_fc64, 0x3c88_8865), (0x0102_fc68, 0xa000_0000), (0x0102_fc6c, 0x3f91_110c), (0x0102_fc70, 0x0000_0000), (0x0102_fc74, 0x4034_0000)];
    fn_00560350: 0x0056_0350, [Object(0), Object(1)], floats: false,
        answers: [0x004a_8b00, 0x00c6_8900],
        data: [];
    fn_00560530: 0x0056_0530, [Object(0), Small], floats: true,
        answers: [0x0056_1860, 0x0048_4d00, 0x008a_5f20, 0x0056_0350, 0x00c7_c150, 0x00c9_b670, 0x004a_8b00, 0x00c6_a350, 0x00a5_9c60, 0x00c6_8900, 0x00c8_f210, 0x0049_6080],
        data: [];
    fn_00560870: 0x0056_0870, [Object(0), Object(1)], floats: false,
        answers: [0x0043_b300, 0x0041_3f40, 0x0040_8b20, 0x0065_3270, 0x0056_09b0],
        data: [];
    fn_00560a10: 0x0056_0a10, [Object(0), Object(1)], floats: false,
        answers: [0x0041_3f40, 0x0040_8b20, 0x0043_b300, 0x0065_3270, 0x0056_0bc0, 0x0056_0c20, 0x0085_79b0, 0x0056_09b0, 0x0056_0d50, 0x0056_0de0],
        data: [];
    bhk_rigid_body_get_position: 0x0056_0bc0, [Object(0), Object(1)], floats: false,
        answers: [0x0045_8620, 0x00ec_408c],
        data: [];
    fn_00560e70: 0x0056_0e70, [Object(0), Object(1)], floats: false,
        answers: [0x0041_3f40, 0x0040_8b20, 0x0043_b300, 0x0065_3270, 0x0056_1580, 0x0056_10f0, 0x0056_fa00, 0x00a6_df40, 0x0056_1150, 0x0085_79e0, 0x0056_15d0, 0x0056_1630],
        data: [];
    fn_005610f0: 0x0056_10f0, [Object(0), Object(1)], floats: false,
        answers: [0x004a_3e00, 0x00ec_408c],
        data: [];
    fn_005612a0: 0x0056_12a0, [Object(0), Object(1)], floats: true,
        answers: [0x0056_1440, 0x00ec_408c],
        data: [(0x0101_1d78, 0x0000_0000), (0x0101_6248, 0x3f00_0000), (0x0101_7718, 0x4040_0000)];
    fn_00561440: 0x0056_1440, [Object(0), Object(1), Object(2)], floats: true,
        answers: [0x00ec_408c],
        data: [];
    fn_00561500: 0x0056_1500, [Object(0), Object(1)], floats: true,
        answers: [],
        data: [];
    fn_005615d0: 0x0056_15d0, [Object(0), Object(1)], floats: false,
        answers: [0x004a_3e00, 0x0056_1690, 0x00ec_408c],
        data: [];
    fn_00561630: 0x0056_1630, [Object(0), Object(1)], floats: false,
        answers: [0x0056_17c0, 0x00ec_408c],
        data: [];
    fn_00561860: 0x0056_1860, [Object(0), Small], floats: true,
        answers: [0x0048_4d00, 0x0056_0350, 0x00c7_c150, 0x00c9_b670, 0x004a_8b00, 0x00c6_8900, 0x00c8_f210, 0x00c6_a350, 0x0049_6080, 0x00a5_9c60],
        data: [];
    fn_00561b40: 0x0056_1b40, [Object(0), Object(1)], floats: false,
        answers: [0x0041_3f40, 0x0040_8b20, 0x0043_b300, 0x0065_3270, 0x0085_79e0, 0x0056_10f0, 0x0056_1150, 0x0056_fa00, 0x00a6_df40, 0x0056_15d0, 0x0056_1630, 0x0056_1580],
        data: [];
    tes_object_refr_move_to_editor_location: 0x0056_1ef0, [Object(0), Object(1)], floats: false,
        answers: [0x0058_7550, 0x0056_53d0, 0x0057_5830, 0x0057_5700, 0x0057_3800, 0x0056_2020],
        data: [];
    bhk_character_controller_set_position: 0x0056_20e0, [Object(0), Object(1)], floats: false,
        answers: [0x004a_3e00, 0x00c6_e390, 0x00ec_408c],
        data: [];
    fn_00562140: 0x0056_2140, [Object(0), Object(1)], floats: false,
        answers: [0x0056_3530],
        data: [];
    tes_object_refr_save_game_ov2: 0x0056_2230, [Object(0), Object(1)], floats: false,
        answers: [0x0048_4d60, 0x0086_5e50, 0x0042_6a30, 0x004b_f220, 0x004d_4090, 0x0042_2a10, 0x0086_5f20, 0x0056_3650, 0x0086_5ff0, 0x0086_5510],
        data: [];
    fn_005623d0: 0x0056_23d0, [Object(0), Object(1)], floats: true,
        answers: [0x0048_4da0, 0x0048_4580, 0x0086_4980, 0x0056_7490, 0x0042_8150, 0x0041_aeb0, 0x004b_f220, 0x004d_4160, 0x0084_a810, 0x0041_b3a0, 0x0041_b470, 0x0041_b440, 0x0041_b6b0, 0x0047_5400, 0x0047_6f50, 0x0057_a3c0, 0x0055_d6d0],
        data: [(0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000)];
    fn_00562660: 0x0056_2660, [Object(0), Object(1)], floats: false,
        answers: [0x0056_a9f0, 0x0056_aa70, 0x0048_4af0, 0x0042_ceb0, 0x004b_f220, 0x004d_42f0, 0x0057_5d70, 0x0058_6170, 0x006f_cfa0],
        data: [];
    tes_object_refr_finish_load_game: 0x0056_27c0, [Object(0), Object(1)], floats: false,
        answers: [0x0042_d9e0, 0x0056_1d90, 0x0057_2db0, 0x0047_b360, 0x006c_0720, 0x006c_0f10, 0x0057_2d50, 0x006c_0dc0, 0x0054_55c0, 0x0045_8be0, 0x0044_4850],
        data: [];
    fn_005629a0: 0x0056_29a0, [Object(0), Object(1)], floats: true,
        answers: [0x0048_4580, 0x0041_b6b0, 0x0042_dae0, 0x0047_5400, 0x0047_6f50, 0x0057_a3c0, 0x0056_3890, 0x0042_dd90, 0x0057_4920, 0x0041_b3a0, 0x0041_b470, 0x0041_b440, 0x0047_aec0, 0x0062_c3c0, 0x0057_7330, 0x0054_5670, 0x0055_d6d0],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000)];
    tes_object_refr_load_havok_data: 0x0056_2ed0, [Object(0), Object(1)], floats: true,
        answers: [0x0086_4980, 0x0086_4a60, 0x0056_2d20, 0x0084_5cc0, 0x00c7_c150, 0x00c9_b670, 0x00c6_a350, 0x00a5_9c60, 0x00c6_8900],
        data: [];
    fn_00563120: 0x0056_3120, [Object(0), Object(1)], floats: false,
        answers: [0x0065_3270, 0x0056_09b0, 0x0051_7630],
        data: [];
    fn_00563220: 0x0056_3220, [Object(0), Object(1)], floats: false,
        answers: [0x0065_3270, 0x0056_0bc0, 0x0056_0c20, 0x0086_5e50, 0x0056_09b0, 0x0051_7630, 0x0056_0d50, 0x0056_0de0],
        data: [];
    fn_00563380: 0x0056_3380, [Object(0), Object(1)], floats: false,
        answers: [0x0065_3270, 0x0056_fa00, 0x00a6_df40, 0x0086_4980, 0x0056_1150, 0x0056_10f0, 0x0056_15d0, 0x0056_1630, 0x0056_1580],
        data: [];
    fn_00563890: 0x0056_3890, [Object(0)], floats: true,
        answers: [0x0042_28f0, 0x0040_4dc0, 0x0065_3270, 0x0043_8170, 0x0047_a520, 0x0043_81b0, 0x004b_5bf0, 0x0054_8880, 0x0047_ab40, 0x0048_fef0, 0x0047_aab0, 0x00a5_9c60, 0x00b5_eeb0],
        data: [(0x0102_f510, 0x7f7f_ffff)];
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
    rag_doll_data_save: 0x004d_93c0, [Object(0)], floats: false,
        answers: [0x004d_9280, 0x0048_5990, 0x0048_5710],
        data: [];
    fn_004d94a0: 0x004d_94a0, [Object(0), Object(1)], floats: false,
        answers: [0x0047_26b0, 0x0040_1050, 0x0047_2890, 0x004d_9280],
        data: [];
    rag_doll_data_copy: 0x004d_9670, [Object(0), Object(1)], floats: false,
        answers: [0x0040_1030, 0x0040_1050, 0x0040_1460],
        data: [];
    rag_doll_data_update_rag_doll_data_from_node: 0x004d_9bd0, [Object(0), Object(1), Object(2), Word], floats: false,
        answers: [0x004a_8b00, 0x0043_b4f0, 0x00a5_92c0],
        data: [];
    fn_004d9dc0: 0x004d_9dc0, [Object(0), Object(1), Object(2)], floats: true,
        answers: [0x004a_8b00, 0x0043_b4f0, 0x00a5_9540],
        data: [];
    rag_doll_data_create_rag_doll_bone_array: 0x004d_a010, [Object(0), Object(1)], floats: false,
        answers: [0x0040_1030, 0x004d_a180, 0x0040_1050, 0x004d_9bd0],
        data: [];
    fn_004da180: 0x004d_a180, [Word], floats: false,
        answers: [0x004a_8b00],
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
    tes_tes: 0x0044_fb20, [Object(0), Word, Object(1), Object(2), Object(3), Object(4)], floats: true,
        answers: [0x004e_e810, 0x0052_8cb0, 0x0063_3c90, 0x0040_3d30, 0x0062_4bf0, 0x0045_06b0, 0x004b_a280, 0x0052_7eb0, 0x00c3_da50, 0x0044_2650, 0x00c4_4980, 0x0045_d270, 0x0046_24b0, 0x0085_6380, 0x0084_7480, 0x0084_fc70, 0x00aa_13e0, 0x0045_05f0, 0x0062_6fd0, 0x0066_b0d0],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_3974, 0x447a_0000), (0x0101_7868, 0x41a0_0000), (0x0101_786c, 0x4416_0000), (0x0101_7870, 0x3e99_999a)];
    fn_00450770: 0x0045_0770, [Object(0)], floats: false,
        answers: [0x0052_7f40, 0x0097_7540, 0x0045_39a0, 0x0045_0b60, 0x0045_8f90, 0x0065_1e30, 0x0066_4cd0, 0x0045_ac80, 0x0045_a520, 0x0045_a1c0, 0x0045_a350, 0x0068_b4a0, 0x004d_5d50, 0x009c_6ba0, 0x0045_dfe0, 0x0045_0d00, 0x00c4_59d0, 0x0045_0b90, 0x0045_0bc0, 0x0045_0bf0, 0x0084_7500, 0x0084_fd30, 0x0066_b0d0, 0x0045_0c20, 0x0040_1030, 0x0047_0470, 0x004e_8000, 0x00b5_d180, 0x00b6_0040, 0x0062_5fb0, 0x004e_e920, 0x0045_cec0, 0x0044_cbf0, 0x0046_ffb0, 0x004e_e840],
        data: [];
    tes_cull_grid_cells: 0x0045_0dd0, [Object(0), Small, Word], floats: true,
        answers: [0x0055_2bd0, 0x004b_a960, 0x0054_bcf0, 0x00c6_8f00, 0x00c6_b540, 0x0097_5f90, 0x006f_d1f0, 0x00a5_9c60],
        data: [];
    fn_00451020: 0x0045_1020, [Object(0), Object(1), Float], floats: true,
        answers: [],
        data: [];
    fn_004512c0: 0x0045_12c0, [Object(0), Object(1), Small], floats: true,
        answers: [0x0045_1570, 0x0058_6170, 0x006f_ce00, 0x006f_ca90, 0x0045_5200, 0x0045_2490, 0x0045_7be0, 0x0045_2ff0, 0x00c3_dfa0, 0x0045_72e0, 0x0057_d0a0, 0x0070_0960, 0x0045_9870, 0x0097_2d30, 0x0097_2bb0, 0x0045_5490, 0x00a5_9c60, 0x0046_0360],
        data: [];
    fn_004515a0: 0x0045_15a0, [Object(0), Object(1), Small], floats: true,
        answers: [0x0045_8200, 0x0045_12c0, 0x0062_f460],
        data: [];
    tes_find_first_grid_cell_with_water: 0x0045_16d0, [Object(0)], floats: false,
        answers: [],
        data: [];
    fn_004519d0: 0x0045_19d0, [Object(0), Float, Float, Word], floats: true,
        answers: [0x0045_1900],
        data: [];
    tes_load_grid_cell: 0x0045_1a50, [Object(0), Word, Word, Word, Word], floats: true,
        answers: [0x0058_5b30, 0x0046_1c20, 0x0058_8150, 0x0045_4b90, 0x00ec_623a, 0x004b_a550, 0x004b_a960, 0x0054_6fb0, 0x0053_5b90, 0x0053_a090, 0x0053_f440, 0x0049_c860, 0x0053_fa40, 0x00ec_408c],
        data: [(0x0101_5f5c, 0xff7f_ffff), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff)];
    fn_00451cb0: 0x0045_1cb0, [Object(0)], floats: false,
        answers: [],
        data: [];
    tes_water_system_update_placeable_water: 0x004e_21b0, [Object(0), Object(1), Of(&[0, 1, 0x6b00, 0x100])], floats: true,
        answers: [0x004e_62e0, 0x0041_f140, 0x004e_8030, 0x00a5_9d30, 0x0066_b0d0, 0x004e_58a0, 0x00b6_da10, 0x004e_aa00, 0x004e_af80, 0x0043_8af0, 0x004e_d900, 0x004e_9d40, 0x004e_bef0, 0x0040_6d00, 0x004e_b540, 0x004e_bbe0, 0x004e_56c0, 0x004e_b220, 0x00b6_b260, 0x00b6_b8d0, 0x004e_cb60, 0x00b9_88e0, 0x00b8_a9e0, 0x00b8_ab10, 0x00b9_8180, 0x00b8_c730, 0x004e_c800, 0x00b6_b790, 0x00b8_a8e0, 0x004e_3520, 0x004e_3d60, 0x00ec_408c],
        data: [];
    tes_water_system_update_lod_water: 0x004e_3320, [Object(0), Object(1), Of(&[0, 1, 0x6b00, 0x100])], floats: false,
        answers: [0x004e_62e0, 0x004e_8030, 0x00a5_9d30, 0x006e_5cc0, 0x004e_58a0, 0x0066_b0d0, 0x004e_3520],
        data: [];
    tes_water_system_update_water_shader_properties: 0x004e_3520, [Object(0), Object(1)], floats: false,
        answers: [0x004e_3590],
        data: [];
    tes_water_system_update_water_shader_properties_ov2: 0x004e_3590, [Object(0), Object(1), Word], floats: true,
        answers: [0x004e_8030, 0x00a5_9d30],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0101_e568, 0x0000_0000), (0x0101_e56c, 0x406f_e000)];
    fn_004e3d60: 0x004e_3d60, [Object(0), Object(1)], floats: true,
        answers: [0x0058_0080, 0x00b9_b7f0, 0x004e_8030, 0x00a5_9d30, 0x004e_45a0, 0x0063_3c90, 0x0058_00e0, 0x0045_68c0, 0x0045_cec0, 0x00b6_e110, 0x0066_b0d0, 0x006e_5cc0, 0x0057_c850, 0x004e_44b0, 0x004e_4470, 0x004e_44f0, 0x004e_4430, 0x00b9_75f0, 0x0084_d310],
        data: [(0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0102_3128, 0xa000_0000), (0x0102_312c, 0x3f91_df46)];
    fn_004e45a0: 0x004e_45a0, [Object(0), Word], floats: false,
        answers: [0x006e_5cc0],
        data: [];
    tes_water_system_add_placeable_water: 0x004e_46b0, [Object(0), Word], floats: false,
        answers: [0x004e_4730],
        data: [];
    tes_water_system_add_placeable_water_ov2: 0x004e_4730, [Object(0), Word, Word, Word], floats: true,
        answers: [0x004b_4500, 0x004a_0c10, 0x0049_e2f0, 0x0049_e390, 0x0057_5830, 0x0041_3f40, 0x004e_3590, 0x0076_b660, 0x004e_d5f0, 0x007b_5330, 0x004e_d8c0, 0x004e_65d0, 0x004e_5640],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_3ea4, 0x3c23_d70a), (0x0101_6970, 0x7f7f_ffff), (0x0101_7d00, 0x3a83_126f)];
    fn_004e4c80: 0x004e_4c80, [Object(0), Word, Word, Word, Word, Of(&[0, 1, 0x6b00, 0x100])], floats: true,
        answers: [0x0055_a2f0, 0x0048_4490, 0x00aa_13e0, 0x00b6_abb0, 0x00a5_b230, 0x0043_9410, 0x00a5_a040, 0x00b5_7e30, 0x0049_ec80, 0x0058_60c0, 0x0058_0330, 0x0057_5690, 0x00b4_e150, 0x00a5_9c60, 0x0076_b660, 0x004e_d5f0, 0x004b_4500, 0x004a_0c10, 0x004e_65d0],
        data: [];
    fn_004e5140: 0x004e_5140, [Object(0), Word, Word, Word], floats: false,
        answers: [0x0049_f590, 0x004e_8030, 0x00a5_9d30, 0x0066_b0d0, 0x004e_52c0, 0x004e_6620],
        data: [];
    tes_water_system_remove_placeable_water: 0x004e_5370, [Object(0), Word, Word, Word], floats: true,
        answers: [0x004b_4500, 0x004a_0c10, 0x0049_e2f0, 0x0049_e390, 0x0049_f590, 0x004e_8030, 0x00a5_9d30, 0x0066_b0d0, 0x004e_52c0, 0x004e_6620, 0x004e_5640],
        data: [(0x0101_3ea4, 0x3c23_d70a)];
    tes_water_system_reset_stencil_bit_refs: 0x004e_5640, [Object(0)], floats: false,
        answers: [],
        data: [];
    fn_004e56c0: 0x004e_56c0, [Object(0), Object(1)], floats: false,
        answers: [0x004e_8030, 0x00a5_9d30, 0x0045_bad0, 0x006e_5cc0],
        data: [];
    fn_004e58a0: 0x004e_58a0, [Object(0), Object(1), Word, Word], floats: false,
        answers: [0x00b6_da10, 0x0066_b0d0, 0x004e_8030, 0x00a5_9d30],
        data: [];
    fn_004e59f0: 0x004e_59f0, [Object(0), Word, Word, Float], floats: true,
        answers: [0x004b_4500, 0x004a_0c10, 0x0054_7770, 0x0049_e2f0, 0x0049_e390],
        data: [(0x0101_3ea4, 0x3c23_d70a)];
    tes_water_system_remove_tes_object_from_water_group_ov2: 0x004e_5e50, [Object(0), Word, Word], floats: false,
        answers: [0x0049_f590, 0x0085_3130, 0x0040_5430],
        data: [];
    fn_004e5fe0: 0x004e_5fe0, [Object(0), Word], floats: false,
        answers: [0x0042_f1d0, 0x004b_9ba0, 0x006b_7f20, 0x0057_b240, 0x0049_f590, 0x0085_3130, 0x0040_5430],
        data: [];
    fn_004e6370: 0x004e_6370, [Object(0), Of(&[0, 1, 0x6b00, 0x100]), Of(&[0, 1, 0x6b00, 0x100]), Of(&[0, 1, 0x6b00, 0x100])], floats: false,
        answers: [],
        data: [];
    fn_004e6580: 0x004e_6580, [Word], floats: true,
        answers: [],
        data: [(0x0101_ffa0, 0xa000_0000), (0x0101_ffa4, 0x3fb9_9999)];
    fn_004e6620: 0x004e_6620, [Object(0), Of(&[0, 1, 0x6b00, 0x100]), Of(&[0, 1, 0x6b00, 0x100])], floats: false,
        answers: [0x00a5_9d30, 0x0066_b0d0, 0x004e_8030, 0x00b6_da10, 0x004e_6a00, 0x004e_69e0, 0x004e_6a20, 0x00ba_1250, 0x00ad_8ce0, 0x00ad_8d10, 0x004e_6a40, 0x004e_6370],
        data: [];
    tes_water_system_update_water_sounds: 0x004e_6a80, [Object(0)], floats: true,
        answers: [0x0093_bba0, 0x0045_7070, 0x0040_8840, 0x0055_0200, 0x0058_7550, 0x0045_72e0, 0x004b_29b0, 0x0045_8e20, 0x004e_7560, 0x00ad_8ce0, 0x004b_3890, 0x00ad_8b60, 0x00ad_8930, 0x00ad_88f0, 0x00ad_8d10, 0x00ad_8830, 0x0054_7770, 0x00ad_73b0],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_5f5c, 0xff7f_ffff), (0x0101_7b78, 0x4120_0000), (0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000), (0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff)];
    tes_water_system_create_quad_data: 0x004e_7770, [Word, Float, Float, Word, Word, Of(&[0, 1, 0x6b00, 0x100]), Of(&[0, 1, 0x6b00, 0x100])], floats: true,
        answers: [0x0040_1050, 0x0040_1030, 0x00aa_1070, 0x0044_f440, 0x00ec_658f, 0x00aa_13e0, 0x00a7_b630],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000)];
    fn_004e8160: 0x004e_8160, [Object(0), Object(1), Word, Float], floats: true,
        answers: [0x004e_7730, 0x004e_7680, 0x00aa_13e0, 0x00b6_abb0, 0x0043_9410, 0x00b5_7e30, 0x004e_8030, 0x00a5_9d30, 0x00b6_ab20, 0x006e_5cc0, 0x004b_c320, 0x0066_b0d0],
        data: [];
    fn_004e83e0: 0x004e_83e0, [Word, Object(0)], floats: true,
        answers: [0x0045_7990],
        data: [];
    tes_water_system_add_ripple: 0x004e_8510, [Object(0), Float, Float, Float, Float], floats: true,
        answers: [0x0058_9850, 0x0049_e390, 0x004e_d290, 0x0066_b0d0, 0x004e_8160, 0x00a5_9c60, 0x006d_b840],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_6248, 0x3f00_0000), (0x0102_295c, 0xbf00_0000), (0x0102_319c, 0xc400_0000), (0x0102_31a0, 0x4400_0000)];
    fn_004e8950: 0x004e_8950, [Object(0)], floats: false,
        answers: [0x004e_83e0],
        data: [];
    fn_004e8a00: 0x004e_8a00, [Object(0)], floats: true,
        answers: [0x004e_83e0, 0x0088_5520, 0x0049_38e0, 0x004e_8160, 0x0066_b0d0, 0x0085_3130, 0x0084_4700, 0x0040_5430],
        data: [(0x0101_6248, 0x3f00_0000), (0x0102_295c, 0xbf00_0000), (0x0102_319c, 0xc400_0000), (0x0102_31a0, 0x4400_0000)];
    tes_water_system_update_water_displacement_simulation: 0x004e_8ec0, [Object(0)], floats: true,
        answers: [0x00b6_b790, 0x004e_d290, 0x0066_b0d0, 0x00b6_b260, 0x00b6_b8d0, 0x004e_9550, 0x0040_8840, 0x0040_6cc0, 0x00a5_9c60, 0x00a5_9d30, 0x006e_5cc0, 0x004b_c320, 0x004b_9ba0, 0x006b_7f20, 0x006d_b840, 0x00b9_7550, 0x00b6_da10],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_3ea4, 0x3c23_d70a), (0x0101_6248, 0x3f00_0000), (0x0101_8180, 0x3f19_999a), (0x0101_db80, 0x0000_0000), (0x0101_db84, 0x4010_0000), (0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000), (0x0102_295c, 0xbf00_0000), (0x0102_31a4, 0x3f7c_28f6), (0x0102_31a8, 0x3ecc_cccd)];
    fn_004e9550: 0x004e_9550, [Object(0)], floats: true,
        answers: [0x00a7_12f0, 0x0040_8840, 0x00a5_9c60, 0x00a7_01b0, 0x004a_0dd0, 0x004a_0eb0, 0x00a6_94a0, 0x004e_8030, 0x00a5_9d30, 0x004e_62e0, 0x00b6_9f30, 0x00b9_94f0, 0x004a_0f60, 0x00a6_fae0],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_6970, 0x7f7f_ffff), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0101_e2bc, 0x3dcc_cccd), (0x0101_e2c0, 0x0000_0000), (0x0101_e2c4, 0x4049_0000), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff)];
    fn_004e9ce0: 0x004e_9ce0, [Word, Small], floats: false,
        answers: [],
        data: [];
    fn_004e9d40: 0x004e_9d40, [Object(0), Word, Object(1), Of(&[0, 1, 0x6b00, 0x100])], floats: true,
        answers: [0x00aa_13e0, 0x00a7_12f0, 0x0066_b0d0, 0x00c4_bf40, 0x00b6_60d0, 0x004e_d900, 0x004e_8030, 0x00a5_9d30, 0x0045_bad0, 0x006e_5cc0, 0x0076_b660, 0x0045_c9a0, 0x0058_6170, 0x006f_d150, 0x006f_d1a0, 0x006f_d1b0, 0x004e_62e0, 0x0041_f140, 0x0085_3130, 0x0084_4700, 0x00ba_3390, 0x00ba_30f0],
        data: [];
    fn_004eaa00: 0x004e_aa00, [Object(0), Word], floats: true,
        answers: [0x00aa_13e0, 0x00a7_12f0, 0x0066_b0d0, 0x00c4_bf40, 0x00b6_60d0, 0x004e_d900, 0x0076_b660, 0x0058_6170, 0x006f_d150, 0x006f_d1a0, 0x006f_d1b0, 0x00ba_3390, 0x00ba_30f0],
        data: [];
    fn_004eaf80: 0x004e_af80, [Word, Word], floats: true,
        answers: [0x00aa_13e0, 0x00a7_12f0, 0x0066_b0d0, 0x00c4_bf40, 0x00b6_60d0, 0x004e_d900, 0x0076_b660, 0x00ba_3390, 0x00ba_30f0],
        data: [];
    fn_004eb220: 0x004e_b220, [Object(0), Object(1)], floats: true,
        answers: [0x00b6_e110, 0x0066_b0d0, 0x006f_d150, 0x00b6_b260, 0x00b6_b8d0, 0x004a_0dd0, 0x00ba_3130, 0x004e_cef0, 0x00b9_8280, 0x00b6_c0d0, 0x00b6_b790],
        data: [];
    fn_004eb540: 0x004e_b540, [Object(0)], floats: true,
        answers: [0x00b6_e110, 0x0066_b0d0, 0x006f_d150, 0x00b6_b260, 0x00b6_b8d0, 0x004a_0dd0, 0x00ba_3130, 0x004e_cef0, 0x00b9_8280, 0x00b6_c0d0, 0x00b6_b790, 0x004e_bb70, 0x00ba_37a0, 0x004e_ba20, 0x00b9_7550, 0x00b6_da10, 0x004e_ba90, 0x00ba_3a00],
        data: [(0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000)];
    fn_004ebbe0: 0x004e_bbe0, [Object(0)], floats: true,
        answers: [0x00b6_e110, 0x0066_b0d0, 0x006f_d150, 0x00b6_b260, 0x00b6_b8d0, 0x004a_0dd0, 0x00ba_3130, 0x004e_cef0, 0x00b9_8280, 0x00b6_c0d0, 0x00b6_b790],
        data: [];
    fn_004ebef0: 0x004e_bef0, [Object(0), Word, Object(1)], floats: true,
        answers: [0x00aa_13e0, 0x00a7_12f0, 0x0066_b0d0, 0x0044_0490, 0x00a5_9c60, 0x00b6_60d0, 0x00b6_e110, 0x004e_8030, 0x00a5_9d30, 0x004e_62e0, 0x006e_5cc0, 0x0045_c9a0, 0x0076_b660, 0x0085_3130, 0x0084_4700, 0x0041_f140, 0x00ba_3390, 0x00ba_30f0],
        data: [];
    fn_004ec800: 0x004e_c800, [Object(0), Object(1), Small], floats: true,
        answers: [0x004a_0dd0, 0x00ba_3130, 0x00b9_8070, 0x00b9_8180, 0x00b9_80c0, 0x00b9_8230, 0x004e_cef0, 0x00b9_8280, 0x00b6_c0d0, 0x0066_b0d0],
        data: [];
    fn_004ecb60: 0x004e_cb60, [Object(0), Word, Object(1), Word, Small], floats: true,
        answers: [0x00b9_8380, 0x00a7_12f0, 0x0044_0490, 0x004a_0dd0, 0x00a5_9c60, 0x004a_0eb0, 0x00a6_94a0, 0x004e_8030, 0x00a5_9d30, 0x004e_62e0, 0x00b6_9f30, 0x00b9_94f0, 0x004a_0f60, 0x00a6_fae0],
        data: [];
    fn_004ecef0: 0x004e_cef0, [Word, Float, Float, Float, Float, Word], floats: true,
        answers: [0x004e_d110, 0x004e_d190],
        data: [(0x00fd_f418, 0x00d8_15ce), (0x00fd_f424, 0x00d8_1624), (0x00fd_f428, 0x00d8_1610), (0x00fd_f42c, 0x00d8_15fa), (0x00fd_f430, 0x00d8_15e4)];
    fn_004ed3e0: 0x004e_d3e0, [Object(0)], floats: false,
        answers: [0x0066_b0d0, 0x004e_58a0, 0x00b6_da10, 0x004e_d900, 0x0045_cec0, 0x004a_1a30],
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
    map_marker_data_load: 0x0043_8ca0, [Object(0), Object(1)], floats: false,
        answers: [0x0047_26b0, 0x0047_26f0, 0x0047_2890, 0x0048_7050, 0x0047_2840, 0x0047_27f0, 0x0047_24f0],
        data: [];
    ni_form_array_get_index_for_form: 0x004d_6100, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    grid_cell_array_ctor: 0x004b_a280, [Object(0)], floats: true,
        answers: [0x0063_3c90, 0x0040_3d30, 0x0066_b0d0],
        data: [];
    fn_004d50e0: 0x004d_50e0, [Object(0), Word], floats: true,
        answers: [],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0102_0998, 0x0000_0000), (0x0102_099c, 0x4014_0000)];
    fn_004d5a90: 0x004d_5a90, [Object(0)], floats: true,
        answers: [],
        data: [(0x0102_09a8, 0x2000_0000), (0x0102_09ac, 0x3fa1_1111)];
}
