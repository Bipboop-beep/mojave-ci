//! The explored worlds of the functions in `engine_typed::ai`: what each takes, which callees answer made-up words and
//! the constants it reads.

use super::explore::Arg::{Float, Object, Of, Small, Word};

worlds! {
    combat_action_move_start_movement_procedure: 0x0097_bed0, [Word, Word], floats: true,
        answers: [0x009d_69f0, 0x0098_01b0],
        data: [];
    fn_0098fdf0: 0x0098_fdf0, [Word], floats: false,
        answers: [],
        data: [];
    fn_009900f0: 0x0099_00f0, [Object(0)], floats: false,
        answers: [0x0099_0320, 0x0098_63b0, 0x0098_a3c0],
        data: [];
    combat_group_strategy_get_combat_group_strategy_by_name: 0x0099_0250, [Object(0)], floats: false,
        answers: [0x0040_6d30, 0x00ec_a7f4, 0x0048_12f0, 0x00ec_408c],
        data: [];
    combat_group_data_sort_ranged_members: 0x0099_0640, [Object(0)], floats: true,
        answers: [0x00ec_5ec0, 0x00ec_408c],
        data: [];
    combat_group_strategy_flank_execute: 0x0099_0930, [Object(0), Object(1), Object(2)], floats: true,
        answers: [0x0099_0640],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000)];
    fn_009a32a0: 0x009a_32a0, [Object(0), Word, Small], floats: false,
        answers: [0x006d_bde0, 0x006d_bfc0, 0x006d_be40, 0x006d_bee0],
        data: [];
    fn_009a3480: 0x009a_3480, [Object(0), Word, Small], floats: false,
        answers: [0x0084_54f0, 0x006a_2770, 0x009a_3950, 0x0072_ba80],
        data: [];
    fn_009a3610: 0x009a_3610, [Object(0), Word, Small], floats: false,
        answers: [0x0084_54f0, 0x009a_3c50, 0x009a_3a80, 0x0072_ba80],
        data: [];
    fn_00997cf0: 0x0099_7cf0, [Object(0)], floats: true,
        answers: [0x0057_5ca0, 0x0098_87b0, 0x0098_1940, 0x0099_a530, 0x009a_03d0, 0x006e_4650, 0x009a_9630, 0x0098_cd50, 0x009a_0790, 0x009a_0a40, 0x0098_de00, 0x009a_0910, 0x009a_0c50, 0x0057_5650, 0x009a_0a80, 0x0098_1380, 0x0049_97b0, 0x0047_6b70, 0x0098_1520, 0x009a_5670, 0x0089_4900, 0x0099_93c0],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_622c, 0x3e80_0000), (0x0101_6248, 0x3f00_0000), (0x0101_62c0, 0x4000_0000), (0x0101_6970, 0x7f7f_ffff), (0x0101_de30, 0x0000_0000), (0x0101_de34, 0x3fe8_0000), (0x0101_e2bc, 0x3dcc_cccd), (0x0102_31d8, 0x0000_0000), (0x0102_31dc, 0x4070_0000), (0x0108_df70, 0x7f7f_ffff)];
    fn_00998a50: 0x0099_8a50, [Object(0)], floats: true,
        answers: [0x0098_1970, 0x004d_ff00, 0x0094_4460, 0x0099_93c0, 0x0099_2720, 0x0099_f6d0, 0x009a_1010, 0x009a_1060, 0x006e_9bd0, 0x009a_1400, 0x0090_57d0, 0x0080_0190, 0x0099_9260, 0x0098_1990, 0x008a_6840, 0x0098_3970],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_62c0, 0x4000_0000), (0x0101_712c, 0x40a0_0000)];
    fn_009993c0: 0x0099_93c0, [Object(0)], floats: true,
        answers: [0x0057_5650, 0x0099_a2a0, 0x0040_3d30, 0x009a_37e0, 0x009a_3750, 0x004b_f220, 0x004d_4830, 0x0040_5c00, 0x008b_c9d0, 0x0078_81d0, 0x004b_cdb0, 0x007c_b2e0, 0x0052_5980, 0x0099_62f0, 0x004c_7300, 0x008a_8870, 0x004c_8f30, 0x008a_8840, 0x0098_f1f0, 0x0064_6060, 0x0052_2c80, 0x009a_9180, 0x0052_5a90, 0x0099_2720, 0x0052_72b0, 0x0096_a5f0, 0x009a_3810],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_62c0, 0x4000_0000), (0x0101_6970, 0x7f7f_ffff), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0102_f078, 0x0000_0000), (0x0102_f07c, 0x40c3_8800), (0x0106_b798, 0x0000_0000), (0x0106_b79c, 0x412e_8480), (0x0108_dfac, 0x4b18_967f)];
    combat_state_find_combat_location: 0x0099_ac20, [Object(0), Word], floats: true,
        answers: [0x006d_3150, 0x0099_7480, 0x0099_7440, 0x0099_7400, 0x0098_90e0, 0x0099_b8e0, 0x0099_e190, 0x0099_d030, 0x008b_e1b0, 0x0099_b5a0, 0x0099_ebe0, 0x0099_f480, 0x0098_bc00, 0x0057_1600, 0x008b_e420, 0x0057_5ca0, 0x009a_02a0, 0x0057_5650, 0x0097_acb0, 0x006d_3370, 0x0040_1030],
        data: [(0x0101_e704, 0x4300_0000), (0x0108_df70, 0x7f7f_ffff)];
    fn_0099b5a0: 0x0099_b5a0, [Object(0), Object(1), Word, Word], floats: true,
        answers: [0x0052_5a90, 0x009a_7f00, 0x009a_8050, 0x0098_90e0, 0x0057_5ca0, 0x009a_8460, 0x0099_2720, 0x009a_7670, 0x009a_7e00],
        data: [(0x0101_2054, 0xbf80_0000), (0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000), (0x0108_e058, 0x0000_0000), (0x0108_e05c, 0x40f0_0000)];
    fn_0099b8e0: 0x0099_b8e0, [Object(0), Word, Object(1), Word, Word, Word], floats: true,
        answers: [0x009a_9180, 0x009a_0b00, 0x006e_4080, 0x006d_ce10, 0x006d_3ac0, 0x0098_9eb0, 0x0098_9e20, 0x006d_bde0, 0x006d_62e0, 0x0099_c210, 0x006e_4570, 0x006e_4740, 0x006e_4430, 0x006d_ad70, 0x0099_5890],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_7a3c, 0x4580_0000), (0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000), (0x0101_8bfc, 0x4500_0000), (0x0102_1928, 0x0000_0000), (0x0102_192c, 0x4008_0000), (0x0102_2958, 0x461c_4000), (0x0102_31a0, 0x4400_0000)];
    fn_0099c230: 0x0099_c230, [Object(0), Object(1), Object(2), Word, Object(3), Word, Word, Of(&[0, 1, 2]), Object(4), Object(5), Float, Float, Object(6), Object(7), Small], floats: true,
        answers: [0x0069_6540, 0x009a_0d70, 0x008b_e1b0, 0x0098_35d0, 0x009a_93a0, 0x0099_cec0, 0x006d_d0d0, 0x006d_ed70, 0x0057_5ca0, 0x009a_0260, 0x0098_9700, 0x0045_7990, 0x008a_0b10, 0x009a_5670, 0x0099_cc60, 0x0099_ca00, 0x009a_7940],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000), (0x0103_2adc, 0x4380_0000)];
    combat_state_find_best_dodge_location: 0x0099_e190, [Object(0), Object(1), Word, Word, Float, Float], floats: true,
        answers: [0x008b_e1b0, 0x0057_5650, 0x006d_cd70, 0x004a_0c10, 0x004b_3800, 0x0040_1050, 0x009a_5670, 0x006d_7490, 0x0058_9850, 0x009a_7940, 0x009a_0260, 0x005a_00a0, 0x0045_7910, 0x0040_8840, 0x006d_d4f0, 0x006d_6f80, 0x006d_ce10, 0x006d_7a40],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_6970, 0x7f7f_ffff), (0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000), (0x0102_40b0, 0x0000_0000), (0x0102_40b4, 0x4020_0000)];
    fn_0099e840: 0x0099_e840, [Object(0), Float, Float, Float, Float, Object(1), Small], floats: true,
        answers: [],
        data: [];
    fn_009a3ef0: 0x009a_3ef0, [Object(0)], floats: false,
        answers: [0x004b_9ba0, 0x006b_7f20, 0x009a_3fb0, 0x0043_8af0, 0x009a_4420],
        data: [];
    fn_009a4120: 0x009a_4120, [Object(0), Word, Word], floats: false,
        answers: [0x0085_3130, 0x009a_3fb0, 0x0040_5430, 0x009a_4320],
        data: [];
    fn_009a41e0: 0x009a_41e0, [Object(0), Word], floats: false,
        answers: [0x0085_3130, 0x0040_5430, 0x009a_3fb0],
        data: [];
    combat_world_state_array_update: 0x009a_a4e0, [Object(0), Word], floats: true,
        answers: [0x009a_a4b0, 0x0097_f470, 0x0057_5650, 0x009a_9370, 0x009a_02a0, 0x009a_ad00, 0x008a_1710, 0x0052_2c80, 0x0089_3590, 0x0098_a310, 0x0000_ba00, 0x0000_5500],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_6970, 0x7f7f_ffff), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0101_ecb8, 0x0000_0000), (0x0101_ecbc, 0x4090_0000), (0x0101_ffa0, 0xa000_0000), (0x0101_ffa4, 0x3fb9_9999), (0x0108_cb08, 0x0000_0000), (0x0108_cb0c, 0x4122_0000)];
    fn_009aad20: 0x009a_ad20, [Object(0), Word, Word], floats: false,
        answers: [],
        data: [];
    combat_world_state_array_is_true: 0x009a_adc0, [Object(0), Word, Word], floats: false,
        answers: [],
        data: [];
    fn_008d46f0: 0x008d_46f0, [Object(0)], floats: true,
        answers: [0x00ec_43fb],
        data: [];
    fn_008d4750: 0x008d_4750, [Object(0)], floats: true,
        answers: [0x00ec_43fb],
        data: [];
    fn_008d4ab0: 0x008d_4ab0, [Object(0), Word], floats: false,
        answers: [0x004a_8b00],
        data: [];
    creature_check_missing_limbs: 0x008d_4b60, [Object(0)], floats: false,
        answers: [0x00ec_43fb, 0x0062_bc10],
        data: [];
    detailed_actor_path_handler_check_goal_reached: 0x009e_8000, [Object(0)], floats: true,
        answers: [0x006d_5340, 0x0040_8840, 0x0047_4cb0, 0x0055_d520, 0x0088_53a0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_6970, 0x7f7f_ffff), (0x0109_2508, 0x0000_0000), (0x0109_250c, 0x40d9_0000)];
    fn_009e8790: 0x009e_8790, [Object(0)], floats: true,
        answers: [],
        data: [];
    detailed_actor_path_handler_warp_to_next_node: 0x009e_8800, [Object(0)], floats: true,
        answers: [0x0058_9850, 0x008b_e350, 0x009e_3c00, 0x006d_cd70, 0x006d_d6f0, 0x0042_fb00, 0x006d_d640, 0x006d_7490, 0x0042_fa40, 0x009d_f010],
        data: [(0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0101_e6ec, 0x4280_0000), (0x0101_e704, 0x4300_0000), (0x0102_90b8, 0x4000_0000), (0x0102_90bc, 0x3fe3_3333)];
    escort_actor_package_data_get_num_escorted_actors_of_type: 0x009f_0a80, [Object(0), Object(1), Object(2)], floats: false,
        answers: [0x008b_c860, 0x0090_5330, 0x0055_d3b0],
        data: [];
    escort_actor_package_data_save_game: 0x009f_0bb0, [Object(0), Object(1)], floats: false,
        answers: [0x0086_5df0, 0x0086_5f20, 0x0086_5ff0],
        data: [];
    escort_actor_package_data_init_load_game: 0x009f_0cf0, [Object(0), Object(1)], floats: false,
        answers: [0x0048_39c0, 0x00ec_43fb, 0x0090_5330, 0x0063_f7b0],
        data: [];
    explosion_ctor_ov2: 0x009a_c200, [Object(0), Object(1), Object(2), Object(3), Word, Word, Word, Word, Word, Word, Word, Word, Word, Word, Word, Word], floats: true,
        answers: [0x0092_eb50, 0x0063_3c90, 0x0042_f730, 0x0093_0700, 0x0057_5830, 0x0056_fa90, 0x0057_5690, 0x0066_b0d0, 0x0042_f780],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_7718, 0x4040_0000)];
    fn_009ac9c0: 0x009a_c9c0, [Object(0), Object(1), Object(2), Object(3), Word, Word, Word, Word, Word, Word, Word, Word, Word, Word, Word, Word], floats: true,
        answers: [0x005e_58f0, 0x009a_c200, 0x0066_e010, 0x0057_2c80, 0x008c_7aa0, 0x0087_ae60],
        data: [];
    explosion_initialize: 0x009a_cd60, [Object(0)], floats: true,
        answers: [0x008d_7510, 0x0045_7990, 0x009a_d630, 0x0052_99a0, 0x009b_2940, 0x009a_d670, 0x009a_cd00, 0x0057_5d70, 0x0046_98a0, 0x009b_13a0, 0x0042_2220, 0x009b_1260, 0x0054_ca90, 0x0054_8230, 0x0054_97a0, 0x0047_6ab0, 0x004b_6220, 0x009b_1090, 0x00ad_8ce0, 0x008d_1960, 0x004a_4240, 0x0068_9210, 0x00ad_7550, 0x00ad_8b60, 0x00ad_8830, 0x004b_29b0, 0x00a5_a040, 0x0045_8e20, 0x0096_d450, 0x0076_b660],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_5f5c, 0xff7f_ffff), (0x0101_7b78, 0x4120_0000), (0x0101_84f4, 0x4020_0000), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff), (0x0102_3934, 0x3f26_6666)];
    explosion_init_3d: 0x009a_d670, [Object(0)], floats: true,
        answers: [0x004a_ae30, 0x0045_7990, 0x0047_4cb0, 0x0044_0490, 0x00a5_9780, 0x00a5_bdd0, 0x004a_d050, 0x00aa_13e0, 0x00a5_ecb0, 0x004d_fec0, 0x0056_d580, 0x0056_e950, 0x00c8_f510, 0x0056_f110, 0x0056_d380, 0x00c6_b980, 0x00c4_3660, 0x009a_e0f0, 0x009a_e140, 0x00c8_ef80, 0x0056_d730, 0x004a_d270, 0x0045_43c0, 0x00c6_9f50, 0x00a5_9c60, 0x0057_84b0, 0x0057_8060, 0x004b_6f90, 0x0043_b300, 0x0047_a520, 0x0048_fef0, 0x0047_aab0, 0x00a6_d2d0, 0x00ec_408c],
        data: [(0x0101_6970, 0x7f7f_ffff), (0x0101_712c, 0x40a0_0000), (0x0101_d890, 0x7f7f_ffff), (0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000), (0x0102_918c, 0x4100_0000), (0x0102_f070, 0x0000_0000), (0x0102_f074, 0x4040_0000)];
    fn_009ae5d0: 0x009a_e5d0, [Object(0), Word], floats: true,
        answers: [0x009a_fcc0, 0x009b_13a0, 0x009a_c9a0],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000)];
    explosion_apply_effects: 0x009a_e6e0, [Object(0)], floats: true,
        answers: [0x009a_fef0, 0x009b_2cb0, 0x009a_faf0, 0x00c9_f1e0, 0x009b_2e00, 0x0045_8620, 0x004a_3970, 0x004b_29b0, 0x00a5_a040, 0x0045_8e20, 0x004b_3890, 0x004b_5820, 0x0056_f930, 0x004a_3a70, 0x004a_3c20, 0x0045_7990, 0x004a_3da0, 0x007f_68a0, 0x0043_b4f0, 0x0045_43c0, 0x0069_6c30, 0x0045_7880, 0x00c8_4f10, 0x004f_b7d0, 0x004b_61d0, 0x0047_6b70, 0x0062_2a70, 0x0062_33c0, 0x0062_31a0, 0x008a_ff30, 0x0062_3090, 0x0041_3f40, 0x004a_4240, 0x0040_6cc0, 0x00c8_5ef0, 0x00c7_fa90, 0x0045_19d0, 0x004a_37b0, 0x004a_3fe0, 0x00cb_9900, 0x004a_0c10, 0x0068_90b0, 0x00ad_7480, 0x00ad_8b60, 0x00ad_8830, 0x004a_3bc0, 0x009b_00a0, 0x009b_2d30, 0x00ec_408c],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6088, 0x3fc0_0000), (0x0101_62c0, 0x4000_0000), (0x0101_712c, 0x40a0_0000), (0x0101_7868, 0x41a0_0000), (0x0101_7b78, 0x4120_0000), (0x0101_e340, 0x4200_0000), (0x0101_e568, 0x0000_0000), (0x0101_e56c, 0x406f_e000), (0x0101_e570, 0x4080_0000), (0x0101_e57c, 0x4180_0000), (0x0102_3934, 0x3f26_6666)];
    fn_009afaf0: 0x009a_faf0, [Object(0), Word, Word], floats: false,
        answers: [],
        data: [(0x0104_da48, 0x7f7f_ffee)];
    fn_009afef0: 0x009a_fef0, [Object(0)], floats: false,
        answers: [0x009a_fed0, 0x0043_b4f0, 0x004b_5a20, 0x0056_f930, 0x0051_7630, 0x009b_0920],
        data: [];
    explosion_process_targets: 0x009b_00a0, [Object(0)], floats: true,
        answers: [0x0045_7990, 0x0052_99a0, 0x008a_5300, 0x005a_c750, 0x009b_0f80, 0x0096_3eb0, 0x009b_1810, 0x009b_4d90, 0x009b_5770, 0x0089_a760, 0x0064_6400, 0x009b_0d70, 0x00c6_a350, 0x00a5_9c60],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0102_918c, 0x4100_0000)];
    fn_009b0920: 0x009b_0920, [Object(0), Object(1)], floats: true,
        answers: [0x0045_8620, 0x004a_0c10, 0x0043_b4f0, 0x004b_5a20, 0x0056_f930, 0x0062_b520, 0x009b_0bf0, 0x0047_6b70, 0x009b_0c90, 0x00ec_408c],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_009b0e00: 0x009b_0e00, [Object(0), Object(1), Small, Small], floats: false,
        answers: [0x005a_e3d0],
        data: [];
    fn_009b0f80: 0x009b_0f80, [Object(0)], floats: true,
        answers: [],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_6408, 0x4000_0000), (0x0101_640c, 0x3f84_7ae1)];
    fn_009b1320: 0x009b_1320, [Object(0)], floats: true,
        answers: [],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000)];
    fn_009b13a0: 0x009b_13a0, [Object(0)], floats: true,
        answers: [0x0042_2350],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_3ea4, 0x3c23_d70a)];
    fn_009b1450: 0x009b_1450, [Object(0)], floats: false,
        answers: [0x0044_5750],
        data: [];
    fn_009b1510: 0x009b_1510, [Object(0), Object(1), Object(2), Float], floats: true,
        answers: [0x008b_3ef0, 0x009b_1630],
        data: [];
    fn_009b1630: 0x009b_1630, [Object(0), Object(1), Word, Float], floats: true,
        answers: [0x005a_e3d0],
        data: [];
    explosion_run_los_pick: 0x009b_1810, [Object(0), Word, Word, Word, Object(1)], floats: true,
        answers: [0x0045_43c0, 0x00c8_2870, 0x0040_1050, 0x004a_3c20, 0x0093_06d0, 0x0081_9250, 0x004a_3da0, 0x004a_3eb0, 0x004a_3a70, 0x0069_6c30, 0x0045_7990, 0x004b_3890, 0x0045_8e20, 0x004a_3bc0, 0x00ec_408c],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_81e8, 0x41c8_0000), (0x0108_f2a8, 0xf5c2_8f5c), (0x0108_f2ac, 0xbfef_5c28)];
    fn_009b22c0: 0x009b_22c0, [Object(0), Object(1)], floats: false,
        answers: [0x0093_2a00, 0x0086_4980, 0x0086_48e0, 0x0086_48a0, 0x0048_39c0, 0x00ec_43fb, 0x0066_e330, 0x0042_f780],
        data: [];
    fn_009b2790: 0x009b_2790, [Object(0), Word], floats: true,
        answers: [0x0093_2f60, 0x0042_f780, 0x009a_c910],
        data: [];
    fn_009b2940: 0x009b_2940, [Object(0)], floats: true,
        answers: [0x0045_43c0, 0x0054_1c80, 0x004a_3e00, 0x004b_5820, 0x0056_f930, 0x009b_2db0, 0x00ec_408c],
        data: [(0x0101_5f5c, 0xff7f_ffff), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff)];
    fn_009b2ed0: 0x009b_2ed0, [Object(0), Word, Word, Small], floats: false,
        answers: [0x0062_12c0, 0x009b_3080, 0x00ec_408c],
        data: [];
    follower_barks_trigger_follower_bark: 0x008d_5cb0, [Word, Word], floats: false,
        answers: [0x0045_7fe0, 0x008d_5750, 0x0063_f7b0, 0x00ec_61c0, 0x005a_e3d0, 0x008d_6000, 0x008d_6050],
        data: [];
    fn_008d6050: 0x008d_6050, [Object(0)], floats: true,
        answers: [0x008d_5910, 0x0061_a720, 0x00ec_43fb, 0x0057_ad20, 0x0061_b320, 0x0057_ace0, 0x00ad_8e60, 0x0087_f3d0, 0x0083_c850, 0x005a_c750, 0x005c_90d0, 0x0056_4480, 0x0048_4490, 0x0057_5690, 0x0057_5830],
        data: [(0x0101_2054, 0xbf80_0000)];
    fn_008d66b0: 0x008d_66b0, [], floats: false,
        answers: [0x0040_3d30, 0x0040_6d00, 0x0044_7080, 0x0041_3f40, 0x0044_a670, 0x0040_6d30, 0x0043_8170, 0x00a5_b950, 0x0043_81b0, 0x00ec_408c],
        data: [];
    fn_008d68d0: 0x008d_68d0, [], floats: false,
        answers: [0x0041_3f40, 0x0045_a5e0, 0x0040_1030],
        data: [];
    fn_008d6970: 0x008d_6970, [Word, Float, Object(0)], floats: true,
        answers: [0x00a5_9c60, 0x004b_45b0, 0x0043_f8d0],
        data: [];
    high_process_calculate_move_mode: 0x008d_aa20, [Object(0), Object(1), Float, Float, Float, Small, Small], floats: true,
        answers: [0x0088_46e0],
        data: [];
    high_process_setup_special_idle: 0x008d_ab40, [Object(0), Object(1), Object(2), Word, Small, Small, Small], floats: false,
        answers: [0x0093_44a0, 0x0068_0c30, 0x008b_2010, 0x0049_8f80, 0x008a_7570, 0x0060_0950, 0x0049_8d30],
        data: [];
    high_process_process_greet: 0x008d_be30, [Object(0), Object(1), Object(2), Word, Small, Small, Small], floats: true,
        answers: [0x0061_b320, 0x005c_90d0, 0x0093_3150, 0x0057_ad20, 0x0057_ace0, 0x0057_ad60, 0x00ad_8e60, 0x0040_48e0, 0x0083_c850, 0x008a_40e0, 0x005a_c750, 0x0093_4250, 0x00ad_9060, 0x0042_edb0, 0x0087_faa0, 0x008a_3b30, 0x008b_3bd0, 0x008b_b520, 0x00ad_8930, 0x008d_d860, 0x008a_2ed0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    high_process_attack_callback: 0x008d_9360, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    high_process_high_process: 0x008d_7510, [Object(0)], floats: true,
        answers: [0x0091_3fe0, 0x00ec_782f, 0x0063_3c90, 0x006e_bf60, 0x0064_65f0, 0x0066_b0d0, 0x0044_b070],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_7868, 0x41a0_0000)];
    high_process_enter_combat: 0x0090_01c0, [Object(0), Word, Word, Small, Small, Word, Small, Small, Small, Small, Small, Small, Small, Word], floats: true,
        answers: [0x0091_6880],
        data: [];
    high_process_add_avoid_pathing_area: 0x0090_42a0, [Object(0), Object(1), Float, Float, Float, Float, Float, Float, Object(2), Object(3)], floats: true,
        answers: [0x005a_e3d0, 0x008b_3bd0, 0x0089_82c0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_6970, 0x7f7f_ffff), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff)];
    hit_data_initialize_hit_data_ov3: 0x009b_5170, [Object(0), Word, Word, Word, Word], floats: true,
        answers: [0x004b_cdb0, 0x0049_97b0, 0x0066_ef20, 0x004b_df00, 0x0064_6310, 0x0064_6260, 0x0066_ef50, 0x009b_7060, 0x009b_5a30, 0x009b_6620, 0x009b_73d0],
        data: [(0x0103_c7c8, 0xa000_0000), (0x0103_c7cc, 0x3fa9_9999)];
    hit_data_initialize_hit_data_ov4: 0x009b_5650, [Object(0), Word, Word, Word, Word], floats: true,
        answers: [0x004b_cdb0, 0x009b_7060, 0x009b_5a30, 0x009b_6620, 0x009b_73d0],
        data: [];
    hit_data_initialize_impact_data: 0x009b_58d0, [Object(0), Word, Word, Float, Word], floats: true,
        answers: [0x008b_3d70, 0x008b_3ef0, 0x009b_5a30, 0x009b_73d0],
        data: [(0x0101_622c, 0x3e80_0000)];
    hit_data_set_targeted_limb: 0x009b_6620, [Object(0), Word], floats: true,
        answers: [0x005e_5130, 0x009c_3ee0, 0x004a_0c10, 0x008a_5340, 0x008a_ff80, 0x009b_7870, 0x0062_6dd0, 0x0045_43c0, 0x0062_6d20, 0x0062_6b30, 0x004b_5820, 0x0056_f930, 0x0045_8620, 0x008b_3ef0, 0x009b_79d0, 0x009b_7990, 0x004a_3e00, 0x008a_50f0, 0x00c8_06b0, 0x0082_2650, 0x009b_78e0, 0x0064_7a30, 0x00ec_408c],
        data: [(0x0102_226c, 0x4348_0000), (0x0105_0c48, 0x40c0_0000)];
    hit_data_check_critical_strike: 0x009b_7060, [Object(0)], floats: true,
        answers: [0x0064_6d80, 0x005e_58f0, 0x0049_97b0, 0x008b_c700, 0x0088_b880, 0x008a_0d10, 0x0048_7f50],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000)];
    hit_data_determine_outcome: 0x009b_73d0, [Object(0)], floats: true,
        answers: [0x004b_cdb0, 0x0064_6e50],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000)];
    low_process_get_target_for_package: 0x0090_82d0, [Object(0), Object(1), Object(2)], floats: true,
        answers: [0x0067_4e70, 0x0067_8ec0, 0x0067_80e0, 0x009f_2d40, 0x0041_c8d0, 0x0056_9b80, 0x0067_2f20, 0x0067_58a0, 0x0067_57e0, 0x0067_5830, 0x0046_f280, 0x0067_28a0, 0x0067_2930, 0x0056_7790, 0x00ec_43fb, 0x0097_0a20, 0x0090_5330],
        data: [(0x0101_6970, 0x7f7f_ffff)];
    low_process_check_for_new_package: 0x0090_a1a0, [Object(0), Object(1), Small], floats: true,
        answers: [0x008a_61b0, 0x0090_7700, 0x005a_c750, 0x0086_7d60, 0x0088_1680, 0x0046_f280, 0x0067_8ec0, 0x0067_80e0, 0x008a_6a40, 0x0057_5d70, 0x0056_ae10, 0x007b_3fa0, 0x0090_5330],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_8f7c, 0x4140_0000), (0x0103_0020, 0x459c_4000)];
    low_process_update: 0x0090_ad40, [Object(0), Object(1)], floats: true,
        answers: [],
        data: [];
    low_process_build_mulit_target_object_list: 0x0091_0e20, [Object(0), Word, Word, Word], floats: true,
        answers: [0x0055_d310, 0x004b_f220, 0x004c_8fd0, 0x004c_94f0, 0x00ec_43fb, 0x005a_e3d0, 0x0044_59e0, 0x0067_2f20, 0x0067_58a0, 0x0067_57e0, 0x0067_5830, 0x0055_d520, 0x0046_f280, 0x0067_28a0],
        data: [(0x0101_6970, 0x7f7f_ffff)];
    middle_high_process_load_game: 0x0092_4b90, [Object(0), Word, Word, Word], floats: true,
        answers: [0x00ec_43fb, 0x0092_e730, 0x0085_79e0, 0x0048_39c0, 0x008b_0b00, 0x008b_0bd0, 0x008c_6320, 0x0085_7aa0, 0x00c5_4550, 0x004d_a3f0, 0x0043_2da0, 0x0049_ab00, 0x0080_5d40, 0x005a_e3d0],
        data: [];
    middle_high_process_init_load_game: 0x0092_5490, [Object(0), Word, Word, Word], floats: false,
        answers: [0x00ec_43fb, 0x0091_0250, 0x008c_64d0, 0x0048_39c0, 0x0040_a250, 0x0082_5550, 0x0080_60e0, 0x0063_f7b0, 0x0090_5330],
        data: [];
    middle_high_process_finish_init_load_game: 0x0092_5700, [Object(0), Word, Word, Word], floats: true,
        answers: [0x008d_0e80, 0x00ec_43fb, 0x0095_0a60, 0x00c5_4400, 0x0056_8020, 0x0095_0110, 0x0056_fa00, 0x00a5_82f0, 0x00c5_4550, 0x0050_9920, 0x004b_4500, 0x0093_1d30, 0x0093_06d0, 0x0056_20e0, 0x00c6_9fc0, 0x00c6_a350, 0x00a5_9c60, 0x0080_6130, 0x0085_a3d0],
        data: [(0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000)];
    middle_high_process_revert: 0x0092_6000, [Object(0), Word, Word], floats: true,
        answers: [0x00ec_43fb, 0x0092_e9f0, 0x008b_0b00, 0x008c_65a0, 0x0049_a920, 0x0080_61b0, 0x0047_0470, 0x0047_02f0],
        data: [];
    fn_00926690: 0x0092_6690, [Object(0), Word], floats: true,
        answers: [0x0085_79e0, 0x0056_20e0, 0x0093_1fb0, 0x0092_6980],
        data: [];
    middle_high_process_save_game_ov2: 0x0092_6a20, [Object(0), Word], floats: false,
        answers: [0x0092_ea30, 0x0086_5e50, 0x0086_5df0, 0x0086_5f20, 0x0086_5ff0, 0x008c_65d0, 0x0049_ab40, 0x0080_6a10, 0x0040_a1e0, 0x0086_5db0, 0x0082_54c0, 0x0091_3d60],
        data: [];
    middle_high_process_load_game_ov2: 0x0092_7000, [Object(0), Word], floats: false,
        answers: [0x0092_eaa0, 0x0086_4980, 0x0086_48a0, 0x0048_39c0, 0x00ec_43fb, 0x0086_48e0, 0x0086_4a60, 0x005a_e3d0, 0x008c_6730, 0x0084_a810, 0x0041_8520, 0x004c_8c10, 0x0055_d520, 0x00ec_7750, 0x0057_1760, 0x004b_da70, 0x004b_f220, 0x004c_8f30, 0x005f_9e00, 0x008b_70d0, 0x008a_16d0, 0x0078_d200, 0x0056_59f0, 0x0080_6a90, 0x0091_39b0, 0x0091_3e80],
        data: [];
    middle_high_process_init_load_game_ov2: 0x0092_78d0, [Object(0), Word], floats: false,
        answers: [0x0091_0820, 0x0048_39c0, 0x00ec_43fb, 0x0090_5330, 0x0063_f7b0, 0x008c_6970, 0x0080_6b00, 0x0056_8150, 0x0091_e780, 0x0040_a250, 0x0082_5550, 0x0091_5790, 0x0091_3fb0],
        data: [];
    middle_high_process_finish_load_game: 0x0092_7d70, [Object(0), Word], floats: true,
        answers: [0x008d_1050, 0x008c_6b20, 0x0080_6b50, 0x00c5_4400, 0x0056_fa00, 0x00a5_82f0, 0x00c5_4550, 0x0050_9920, 0x004b_4500, 0x0093_1d30, 0x0093_06d0, 0x0056_20e0],
        data: [(0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000)];
    middle_high_process_revert_ov2: 0x0092_80f0, [Object(0), Word], floats: true,
        answers: [0x0092_eb00, 0x008c_6c80, 0x0047_0470, 0x0049_bb70, 0x0080_6ba0, 0x0091_4ab0, 0x0063_f7b0],
        data: [(0x0101_2054, 0xbf80_0000)];
    middle_high_process_save_char_controller_ov2: 0x0092_8880, [Object(0), Word], floats: false,
        answers: [0x0086_5e50, 0x0081_2b00, 0x0066_ca00],
        data: [];
    middle_high_process_load_char_controller: 0x0092_8a50, [Object(0), Word], floats: true,
        answers: [0x0086_4980, 0x0056_20e0, 0x0093_1fb0, 0x0092_6980, 0x0080_fb00, 0x0055_32a0, 0x00ec_408c],
        data: [];
    middle_high_process_refresh_magic_shader_effects: 0x0092_8d90, [Object(0), Word], floats: true,
        answers: [0x0097_4cb0, 0x004b_e330, 0x004b_d350, 0x0040_a300, 0x0097_4db0, 0x00aa_13e0, 0x0081_f580, 0x0097_3fd0],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_6410, 0x42c8_0000)];
    middle_high_process_move_attached_arrows_to_parent_cell: 0x0092_94b0, [Object(0), Word], floats: false,
        answers: [0x0054_8740, 0x0096_e870],
        data: [];
    middle_high_process_update_aim_sequences: 0x0092_95c0, [Object(0), Word], floats: true,
        answers: [],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_7cf8, 0xa000_0000), (0x0101_7cfc, 0x3eb0_c6f7), (0x0102_3128, 0xa000_0000), (0x0102_312c, 0x3f91_df46), (0x0106_4f68, 0xa000_0000), (0x0106_4f6c, 0xbf91_df46), (0x0108_9b18, 0xa000_0000), (0x0108_9b1c, 0xbeb0_c6f7)];
    fn_00929820: 0x0092_9820, [Object(0), Word], floats: true,
        answers: [0x008b_3bb0],
        data: [(0x0101_2054, 0xbf80_0000)];
    fn_00929960: 0x0092_9960, [Object(0), Word, Small], floats: true,
        answers: [0x0041_cb10, 0x0092_9820, 0x0090_58e0, 0x0047_a030, 0x0090_5910, 0x00ec_adb8],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0103_0ff0, 0x3f4c_cccd)];
    middle_high_process_clear_automatic_shots_to_fire: 0x0092_9d40, [Object(0), Small], floats: true,
        answers: [0x004b_da70, 0x0064_6020],
        data: [];
    middle_high_process_get_automatic_shots_to_fire: 0x0092_9df0, [Object(0), Word], floats: true,
        answers: [0x009c_8cc0, 0x009c_8d60, 0x004b_da70, 0x0064_6020],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    middle_high_process_process_sand_box: 0x0092_9fc0, [Object(0), Word], floats: true,
        answers: [0x0067_6280, 0x009f_56b0, 0x0057_23b0, 0x009f_4680, 0x008b_3bd0, 0x0063_3c90, 0x006d_d4f0, 0x0057_5d70, 0x0045_cec0, 0x006e_2420, 0x008b_3880, 0x0067_5a50, 0x0067_5c20, 0x0067_5de0, 0x008b_3630, 0x006e_2620, 0x009f_3af0, 0x009f_4300, 0x009f_43c0, 0x009f_3c10, 0x009f_4700, 0x0092_a980],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0102_31d0, 0x4316_0000)];
    middle_high_process_process_use_furniture: 0x0092_a9b0, [Object(0), Word, Word], floats: true,
        answers: [0x0092_c680, 0x00c5_4550, 0x008a_dcb0],
        data: [];
    middle_high_process_process_movement_blocked: 0x0092_ac10, [Object(0), Word], floats: true,
        answers: [0x0040_8840, 0x008b_3ab0],
        data: [(0x0101_8f7c, 0x4140_0000), (0x0103_c7c8, 0xa000_0000), (0x0103_c7cc, 0x3fa9_9999)];
    middle_high_process_process_patrol_traveling_to_next_ref: 0x0092_b030, [Object(0), Word, Word], floats: true,
        answers: [0x0057_23b0, 0x0067_8670, 0x008b_3bb0, 0x009d_cbf0, 0x0067_6280, 0x0041_fe90],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_e2c0, 0x0000_0000), (0x0101_e2c4, 0x4049_0000), (0x0101_e340, 0x4200_0000), (0x0101_e6ec, 0x4280_0000), (0x0108_9b20, 0x0000_0000), (0x0108_9b24, 0x40df_a400), (0x0108_9b28, 0x3f6c_cccd)];
    middle_high_process_process_patrol_at_ref: 0x0092_b570, [Object(0), Word, Word], floats: true,
        answers: [0x009f_2ea0, 0x008b_3bb0, 0x0067_6280, 0x0040_8860, 0x0041_fe90, 0x008b_a530],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_e340, 0x4200_0000), (0x0104_ed58, 0x0000_0000), (0x0104_ed5c, 0x4066_8000)];
    middle_high_process_store_damage_nodes: 0x0092_b830, [Object(0), Word, Word], floats: false,
        answers: [0x004a_ae30],
        data: [];
    middle_high_process_update_armor_worn: 0x0092_baa0, [Object(0), Word], floats: false,
        answers: [0x004b_f220, 0x004b_ddd0, 0x0048_0af0, 0x008b_70d0],
        data: [];
    middle_high_process_try_reserve_projectile_clones: 0x0092_bd00, [Object(0), Word], floats: false,
        answers: [0x0052_5a90, 0x004f_e080, 0x0063_3c90, 0x0044_72a0, 0x004b_0da0, 0x0092_c8b0, 0x0040_c110],
        data: [];
    middle_high_process_defer_hide_dismembered_limb: 0x0092_bff0, [Object(0), Word, Word, Word, Small], floats: true,
        answers: [0x0092_c0c0, 0x0066_b0d0, 0x005a_e3d0],
        data: [];
    middle_high_process_update_deferred_hide_dismembered_limbs: 0x0092_c120, [Object(0), Word, Float], floats: true,
        answers: [0x008b_6ff0, 0x008b_6290, 0x0091_4ab0, 0x0090_5330, 0x0063_f7b0],
        data: [];
    middle_high_process_has_movement_anim: 0x0092_c340, [Object(0), Word], floats: false,
        answers: [0x0049_4710],
        data: [];
    middle_high_process_clear_last_hit_data: 0x0092_c4a0, [Object(0)], floats: false,
        answers: [0x009b_4d90, 0x009b_4dc0],
        data: [];
    middle_high_process_clear_last_attack_hit_data: 0x0092_c5e0, [Object(0)], floats: false,
        answers: [0x009b_4d90, 0x009b_4dc0],
        data: [];
    middle_high_process_clear_furniture_marker: 0x0092_c680, [Object(0)], floats: true,
        answers: [0x0056_8150, 0x00c5_4550],
        data: [];
    middle_high_process_check_cached_value_flags: 0x0092_c720, [Object(0), Word], floats: true,
        answers: [],
        data: [];
    fn_00913a20: 0x0091_3a20, [Object(0), Word], floats: false,
        answers: [0x00c3_c590, 0x006f_74f0, 0x0044_4d40, 0x0049_4710, 0x0057_15d0, 0x0044_7330, 0x0044_6500, 0x0047_02f0],
        data: [];
    queued_item_load_game: 0x0091_3e80, [Object(0), Word], floats: false,
        answers: [0x0086_48a0, 0x0048_39c0, 0x00ec_43fb, 0x0086_4980, 0x0041_8520, 0x004d_4480],
        data: [];
    fn_00913fe0: 0x0091_3fe0, [Object(0)], floats: true,
        answers: [0x0092_c950, 0x0052_8cb0, 0x0063_3c90, 0x0086_7510, 0x008c_5ef0, 0x0040_3d30, 0x00c5_4550, 0x0066_b0d0, 0x006f_74f0, 0x0092_c8b0],
        data: [(0x0101_2054, 0xbf80_0000)];
    middle_high_process_destructor: 0x0091_4610, [Object(0)], floats: false,
        answers: [0x0040_1030, 0x0047_0470, 0x0047_02f0, 0x0044_59e0, 0x0066_b0d0, 0x0085_a2e0, 0x0091_ee70, 0x0091_fe80, 0x006f_74f0, 0x0092_c8b0, 0x0091_4b40, 0x0091_4ab0, 0x004d_5850, 0x0091_5ae0, 0x0045_cec0, 0x0046_ffb0, 0x0092_c890, 0x0044_cbf0, 0x008c_5e70, 0x0092_ca00],
        data: [];
    middle_high_process_middle_high_copy: 0x0091_4c60, [Object(0), Word], floats: true,
        answers: [0x0049_6080, 0x005a_e3d0, 0x0091_39b0, 0x0092_c820, 0x0040_1460, 0x0066_b0d0, 0x0047_0470, 0x006e_5cc0, 0x0092_c900],
        data: [(0x0101_2054, 0xbf80_0000)];
    middle_high_process_resolve_equipment_queue: 0x0091_54b0, [Object(0), Word], floats: false,
        answers: [0x008a_7570, 0x008a_1710, 0x0089_4cc0, 0x0088_c830, 0x0088_d7d0, 0x0049_4710, 0x0057_15d0, 0x0044_7330, 0x0049_0400, 0x0091_5790, 0x0063_f7b0, 0x0047_0470, 0x0047_02f0],
        data: [];
    middle_high_process_is_item_queued: 0x0091_57e0, [Object(0), Word, Word, Small], floats: false,
        answers: [],
        data: [];
    middle_high_process_remove_queued_item: 0x0091_5870, [Object(0), Word, Word], floats: false,
        answers: [0x0052_8870, 0x0091_5790, 0x0090_5330],
        data: [];
    middle_high_process_add_queued_item: 0x0091_5950, [Object(0), Word, Small, Word, Word, Word, Small, Small, Word, Small, Small, Small], floats: false,
        answers: [0x0091_39b0, 0x0091_3a20, 0x0090_5820],
        data: [];
    middle_high_process_remove_all_queued_items: 0x0091_5ae0, [Object(0)], floats: false,
        answers: [0x0052_8870, 0x0091_5790, 0x0063_f7b0, 0x0047_02f0],
        data: [];
    middle_high_process_process_remove_worn: 0x0091_5bc0, [Object(0), Word, Small, Small], floats: false,
        answers: [0x00ec_43fb, 0x0060_47c0, 0x005f_9e00],
        data: [];
    middle_high_process_process_activate: 0x0091_5f10, [Object(0), Word, Small], floats: true,
        answers: [0x0067_6140, 0x0056_8e50, 0x0056_8fa0, 0x0045_7990, 0x0056_7f80, 0x008b_3bb0, 0x0057_5d70, 0x0056_86b0, 0x0048_39c0, 0x0093_34b0, 0x0092_1350, 0x0057_3170, 0x0056_5870, 0x007b_3fa0],
        data: [(0x0101_2640, 0x0000_0000), (0x0101_2644, 0x40ac_2000), (0x0101_8f7c, 0x4140_0000), (0x0103_56d8, 0x0000_0000), (0x0103_56dc, 0x4038_0000)];
    middle_high_process_enter_combat: 0x0091_6880, [Object(0), Word, Word, Small, Small, Word, Small, Small, Small, Small, Small, Small, Small, Word], floats: true,
        answers: [0x0090_dc10, 0x008a_8230, 0x0093_a690, 0x0097_fa10, 0x0087_f3b0, 0x0087_f570, 0x0041_cb10, 0x0067_6280, 0x0057_2380],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_786c, 0x4416_0000)];
    middle_high_process_process_escort: 0x0091_6df0, [Object(0), Word], floats: true,
        answers: [0x008a_2d40, 0x0057_5450, 0x008b_3bb0, 0x00ec_43fb, 0x0041_c8d0, 0x0067_f390, 0x0055_d310, 0x0067_2930, 0x0089_2e90, 0x0044_59e0, 0x0045_7990, 0x0087_faa0, 0x0067_5de0, 0x0093_44a0, 0x0067_5a50, 0x0067_5c20, 0x0048_39c0],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2640, 0x0000_0000), (0x0101_2644, 0x40ac_2000), (0x0101_8f7c, 0x4140_0000), (0x0103_56d8, 0x0000_0000), (0x0103_56dc, 0x4038_0000)];
    middle_high_process_process_sleep: 0x0091_77d0, [Object(0), Word], floats: false,
        answers: [0x0092_2670, 0x005a_e380, 0x0044_b130, 0x0092_c680, 0x0056_7790, 0x0090_5330, 0x0048_7f50, 0x0082_f1f0, 0x0047_0470],
        data: [];
    middle_high_process_process_eat: 0x0091_7a70, [Object(0), Word, Word], floats: false,
        answers: [0x0089_1d30, 0x0092_2670, 0x005a_e380, 0x0044_b130, 0x0092_c680, 0x0056_7790, 0x0090_5330, 0x0048_7f50, 0x0082_f1f0, 0x008c_1de0, 0x0047_0470, 0x0088_46e0, 0x008b_3a80],
        data: [];
    middle_high_process_checkfor_new_package: 0x0091_7df0, [Object(0), Word, Small], floats: true,
        answers: [0x0093_36c0, 0x008a_61b0, 0x0088_1570, 0x0093_44a0, 0x0090_a1a0, 0x007b_3fa0, 0x0090_5330, 0x00ec_43fb, 0x0060_47c0, 0x005f_9e00],
        data: [(0x0101_8f7c, 0x4140_0000)];
    middle_high_process_process_pursue: 0x0091_8120, [Object(0), Word, Word, Word, Word], floats: true,
        answers: [0x00ec_43fb, 0x0057_23b0, 0x008b_3bb0, 0x008b_b520, 0x008c_0ec0, 0x008a_61b0, 0x0057_3170],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_79e0, 0x0000_0000), (0x0101_79e4, 0x4069_0000), (0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000)];
    middle_high_process_process_flee_non_combat: 0x0091_8600, [Object(0), Word], floats: true,
        answers: [0x0067_6280, 0x0057_23b0, 0x00ec_43fb, 0x009f_1310, 0x0067_5c20, 0x0067_5de0, 0x008b_3bb0, 0x0057_5d70],
        data: [(0x0101_2054, 0xbf80_0000)];
    middle_high_process_process_flee: 0x0091_8860, [Object(0), Word], floats: true,
        answers: [0x00ec_43fb, 0x0040_b470, 0x0081_5480, 0x0040_b800, 0x0040_b6b0, 0x0040_a420, 0x009f_1830, 0x009f_1210, 0x0057_23b0, 0x008b_3bb0, 0x009f_1140, 0x006e_5390, 0x006e_29f0, 0x0067_6280, 0x009f_1440, 0x006d_61e0, 0x006d_cd70, 0x006d_1bc0, 0x008b_b630, 0x006d_ad70, 0x0057_5d70, 0x0048_39c0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2640, 0x0000_0000), (0x0101_2644, 0x40ac_2000), (0x0101_3974, 0x447a_0000), (0x0101_8f7c, 0x4140_0000), (0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000), (0x0103_56d8, 0x0000_0000), (0x0103_56dc, 0x4038_0000)];
    middle_high_process_process_follow: 0x0091_8ee0, [Object(0), Word, Small, Word, Word], floats: true,
        answers: [0x0096_2720, 0x0096_2620, 0x0067_4f30, 0x0057_23b0, 0x0057_5d70, 0x0067_87e0, 0x008b_3bb0, 0x0045_7990, 0x008b_39f0, 0x0048_39c0, 0x0087_faa0],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2640, 0x0000_0000), (0x0101_2644, 0x40ac_2000), (0x0101_8f7c, 0x4140_0000), (0x0103_56d8, 0x0000_0000), (0x0103_56dc, 0x4038_0000)];
    middle_high_process_process_travel: 0x0091_9320, [Object(0), Word, Small, Small, Word, Word], floats: true,
        answers: [0x008b_3bb0, 0x008b_39f0, 0x0067_5a50, 0x0067_5c20, 0x0067_5de0, 0x0057_2380, 0x0067_8670, 0x0067_f390, 0x0092_c680, 0x0056_7f80, 0x0046_f280, 0x0088_c790, 0x00ec_43fb, 0x0050_9920, 0x004b_4500, 0x0056_8020, 0x0093_1d30, 0x008a_dcb0, 0x0092_1350, 0x0056_86b0, 0x0045_7990, 0x0057_5d70],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_7868, 0x41a0_0000), (0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000), (0x0103_0020, 0x459c_4000)];
    middle_high_process_update: 0x0091_9f60, [Object(0), Word], floats: true,
        answers: [0x0080_ced0, 0x008b_3bb0, 0x008a_8f60, 0x0093_44a0, 0x0057_23b0, 0x0096_2720, 0x0096_2620, 0x0067_4f30, 0x005a_c750, 0x0086_7d60, 0x007b_3fa0, 0x0090_5330, 0x0047_0470],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    middle_high_process_set_target_data: 0x0091_ae00, [Object(0), Word, Word, Word], floats: true,
        answers: [0x0067_f390, 0x0067_4e70, 0x0056_9b80, 0x00ec_43fb, 0x0091_0e20, 0x0067_2f20, 0x0067_58a0, 0x0067_57e0, 0x0067_5830, 0x0046_f280, 0x0067_28a0, 0x0067_2930, 0x0090_5330, 0x0056_7790, 0x0097_0a20, 0x0056_82c0],
        data: [(0x0101_6970, 0x7f7f_ffff)];
    fn_0091b580: 0x0091_b580, [Object(0)], floats: false,
        answers: [0x005a_e380],
        data: [];
    fn_0091b640: 0x0091_b640, [Object(0)], floats: false,
        answers: [0x005a_e380],
        data: [];
    middle_high_process_evaluate_order_acquire_list: 0x0091_b700, [Object(0), Word], floats: false,
        answers: [0x0056_7790, 0x0048_e8a0, 0x0089_1d70, 0x00ec_43fb, 0x0097_0a20, 0x0047_f600, 0x0057_23b0, 0x0089_1db0, 0x0056_9160, 0x0090_5820, 0x007b_3fa0, 0x0091_b580, 0x0091_b640, 0x0047_0470],
        data: [];
    middle_high_process_update_ov2: 0x0091_bc60, [Object(0), Word, Float], floats: true,
        answers: [0x00ec_43fb, 0x0056_53d0, 0x0067_f390, 0x0093_44a0, 0x0091_d810, 0x0067_6280, 0x0091_d790, 0x0091_d3c0, 0x0091_c810, 0x0086_7d60, 0x008b_3bb0, 0x007b_3fa0, 0x0090_5330, 0x0047_0470],
        data: [(0x0101_2054, 0xbf80_0000), (0x0108_4838, 0x4561_0000)];
    fn_0091c810: 0x0091_c810, [Object(0), Word], floats: true,
        answers: [0x008a_2d40, 0x0057_5450, 0x008b_3bb0, 0x0057_6260, 0x00ec_43fb, 0x0041_c8d0, 0x0067_f390, 0x0055_d310, 0x0067_2930, 0x0089_2e90, 0x0044_59e0, 0x0090_5330, 0x007b_3fa0, 0x0060_47c0, 0x005f_9e00, 0x0045_7990, 0x0087_faa0, 0x0067_87e0, 0x0057_23b0],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    middle_high_process_process_follow_one_hour: 0x0091_d3c0, [Object(0), Word, Word, Small], floats: true,
        answers: [0x0096_2720, 0x0096_2620, 0x0067_4f30, 0x0057_23b0, 0x0057_5d70, 0x0067_87e0, 0x008b_3bb0, 0x0045_7990, 0x0087_faa0],
        data: [(0x0101_2054, 0xbf80_0000)];
    middle_high_process_process_activate_one_hour: 0x0091_d810, [Object(0), Word], floats: true,
        answers: [0x0056_8e50, 0x0056_8fa0, 0x0045_7990, 0x0057_3170],
        data: [(0x0102_e430, 0x0000_0000), (0x0102_e434, 0x4060_0000)];
    middle_high_process_process_combat: 0x0091_db40, [Object(0), Word], floats: true,
        answers: [0x00ec_43fb, 0x0057_23b0],
        data: [(0x0107_7e08, 0x0000_0000), (0x0107_7e0c, 0x4072_c000)];
    middle_high_process_process_alarm: 0x0091_ded0, [Object(0), Word], floats: true,
        answers: [0x0088_4350, 0x00ec_43fb, 0x0046_f280, 0x008b_06d0],
        data: [];
    middle_high_process_set_current_weapon: 0x0091_e100, [Object(0), Word, Word, Small], floats: false,
        answers: [0x0095_0a60, 0x008d_6a80, 0x0044_59e0, 0x0091_e780, 0x004b_da70, 0x00ad_8100, 0x00c3_c590, 0x006f_74f0, 0x0052_5510, 0x0092_c8b0],
        data: [];
    middle_high_process_process_acquire: 0x0091_f130, [Object(0), Word], floats: true,
        answers: [0x0067_2930, 0x0090_5330, 0x00ec_43fb, 0x0060_47c0, 0x005f_9e00, 0x0093_34b0],
        data: [(0x0101_2054, 0xbf80_0000)];
    middle_high_process_process_buy_object: 0x0091_f6c0, [Object(0), Word], floats: true,
        answers: [0x0056_8e50, 0x0056_8fa0, 0x0045_7990, 0x008b_3bb0, 0x0057_5d70, 0x0048_39c0, 0x0056_7790, 0x00ec_43fb, 0x0097_0a20, 0x0057_3170, 0x0048_e8a0, 0x0089_24e0, 0x005a_c750, 0x007b_3fa0],
        data: [(0x0101_2640, 0x0000_0000), (0x0101_2644, 0x40ac_2000), (0x0101_8f7c, 0x4140_0000), (0x0102_e430, 0x0000_0000), (0x0102_e434, 0x4060_0000), (0x0103_56d8, 0x0000_0000), (0x0103_56dc, 0x4038_0000)];
    middle_high_process_knock_explosion: 0x0091_fee0, [Object(0), Word, Word, Word, Word, Float], floats: true,
        answers: [0x008c_7aa0, 0x0087_b090, 0x0088_45a0, 0x0093_06d0, 0x0081_2b00, 0x004a_0c10, 0x00c6_d4d0, 0x0088_d640, 0x00c7_ba10, 0x00c7_c150, 0x0093_1ed0, 0x00ca_2ad0, 0x008a_5eb0, 0x00c6_a350, 0x00a5_9c60, 0x004a_3e00, 0x0062_b660, 0x00ec_408c],
        data: [];
    middle_high_process_update_knock_state: 0x0092_0150, [Object(0), Word], floats: true,
        answers: [0x0095_0a60, 0x0088_45a0, 0x0089_3500, 0x0088_d640, 0x0081_5b00, 0x00c7_ba10, 0x00c7_d810, 0x00c7_c150, 0x00c6_a350, 0x00c8_f210, 0x0049_6080, 0x0049_6280, 0x008d_5cb0, 0x0049_4390, 0x008a_5eb0, 0x00c9_b670, 0x00c8_2580, 0x0093_4250, 0x008b_bc10, 0x008b_b650, 0x008a_dcb0, 0x0060_0950, 0x0049_7ca0, 0x0055_d520, 0x008a_8300, 0x0049_8910, 0x0049_8230, 0x0057_1530, 0x004a_de00, 0x00c6_b7b0, 0x004b_13c0, 0x00c9_bdf0, 0x0041_d490, 0x00c7_a8d0],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_8f7c, 0x4140_0000), (0x0101_e2c0, 0x0000_0000), (0x0101_e2c4, 0x4049_0000), (0x0101_e57c, 0x4180_0000), (0x0103_5838, 0x0000_0000), (0x0103_583c, 0x4037_0000), (0x0108_9908, 0xc000_0000), (0x0108_990c, 0x3f58_9374), (0x0108_9910, 0x4000_0000), (0x0108_9914, 0x3f45_a07b)];
    middle_high_process_set_sit_sleep_state: 0x0092_0d00, [Object(0), Word, Word, Word, Small], floats: true,
        answers: [0x008c_7aa0, 0x0087_b300, 0x00c6_9fc0, 0x0056_8020, 0x0093_1d90, 0x0093_06d0, 0x0093_1fb0],
        data: [(0x0101_e2bc, 0x3dcc_cccd)];
    middle_high_process_sit_or_sleep: 0x0092_13e0, [Object(0), Word], floats: true,
        answers: [0x008a_6840, 0x008a_7570, 0x00ec_43fb, 0x008b_a4a0, 0x0049_8f80, 0x0049_8910, 0x0077_1700, 0x0049_97b0, 0x008b_3a80, 0x0056_7f80, 0x0060_0950, 0x0049_7ca0, 0x0056_8020, 0x008b_3ab0, 0x0049_8230, 0x0089_5110, 0x0093_1fb0, 0x008a_73e0, 0x0056_8150, 0x00c5_4550, 0x0093_1d30, 0x0049_94f0, 0x008a_dcb0, 0x0088_d640],
        data: [(0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000)];
    middle_high_process_process_get_up: 0x0092_1e80, [Object(0), Word], floats: true,
        answers: [0x0096_7ae0, 0x0056_8020, 0x0077_1700, 0x0049_8f80, 0x008a_dcb0, 0x0060_0950, 0x0049_6080, 0x0093_1d30, 0x0093_1fb0, 0x00ec_43fb, 0x0060_47c0, 0x005f_9e00, 0x0089_3500, 0x0049_7ca0, 0x0049_8230, 0x0089_5110, 0x0056_20e0],
        data: [(0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000), (0x0101_ff40, 0x6000_0000), (0x0101_ff44, 0x4009_21fb), (0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000)];
    middle_high_process_find_bed_chairs: 0x0092_2670, [Object(0), Word, Small, Word], floats: true,
        answers: [0x0067_6280, 0x0067_28a0, 0x0046_f280, 0x0067_5de0, 0x0047_0470, 0x005a_e3d0, 0x005a_e380, 0x0056_7790],
        data: [(0x0101_6970, 0x7f7f_ffff)];
    middle_high_process_force_weapon_drawn_sheathed: 0x0092_31d0, [Object(0), Small, Word, Word, Word], floats: false,
        answers: [0x0092_3960, 0x004a_ae30, 0x0088_c790, 0x0089_7910, 0x0049_4740, 0x0095_0a60, 0x0049_94f0, 0x008a_5eb0, 0x0041_89c0, 0x00ad_8ce0, 0x00ad_7480, 0x00ad_8f20, 0x0068_a7d0, 0x00ad_8930, 0x00ad_8830, 0x00ad_88f0, 0x0041_a3e0],
        data: [];
    middle_high_process_reparent_weapon: 0x0092_3960, [Object(0), Small, Word, Word, Word], floats: true,
        answers: [0x0089_7910, 0x0049_4740, 0x0057_22c0, 0x0049_1180, 0x0049_3900, 0x004a_ae30, 0x008a_5eb0, 0x0041_3f40, 0x004b_e2d0],
        data: [];
    middle_high_process_clear_current_data_for_process: 0x0092_3c60, [Object(0), Word], floats: false,
        answers: [0x0091_4b40, 0x007b_3fa0, 0x0047_0470],
        data: [];
    middle_high_process_get_location_for_package: 0x0092_3e40, [Object(0), Word, Word, Small], floats: true,
        answers: [0x0067_2dd0, 0x0067_f390, 0x0056_9b80, 0x0067_28a0, 0x0046_f280, 0x005a_e3d0, 0x0063_f7b0, 0x0047_0470],
        data: [];
    middle_high_process_get_save_size: 0x0092_4220, [Object(0), Word, Word], floats: false,
        answers: [0x00ec_43fb, 0x0092_e420, 0x008c_61a0, 0x0049_aa20, 0x0080_5a00, 0x005a_e380, 0x0048_39c0],
        data: [];
    middle_high_process_save_game: 0x0092_4560, [Object(0), Word, Word], floats: true,
        answers: [0x00ec_43fb, 0x0092_e560, 0x0085_79b0, 0x008c_6250, 0x0085_7a10, 0x0049_aa80, 0x0040_a1e0, 0x0082_54c0, 0x0080_5b40, 0x0048_39c0],
        data: [(0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000)];
    mobile_object_init_havok: 0x0093_0c70, [Object(0)], floats: true,
        answers: [0x0057_b520, 0x0045_43c0, 0x008a_ad40, 0x00c6_c210, 0x0042_e8c0, 0x0043_8170, 0x0041_3f40, 0x0043_81b0, 0x00c6_a200, 0x0093_06d0, 0x00c6_da50, 0x0081_0510, 0x0055_3300, 0x00c7_41e0, 0x0063_3c90, 0x0081_0640, 0x0043_b4f0, 0x0070_c440, 0x0062_6cb0, 0x00c6_de10, 0x0093_1ed0, 0x00ca_2ad0, 0x0081_0660, 0x00c6_d7a0, 0x00b6_b910, 0x00c6_a350, 0x0087_e130, 0x008e_4e50, 0x0042_2b90, 0x0041_d6d0, 0x0062_b8d0, 0x00ec_408c],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_622c, 0x3e80_0000)];
    fn_009344d0: 0x0093_44d0, [Object(0), Object(1), Object(2), Word, Word, Word, Object(3), Object(4), Object(5), Small, Small, Small, Small, Small], floats: true,
        answers: [0x0040_c0e0, 0x0040_37d0, 0x0040_6d30, 0x0093_4250, 0x0057_23b0, 0x004d_5ad0, 0x0090_5f30, 0x004d_52d0, 0x0093_5f00, 0x004d_5930, 0x00ad_7480, 0x00ad_9060, 0x00ad_c050, 0x00ad_8be0, 0x00ad_8b60, 0x00ad_8f20, 0x00ad_89b0, 0x00ad_8870, 0x00ad_8b30, 0x004d_5850, 0x00ec_408c],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000), (0x0101_db88, 0x0000_0000), (0x0101_db8c, 0x403e_0000), (0x0101_df44, 0x3e4c_cccd), (0x0102_09a8, 0x2000_0000), (0x0102_09ac, 0x3fa1_1111)];
    player_character_spell_learned: 0x0094_c6c0, [Object(0), Object(1)], floats: false,
        answers: [],
        data: [];
    fn_0094c800: 0x0094_c800, [Object(0), Word, Word, Object(1), Small], floats: false,
        answers: [],
        data: [];
    fn_0094c950: 0x0094_c950, [Object(0), Object(1)], floats: false,
        answers: [0x0094_c8e0],
        data: [];
    fn_0094cae0: 0x0094_cae0, [Object(0), Object(1)], floats: true,
        answers: [0x0042_1e40, 0x0093_0700, 0x0054_74b0, 0x0045_43c0, 0x0062_2a70, 0x0062_31a0, 0x00aa_13e0, 0x0094_dbb0, 0x0056_ea00, 0x00c8_f510, 0x0056_f110, 0x0056_d380, 0x0066_b0d0, 0x0056_1580, 0x004a_e700, 0x004a_3e00, 0x0056_10f0, 0x0056_d730, 0x0044_6b50, 0x0054_75b0, 0x0046_dd00, 0x0063_c8f0, 0x0054_7680, 0x005e_03d0, 0x004f_7070, 0x0047_0470, 0x005a_e3d0, 0x0054_7110, 0x004f_7030, 0x0057_5d70, 0x004f_8360, 0x004f_6600, 0x005f_65d0, 0x0090_5330, 0x004f_35b0, 0x0096_a640, 0x0096_a610, 0x0045_7990, 0x0040_c0e0, 0x0070_5420, 0x0094_7d80, 0x0094_80c0, 0x004f_2480, 0x0041_3f40, 0x0054_8230, 0x004f_24e0, 0x0046_ffb0, 0x0082_d7c0, 0x00ec_408c],
        data: [(0x0101_5f5c, 0xff7f_ffff), (0x0101_6968, 0x0000_0000), (0x0101_696c, 0x40a0_0000), (0x0101_7a10, 0x0000_0000), (0x0101_7a14, 0x40b0_0000), (0x0101_7d00, 0x3a83_126f), (0x0101_e340, 0x4200_0000), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff), (0x0103_2adc, 0x4380_0000)];
    player_character_return_to_last_known_good_position: 0x0094_dbe0, [Object(0), Of(&[0, 1, 0x6b00, 0x100])], floats: true,
        answers: [0x0070_52f0, 0x0093_cce0, 0x0093_c200, 0x0093_06d0, 0x0057_5830, 0x0056_20e0, 0x0046_1c20, 0x00c6_bd00, 0x00a5_9c60],
        data: [(0x0101_62c0, 0x4000_0000)];
    player_character_load_3d: 0x0094_e1d0, [Object(0), Small], floats: true,
        answers: [0x004b_f220, 0x004c_8c10, 0x0044_59e0, 0x0060_47c0, 0x004c_8220, 0x0044_7080, 0x0066_b0d0, 0x00a5_9c60, 0x004a_aca0, 0x0048_f810, 0x0087_e060, 0x0095_0a60, 0x0049_6080, 0x0044_7330, 0x0040_6d30, 0x0060_0700, 0x0044_7850, 0x0048_ffd0, 0x0094_eaf0, 0x0057_15d0, 0x008c_2e50, 0x008b_0bd0, 0x0093_06d0, 0x0062_1ad0, 0x0070_c440, 0x0070_59d0, 0x0096_97c0, 0x0093_80e0, 0x00ec_408c],
        data: [];
    player_character_export_progress_data: 0x0094_ed40, [Object(0), Word], floats: true,
        answers: [0x0040_6d00, 0x00b0_0260, 0x0040_6f60, 0x0086_7e30, 0x0055_d520, 0x0087_f9f0, 0x0040_37f0, 0x0040_4820, 0x004b_f220, 0x004d_4530, 0x0093_abe0, 0x004d_0f40, 0x0057_7d50, 0x0041_0220, 0x0056_af40, 0x0042_16f0, 0x0042_1720, 0x0056_8ad0, 0x008a_1710, 0x00af_fd10, 0x0040_37d0, 0x00ec_408c],
        data: [(0x010a_2488, 0x0000_0002)];
    player_character_reward_karma: 0x0094_fd30, [Object(0), Word], floats: true,
        answers: [0x0047_e040, 0x0070_52f0, 0x00ad_7550, 0x00ad_8830],
        data: [(0x0101_62c0, 0x4000_0000)];
    player_character_resurrect: 0x0095_0660, [Object(0), Word, Word, Word], floats: true,
        answers: [0x0070_4e10, 0x0040_fbf0, 0x0090_6dc0, 0x008d_7510, 0x0096_d470, 0x0093_06d0, 0x0070_c440, 0x0062_0850, 0x0089_f780, 0x0056_59f0],
        data: [];
    player_character_clone_inventory_3d: 0x0095_0c20, [Object(0), Small], floats: true,
        answers: [0x0097_4c30, 0x0097_4420, 0x00cb_9650, 0x0063_3c90, 0x00a5_c050, 0x004a_d050, 0x00a5_d2c0, 0x00b5_f150, 0x00a5_c000, 0x0066_b0d0, 0x0049_9160, 0x00a5_b230, 0x00a5_a040, 0x00b6_bb30, 0x0095_1940, 0x0060_62e0, 0x00aa_13e0, 0x0064_9680, 0x0065_3270, 0x0066_3050, 0x00b6_8770, 0x0048_f810, 0x0057_15d0, 0x0040_6d00, 0x0045_cec0, 0x004a_d270, 0x0040_6d30, 0x0044_7300, 0x00af_e0d0, 0x0090_5820, 0x0048_ffd0, 0x0041_8250, 0x0041_8d20, 0x00ec_408c],
        data: [];
    fn_00951940: 0x0095_1940, [Object(0), Word], floats: false,
        answers: [0x0043_b300, 0x00a5_c480, 0x0062_bc90],
        data: [];
    fn_00951a10: 0x0095_1a10, [Object(0), Small], floats: true,
        answers: [0x008b_bc10, 0x0048_cee0, 0x004b_d8d0, 0x0070_9c40, 0x008c_4640, 0x0095_0a60, 0x0049_3900, 0x00a5_9c60, 0x0041_89c0, 0x00ad_8ce0, 0x00ad_8fa0, 0x0041_8a00, 0x008c_4560, 0x0063_3c90, 0x0045_cec0, 0x008b_0bd0],
        data: [];
    fn_00952290: 0x0095_2290, [Object(0)], floats: true,
        answers: [0x0095_0a60, 0x008a_7570, 0x0096_7ae0, 0x008b_bc10, 0x0043_f8d0, 0x004b_4500],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000)];
    fn_009527b0: 0x0095_27b0, [Object(0), Word], floats: false,
        answers: [0x0095_2830, 0x0061_a5a0],
        data: [];
    fn_00952b30: 0x0095_2b30, [Object(0)], floats: false,
        answers: [],
        data: [];
    player_character_check_for_quest_target_update: 0x0095_2c30, [Object(0), Word], floats: false,
        answers: [0x0095_2d60, 0x0095_2ba0, 0x0061_01b0, 0x0055_d310, 0x004b_f220, 0x004c_fe20],
        data: [];
    player_character_set_player_map_marker: 0x0095_2e60, [Object(0), Float, Float, Float, Word], floats: false,
        answers: [0x0055_a2f0, 0x0057_5690, 0x0095_2d60],
        data: [];
    player_character_focus_on_actor: 0x0095_3060, [Object(0), Word, Float, Small], floats: true,
        answers: [0x0095_00a0, 0x0095_1a10, 0x0057_5d70, 0x004a_de00, 0x0065_3270, 0x0043_8170, 0x00a5_9c60, 0x0045_7990, 0x005d_c330, 0x0057_15d0, 0x004b_5510, 0x0040_8840, 0x0093_1e50, 0x004b_13c0, 0x0093_1d30, 0x008b_d7b0, 0x0095_0110, 0x0095_0290, 0x0095_03d0, 0x0089_5110, 0x0095_0a60, 0x0088_85e0, 0x008d_3550, 0x0095_0610],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0101_e340, 0x4200_0000), (0x0101_ff40, 0x6000_0000), (0x0101_ff44, 0x4009_21fb), (0x0101_ff48, 0x6000_0000), (0x0101_ff4c, 0x4019_21fb), (0x0101_ff58, 0x6000_0000), (0x0101_ff5c, 0xc009_21fb), (0x0102_3128, 0xa000_0000), (0x0102_312c, 0x3f91_df46), (0x0103_57e8, 0x0000_0000), (0x0103_57ec, 0x4046_8000), (0x0104_f2f0, 0x0000_0000), (0x0104_f2f4, 0x4039_0000)];
    fn_00953ff0: 0x0095_3ff0, [Object(0), Word, Word, Small], floats: true,
        answers: [0x008a_ded0, 0x00c6_a270, 0x0096_f450, 0x0088_1620, 0x0047_0470, 0x0047_02f0, 0x0048_4e60, 0x0070_2680, 0x0056_7790, 0x0057_85e0, 0x0097_3ab0, 0x0057_2d30, 0x008b_fa40, 0x0057_8790, 0x0041_9700, 0x0041_aed0, 0x0057_2230, 0x0057_4b30, 0x0052_5980, 0x004b_da70, 0x0070_9430, 0x008a_16d0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_00954610: 0x0095_4610, [Object(0), Word, Word, Word, Word, Word], floats: true,
        answers: [0x009c_8950, 0x0055_1110, 0x0055_1180, 0x008a_1710, 0x0052_5980, 0x004a_ae30, 0x00c6_a040, 0x00a5_9c60, 0x0057_5830, 0x00c6_bd00, 0x00c6_a270, 0x005a_e3d0, 0x0056_4d20, 0x008a_ded0],
        data: [];
    fn_00954a70: 0x0095_4a70, [Object(0), Word, Small], floats: false,
        answers: [0x0088_1510, 0x0067_6140, 0x008a_6210],
        data: [];
    fn_00954d40: 0x0095_4d40, [Object(0), Word], floats: false,
        answers: [0x0048_39c0, 0x008d_32b0, 0x0049_aa20, 0x005a_e380, 0x0080_5a00, 0x0040_8c30, 0x0060_9c70, 0x0055_d520, 0x00ec_6130, 0x0046_15a0, 0x005f_6ed0],
        data: [];
    fn_00955620: 0x0095_5620, [Object(0), Word], floats: false,
        answers: [0x0085_79b0, 0x0048_4ce0, 0x0048_39c0, 0x008d_32f0, 0x0049_aa80, 0x004d_5f60, 0x0048_4d20, 0x008b_bc10, 0x005a_e380, 0x00ec_43fb, 0x0040_a1e0, 0x0082_54c0, 0x0057_5d70, 0x004b_9ba0, 0x0096_a400, 0x0080_5b40, 0x008d_5510, 0x0060_f2c0, 0x0060_9d60, 0x0055_d520, 0x00ec_6130, 0x0046_15a0, 0x005f_6f70],
        data: [];
    fn_00956f70: 0x0095_6f70, [Object(0), Word, Word], floats: false,
        answers: [0x0085_79e0, 0x0048_39c0, 0x0048_4d00, 0x008d_3310, 0x0049_ab00, 0x004d_5f20, 0x0048_4d40, 0x008b_b650, 0x0090_5820, 0x0047_0470, 0x0094_c8e0, 0x00ec_43fb, 0x0095_2e60, 0x0043_8af0, 0x0084_d310, 0x005a_e3d0, 0x0080_5d40, 0x008d_5550, 0x0060_f110, 0x0061_a5a0, 0x0060_db40, 0x0060_f2c0, 0x0060_c8e0, 0x0060_9f60, 0x0048_9100, 0x0046_15a0, 0x0060_1c70, 0x005f_7050, 0x00ec_408c],
        data: [];
    fn_00958990: 0x0095_8990, [Object(0), Word, Word], floats: false,
        answers: [0x008d_3380, 0x0048_39c0, 0x00ec_43fb, 0x0094_c8e0, 0x0040_a250, 0x0082_5550, 0x0094_c950, 0x0063_f7b0, 0x0090_5330, 0x0080_60e0, 0x0060_a890, 0x0093_a5f0, 0x0093_a6f0, 0x0095_f590],
        data: [];
    fn_009590f0: 0x0095_90f0, [Object(0), Word], floats: true,
        answers: [0x0086_5e50, 0x008d_33a0, 0x0086_5f20, 0x0049_ab40, 0x0086_5ff0, 0x008d_5660, 0x0057_5d70, 0x0086_5df0, 0x0086_5f60, 0x004b_ed60, 0x0060_f1a0, 0x0080_6a10, 0x005a_a930],
        data: [];
    fn_0095a3b0: 0x0095_a3b0, [Object(0), Word], floats: true,
        answers: [0x00ad_88f0, 0x00ad_8d10, 0x0086_4980, 0x008d_33f0, 0x0084_a810, 0x005d_d560, 0x008d_5680, 0x0086_48a0, 0x0048_39c0, 0x00ec_43fb, 0x0095_2e60, 0x0086_48e0, 0x0086_4a60, 0x005a_e3d0, 0x0061_a5a0, 0x0090_5820, 0x006f_2290, 0x004b_ee00, 0x0096_9110, 0x0096_7290, 0x0040_1030, 0x0090_5330, 0x0063_f7b0, 0x0047_0470, 0x0059_a370, 0x0060_db40, 0x0060_f2c0, 0x0060_c8e0, 0x0080_6a90, 0x0099_1d60, 0x0096_9e90, 0x004b_da70, 0x0094_62c0, 0x005a_aaf0],
        data: [];
    fn_0095c0a0: 0x0095_c0a0, [Object(0), Word], floats: true,
        answers: [0x008d_34b0, 0x0084_aa90, 0x0048_39c0, 0x00ec_43fb, 0x0040_1030, 0x0090_5330, 0x0063_f7b0, 0x0095_f590, 0x0080_6b00, 0x005e_b980, 0x00ad_7550, 0x00ad_8830, 0x0060_47c0],
        data: [];
    fn_0095c9c0: 0x0095_c9c0, [Object(0), Word], floats: true,
        answers: [0x008d_34f0, 0x0049_bb70, 0x00c8_1db0, 0x0056_7490, 0x0095_00a0, 0x0047_0470, 0x0085_1d10, 0x0096_1280, 0x0096_90a0, 0x0096_7290, 0x008d_56a0, 0x0095_2f90, 0x0040_1030, 0x0063_f7b0, 0x0047_02f0, 0x0080_6ba0, 0x005a_e3d0, 0x0061_a5a0, 0x0094_7d10, 0x0094_8050, 0x005a_ae20],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_712c, 0x40a0_0000)];
    player_character_add_eat_drink_item: 0x0095_d0b0, [Object(0), Object(1)], floats: true,
        answers: [0x0095_d160, 0x005a_e3d0, 0x008c_2090, 0x0082_4110, 0x0082_55a0, 0x0082_3c40],
        data: [(0x0101_3ea4, 0x3c23_d70a)];
    fn_0095d160: 0x0095_d160, [Object(0)], floats: false,
        answers: [0x00ec_5ec0, 0x005f_65d0, 0x005a_e380, 0x00ec_408c],
        data: [];
    fn_0095d450: 0x0095_d450, [Object(0), Object(1), Word, Small, Small], floats: false,
        answers: [0x0052_5980, 0x004b_f220, 0x004c_8f30, 0x0095_0a60, 0x004d_0650, 0x004b_d7a0, 0x0044_59e0, 0x004b_da70, 0x004f_e160, 0x0088_c650, 0x0089_7910, 0x0049_4740, 0x008a_73e0],
        data: [];
    fn_0095d850: 0x0095_d850, [Object(0), Object(1), Word, Small], floats: false,
        answers: [0x0052_5980, 0x004b_f220, 0x004d_0650, 0x004b_d7a0, 0x0044_59e0, 0x004c_8f30, 0x004f_e160, 0x004b_da70, 0x0089_7910, 0x0095_0a60, 0x0049_4740, 0x008a_73e0, 0x0088_c650, 0x0049_94f0],
        data: [];
    fn_0095ddc0: 0x0095_ddc0, [Object(0), Word], floats: false,
        answers: [0x008a_89a0],
        data: [];
    fn_0095de30: 0x0095_de30, [Object(0), Float], floats: true,
        answers: [0x0040_8840, 0x004b_d8d0, 0x0096_7ae0, 0x008b_bc10, 0x008b_b650, 0x0095_0610, 0x008a_7570, 0x0045_7990, 0x005d_c330, 0x0094_6020, 0x0094_6190],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6264, 0x3f40_0000), (0x0101_db88, 0x0000_0000), (0x0101_db8c, 0x403e_0000), (0x0102_0998, 0x0000_0000), (0x0102_099c, 0x4014_0000)];
    fn_0095e6f0: 0x0095_e6f0, [Object(0), Word], floats: true,
        answers: [0x00ec_43fb, 0x0070_3e80, 0x004b_dcc0, 0x00ec_623a, 0x00ec_408c],
        data: [];
    player_character_remove_queued_enchantment: 0x0095_eb10, [Object(0), Object(1)], floats: false,
        answers: [0x00ec_43fb, 0x0082_2b90, 0x0082_48e0, 0x0090_5330, 0x0047_02f0],
        data: [];
    player_character_cast_queued_enchantments: 0x0095_ec40, [Object(0)], floats: false,
        answers: [0x00ec_43fb, 0x0047_0470, 0x0047_02f0],
        data: [];
    fn_0095ed80: 0x0095_ed80, [Object(0)], floats: true,
        answers: [0x0082_2f70],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    player_character_create_mouse_spring: 0x0095_f930, [Object(0), Object(1), Word, Float], floats: true,
        answers: [0x004b_52f0, 0x0062_4b70, 0x005a_c750, 0x004b_4f40, 0x00c8_e940, 0x008a_ff80, 0x0045_43c0, 0x004a_3c20, 0x0093_1ed0, 0x004a_3da0, 0x007f_68a0, 0x004b_5a20, 0x0056_f930, 0x0045_7990, 0x004b_4db0, 0x004b_4500, 0x004b_4d10, 0x0055_3f70, 0x0045_8620, 0x0096_3eb0, 0x0096_1280, 0x0093_06d0, 0x00c6_e280, 0x0062_c300, 0x0043_b4f0, 0x0096_1190, 0x004b_4ab0, 0x0055_33c0, 0x00aa_13e0, 0x004b_5040, 0x0066_b0d0, 0x00ec_408c],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_7868, 0x41a0_0000), (0x0101_8a90, 0xa000_0000), (0x0101_8a94, 0x3fc9_9999), (0x0101_ffa0, 0xa000_0000), (0x0101_ffa4, 0x3fb9_9999), (0x0102_0998, 0x0000_0000), (0x0102_099c, 0x4014_0000)];
    fn_009614b0: 0x0096_14b0, [Object(0), Object(1), Object(2), Small, Small], floats: true,
        answers: [0x0050_ebf0, 0x0093_06d0, 0x00c6_e280, 0x008a_ff80, 0x004b_5510, 0x004b_4500, 0x004a_0c10, 0x004a_3c20, 0x0093_1ed0, 0x004a_3da0, 0x007f_68a0, 0x004a_3a70, 0x0045_43c0, 0x0045_7990, 0x00aa_13e0, 0x0056_e950, 0x0063_3c90, 0x0056_e090, 0x0056_e120, 0x004a_3e00, 0x004b_4db0, 0x0056_e2d0, 0x00c8_5810, 0x0062_d350, 0x0062_d310, 0x0062_3150, 0x00c9_f420, 0x0066_b0d0, 0x0041_3f40, 0x0062_d4b0, 0x00c9_eec0, 0x0056_ea90, 0x0045_cec0, 0x004a_3bc0, 0x00ec_408c],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_e6ec, 0x4280_0000), (0x0101_ff48, 0x6000_0000), (0x0101_ff4c, 0x4019_21fb)];
    player_character_play_impact_based_hit_shader: 0x0096_2290, [Object(0), Object(1)], floats: true,
        answers: [0x0045_7990, 0x005d_2860, 0x0052_99a0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_00962620: 0x0096_2620, [Object(0)], floats: false,
        answers: [0x0042_2700, 0x0093_44a0, 0x0090_5330],
        data: [];
    fn_00962720: 0x0096_2720, [Object(0), Word], floats: false,
        answers: [0x0042_2700],
        data: [];
    player_character_construct: 0x0093_8180, [Object(0)], floats: true,
        answers: [0x008d_1d30, 0x0063_3c90, 0x006f_48b0, 0x004f_6320, 0x00ec_782f, 0x0096_a280, 0x008d_4360, 0x0096_a570, 0x0096_a5c0, 0x008d_66b0, 0x008d_1820, 0x0066_b0d0, 0x008d_7510, 0x0096_d470, 0x0093_0c70, 0x0093_06d0, 0x00c6_d770, 0x0070_c440, 0x0062_0850, 0x0095_0610, 0x0085_1d10, 0x0061_b9d0, 0x0093_a5f0, 0x0093_a6f0, 0x0096_9e90, 0x0047_0470, 0x0096_4190, 0x0056_7dd0, 0x0040_3d30, 0x0096_9110, 0x007c_b2e0],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_712c, 0x40a0_0000), (0x0108_a8dc, 0x42ec_0000)];
    fn_009397b0: 0x0093_97b0, [Object(0), Small], floats: false,
        answers: [],
        data: [];
    fn_009398d0: 0x0093_98d0, [Object(0)], floats: false,
        answers: [0x0094_7d10, 0x0094_8050, 0x008d_68d0, 0x008d_1920, 0x0095_0c20, 0x0047_02f0, 0x0093_a5a0, 0x0066_b0d0, 0x0040_b800, 0x0040_1030, 0x008b_3180, 0x0096_7290, 0x0096_90a0, 0x0094_eb40, 0x0085_8700, 0x005e_03d0, 0x0096_1f90, 0x00ad_8ce0, 0x00ad_88f0, 0x0096_2490, 0x0070_5fc0, 0x00e9_8e20, 0x0096_55a0, 0x0096_55e0, 0x0095_2f90, 0x0096_a5f0, 0x0096_a5a0, 0x0045_cec0, 0x00ec_5fce, 0x0046_ffb0, 0x008d_4380, 0x0096_a4b0, 0x004f_64b0, 0x006f_4930, 0x008d_2060],
        data: [];
    player_character_set_actor_base_value: 0x0093_a7c0, [Object(0), Word, Word], floats: true,
        answers: [0x0070_4e10],
        data: [];
    fn_0093a850: 0x0093_a850, [Object(0), Word, Float], floats: true,
        answers: [0x0070_4e10],
        data: [];
    fn_0093a8f0: 0x0093_a8f0, [Object(0), Word, Word], floats: true,
        answers: [0x0070_4e10, 0x0066_ee50],
        data: [];
    fn_0093aa10: 0x0093_aa10, [Object(0), Word, Float], floats: true,
        answers: [0x0070_4e10, 0x0066_ee50],
        data: [];
    fn_0093b3a0: 0x0093_b3a0, [Object(0), Word, Word, Object(1)], floats: true,
        answers: [0x0095_2730, 0x0088_0850, 0x0094_c4f0, 0x0070_4e10, 0x00ad_8da0, 0x00ad_88f0, 0x00ad_8d10, 0x00ad_7550, 0x00ad_8830, 0x0066_ee50],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_0093b7a0: 0x0093_b7a0, [Object(0), Word, Float, Object(1)], floats: true,
        answers: [0x0095_2730, 0x0094_c4f0, 0x0070_4e10, 0x00ad_8da0, 0x00ad_88f0, 0x00ad_8d10, 0x00ad_7550, 0x00ad_8830, 0x0066_ee50],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    player_character_get_water_cell: 0x0093_bba0, [Object(0), Float], floats: true,
        answers: [0x0045_1900, 0x0045_16d0],
        data: [(0x0101_6968, 0x0000_0000), (0x0101_696c, 0x40a0_0000), (0x0101_7a10, 0x0000_0000), (0x0101_7a14, 0x40b0_0000), (0x0101_8bfc, 0x4500_0000)];
    player_character_handle_position_player_request: 0x0093_bea0, [Object(0)], floats: true,
        answers: [0x0045_2eb0, 0x0066_b0d0, 0x0056_9b80, 0x0093_cdf0, 0x0093_cce0, 0x0093_c200, 0x0093_06d0, 0x0056_82c0, 0x0056_8500, 0x0088_d2f0, 0x0086_8d70, 0x0040_1030],
        data: [];
    player_character_position_player: 0x0093_c200, [Object(0), Float, Float, Float, Float, Float, Float, Object(1), Of(&[0, 1, 0x6b00, 0x100])], floats: true,
        answers: [0x0087_1dc0, 0x0097_85d0, 0x0070_5e30, 0x00a0_3c90, 0x0054_6c20, 0x0086_7e30, 0x0052_6070, 0x0052_60a0, 0x00ec_17c0, 0x0054_ca90, 0x0086_d490, 0x0057_5bb0, 0x0054_74b0, 0x0045_3dc0, 0x0066_5860, 0x0066_5610, 0x004b_aec0, 0x0045_8200, 0x0082_2b90, 0x007f_a310, 0x0082_4400, 0x0045_4450, 0x0046_dd00, 0x0063_d060, 0x0054_8230, 0x0045_6520, 0x0070_0960, 0x0043_f8d0, 0x00a5_9c60, 0x00a5_a040, 0x00ad_78b0, 0x005b_9e80, 0x005c_53d0, 0x00ad_7940, 0x0095_2c30, 0x00b6_55b0, 0x007f_a200, 0x00b5_fd60, 0x0055_47c0, 0x0092_f260, 0x0040_8840, 0x008d_3550, 0x0095_0a60, 0x0088_85e0, 0x0094_ae40, 0x004a_3e00, 0x0056_10f0, 0x0066_52e0, 0x0045_3550, 0x0078_cfc0, 0x00ec_1800, 0x0096_1f90, 0x0045_a750, 0x0057_5d70, 0x0058_6170, 0x006f_ca90, 0x006f_cdb0, 0x0045_7d70, 0x0077_1700, 0x0083_04a0, 0x00ec_2320, 0x0077_2c30, 0x0097_3de0, 0x00ec_408c],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_ff40, 0x6000_0000), (0x0101_ff44, 0x4009_21fb), (0x0101_ff48, 0x6000_0000), (0x0101_ff4c, 0x4019_21fb), (0x0101_ff58, 0x6000_0000), (0x0101_ff5c, 0xc009_21fb), (0x0101_ffa0, 0xa000_0000), (0x0101_ffa4, 0x3fb9_9999), (0x0102_f070, 0x0000_0000), (0x0102_f074, 0x4040_0000), (0x0108_aff0, 0x3e23_d70a)];
    player_character_fast_travel: 0x0093_cdf0, [Object(0), Object(1)], floats: true,
        answers: [0x005e_58f0, 0x0085_0a40, 0x0087_8160, 0x0045_39a0, 0x0087_8250, 0x0093_06d0, 0x0088_d640, 0x0050_2670, 0x006d_cd70, 0x006d_4eb0, 0x0040_6d00, 0x0040_6d50, 0x0040_37d0, 0x0048_39c0, 0x0088_4eb0, 0x0045_7d70, 0x0086_7a40, 0x0040_fbf0, 0x0096_bcd0, 0x0096_db30, 0x0096_b810, 0x0096_b470, 0x0096_b050, 0x0096_eb40, 0x0088_b510, 0x0097_3ee0, 0x0065_0a30, 0x00aa_7030, 0x0046_dd00, 0x0057_5d70, 0x0093_cce0, 0x0045_9870, 0x0097_2d30, 0x0096_df40, 0x0097_5d10, 0x0096_1f90, 0x00ec_408c],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2640, 0x0000_0000), (0x0101_2644, 0x40ac_2000), (0x0101_62c0, 0x4000_0000), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff), (0x0108_4838, 0x4561_0000), (0x0108_c160, 0x0000_0000), (0x0108_c164, 0x40f8_6a00)];
    player_character_clear_cells_if_target_not_loaded: 0x0093_d500, [Object(0), Object(1), Object(2)], floats: false,
        answers: [0x0045_7d70, 0x0054_ca90, 0x0087_8160, 0x0045_39a0, 0x0096_d810, 0x0096_eb40, 0x0087_8250, 0x0087_8200, 0x0065_0a30, 0x00aa_7030],
        data: [];
    fn_0093d660: 0x0093_d660, [Object(0)], floats: true,
        answers: [0x0057_5d10, 0x0097_64a0, 0x0040_6d00, 0x0070_52f0, 0x0097_1c30, 0x0047_0470, 0x0047_02f0, 0x005e_58f0, 0x0088_49c0, 0x0057_5d70, 0x00ec_408c],
        data: [(0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_62c0, 0x4000_0000)];
    player_character_center_on_cell: 0x0093_db60, [Object(0), Word, Object(1)], floats: true,
        answers: [0x0046_1ae0, 0x0052_8540, 0x0046_1cf0, 0x0093_d500, 0x0058_5b30, 0x0054_cfd0, 0x0093_c200, 0x0045_72e0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_0093dd80: 0x0093_dd80, [Object(0)], floats: true,
        answers: [0x00aa_13e0, 0x0081_f580, 0x0097_3fd0],
        data: [(0x0101_2054, 0xbf80_0000)];
    fn_0093df50: 0x0093_df50, [Object(0)], floats: true,
        answers: [0x0052_71f0, 0x0093_e510, 0x0052_73c0, 0x00aa_13e0, 0x0081_f580, 0x0097_3fd0],
        data: [];
    fn_009445b0: 0x0094_45b0, [Object(0), Float, Of(&[0, 1, 0x6b00, 0x100]), Object(1), Word], floats: true,
        answers: [0x005e_5130, 0x004a_ae30, 0x0057_2380, 0x009a_88e0, 0x0093_1d90, 0x009c_7240, 0x0088_46e0, 0x0095_de30, 0x0045_7990, 0x0074_7d00, 0x0073_b020, 0x00a6_fc50, 0x009a_8af0, 0x0094_6020, 0x0094_6190, 0x0095_0a60, 0x00a2_3390, 0x0096_7ae0, 0x0095_0110, 0x008a_7570, 0x0040_8860, 0x0093_1d30, 0x0093_1e50],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6088, 0x3fc0_0000), (0x0101_6264, 0x3f40_0000), (0x0101_6b78, 0xbfc9_0fdb), (0x0101_6ff0, 0x0000_0000), (0x0101_6ff4, 0x3ff8_0000), (0x0101_ff38, 0x3fc9_0fdb), (0x0101_ff40, 0x6000_0000), (0x0101_ff44, 0x4009_21fb), (0x0101_ff48, 0x6000_0000), (0x0101_ff4c, 0x4019_21fb), (0x0101_ff58, 0x6000_0000), (0x0101_ff5c, 0xc009_21fb), (0x0101_ffa0, 0xa000_0000), (0x0101_ffa4, 0x3fb9_9999), (0x0102_3128, 0xa000_0000), (0x0102_312c, 0x3f91_df46), (0x0102_9790, 0x0000_0000), (0x0102_9794, 0x40df_ffc0), (0x0103_0f38, 0x6000_0000), (0x0103_0f3c, 0x3ff9_21fb), (0x0103_56d8, 0x0000_0000), (0x0103_56dc, 0x4038_0000), (0x0106_e960, 0x0000_0000), (0x0106_e964, 0x4094_0000), (0x0106_f2dc, 0x4470_0000), (0x0107_18b8, 0x0000_0000), (0x0107_18bc, 0x405e_0000), (0x0107_18c0, 0x3727_c5ac), (0x0108_b098, 0x6000_0000), (0x0108_b09c, 0xbff9_21fb)];
    timed_curve_start: 0x0094_6020, [Object(0), Float, Float, Float], floats: true,
        answers: [],
        data: [(0x0101_8144, 0x3d23_d70a), (0x0102_d934, 0x3ca3_d70a), (0x0107_5d30, 0x0000_0000), (0x0107_5d34, 0x4058_c000)];
    player_character_ammo_swap_helper: 0x0094_62c0, [Object(0), Of(&[0, 1, 0x6b00, 0x100]), Of(&[0, 1, 0x6b00, 0x100])], floats: false,
        answers: [0x0052_5980, 0x005f_65d0, 0x0057_6260, 0x0044_59e0, 0x004b_d7a0, 0x004b_f220, 0x004c_8f30, 0x008a_16d0, 0x004b_da70],
        data: [];
    fn_009466d0: 0x0094_66d0, [Object(0), Float, Of(&[0, 1, 0x6b00, 0x100])], floats: true,
        answers: [0x0094_a8c0, 0x00a2_3390, 0x0088_46e0, 0x0094_45b0, 0x00a2_4660, 0x0088_43a0, 0x008a_7570, 0x0052_5980, 0x008a_6970, 0x008a_6840, 0x00a2_4280, 0x00ad_7550, 0x00ad_8830, 0x004a_0c10, 0x0096_13c0, 0x008a_0b10, 0x0094_8310, 0x008b_bc10, 0x008a_16d0, 0x0096_7ae0, 0x008b_b650, 0x0089_4cc0, 0x0088_49c0, 0x0089_4d60, 0x0093_06d0, 0x0089_4f90, 0x0095_f6a0, 0x0089_5110, 0x0094_df80, 0x00ec_43fb, 0x0070_62e0, 0x0057_3170, 0x0056_10f0, 0x0056_15d0, 0x008c_3c40, 0x0095_0a60, 0x008d_3550, 0x0088_85e0, 0x008b_a600, 0x009b_b080, 0x0085_09a0, 0x0085_09f0],
        data: [(0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6088, 0x3fc0_0000), (0x0101_6ff0, 0x0000_0000), (0x0101_6ff4, 0x3ff8_0000), (0x0101_e2bc, 0x3dcc_cccd), (0x0101_ffa0, 0xa000_0000), (0x0101_ffa4, 0x3fb9_9999), (0x0102_40c0, 0x0000_0000), (0x0102_40c4, 0x4050_0000), (0x0102_e430, 0x0000_0000), (0x0102_e434, 0x4060_0000), (0x0108_b048, 0x4000_0000), (0x0108_b04c, 0x3f94_7ae1)];
    fn_00947d10: 0x0094_7d10, [Object(0)], floats: false,
        answers: [0x0040_1030, 0x0047_0470],
        data: [];
    fn_00947d80: 0x0094_7d80, [Object(0)], floats: false,
        answers: [0x0057_5d70, 0x0094_7d10, 0x0058_83c0, 0x0094_8000, 0x005a_e3d0, 0x0040_1030, 0x0047_0470, 0x0047_02f0, 0x0054_b8c0],
        data: [];
    fn_00948030: 0x0094_8030, [Object(0)], floats: false,
        answers: [],
        data: [];
    player_character_clear_map_marker_struct_list: 0x0094_8050, [Object(0)], floats: false,
        answers: [0x0040_1030, 0x0047_0470],
        data: [];
    player_character_reset_map_marker_struct_list: 0x0094_80c0, [Object(0)], floats: false,
        answers: [0x0057_5d70, 0x0094_8050, 0x0058_82a0, 0x0056_9060, 0x005a_e3d0, 0x0040_1030, 0x0047_0470, 0x0047_02f0],
        data: [];
    fn_009481d0: 0x0094_81d0, [Object(0)], floats: true,
        answers: [0x0095_0a60, 0x008a_7570, 0x005f_3780],
        data: [];
    fn_00948310: 0x0094_8310, [Object(0)], floats: true,
        answers: [0x0095_0a60, 0x009c_8cc0, 0x0058_d630, 0x0049_8d30, 0x00a2_4280, 0x008a_7570, 0x0049_5e40, 0x00a2_4660, 0x0088_46e0, 0x008a_6840, 0x004b_f220, 0x004b_da70, 0x004f_e160, 0x004c_8f30, 0x0088_c650, 0x008b_a3e0, 0x008b_a410, 0x0049_5740, 0x0049_4740, 0x008a_73e0, 0x0049_97b0, 0x0052_5980, 0x0047_4a80, 0x0096_3eb0, 0x008a_6970, 0x0070_9470, 0x0070_9430, 0x0089_4cc0, 0x005e_58f0, 0x004d_ff00, 0x0089_3a40, 0x0098_39b0, 0x0094_81d0],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_6088, 0x3fc0_0000), (0x0101_62c0, 0x4000_0000), (0x0101_7718, 0x4040_0000), (0x0101_7b78, 0x4120_0000)];
    fn_0094a0c0: 0x0094_a0c0, [Object(0), Object(1), Object(2), Of(&[0, 1, 0x6b00, 0x100])], floats: true,
        answers: [0x0045_7910, 0x0093_06d0, 0x0062_1ad0, 0x0062_1370, 0x0062_0bc0, 0x0045_7990, 0x0070_2680, 0x0088_53a0, 0x0062_14d0, 0x008c_4640, 0x00ec_408c],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_db80, 0x0000_0000), (0x0101_db84, 0x4010_0000), (0x0108_b0a0, 0x0000_0000), (0x0108_b0a4, 0x405f_0000)];
    player_character_update_ufo_camera: 0x0094_a8c0, [Object(0)], floats: true,
        answers: [0x00a2_3390, 0x0040_8820, 0x0043_f8d0, 0x00a2_4660, 0x0045_7fe0, 0x004b_4500, 0x00a5_9c60, 0x0057_5d70, 0x0058_6170, 0x006f_ca90, 0x006f_cdb0],
        data: [(0x0101_5a38, 0x0000_0000), (0x0101_5a3c, 0x402e_0000), (0x0101_62c0, 0x4000_0000), (0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000), (0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000), (0x0102_9790, 0x0000_0000), (0x0102_9794, 0x40df_ffc0), (0x0107_18f0, 0x0000_0000), (0x0107_18f4, 0x40be_a900), (0x0107_37c8, 0x0000_0000), (0x0107_37cc, 0x4097_7000), (0x0108_b0a8, 0x0000_0000), (0x0108_b0ac, 0xc097_7000)];
    player_character_update_camera: 0x0094_ae40, [Object(0), Of(&[0, 1, 0x6b00, 0x100]), Of(&[0, 1, 0x6b00, 0x100])], floats: true,
        answers: [0x00a7_12f0, 0x00ec_658f, 0x00c5_2020, 0x00b5_4000, 0x00a5_9c60, 0x009c_8ac0, 0x00a7_01b0, 0x00a5_9540, 0x0043_f8d0, 0x0093_3840, 0x0049_6550, 0x004b_3ae0, 0x0094_c380, 0x004b_4500, 0x0095_edf0, 0x0094_a0c0, 0x0058_d630, 0x008b_70d0, 0x008d_1b30, 0x00a5_92c0, 0x00ad_78b0, 0x00ad_7940, 0x0088_5560, 0x00ad_7990, 0x0045_7990, 0x0040_8860, 0x004a_0c10, 0x005d_c270, 0x0057_d0a0, 0x0057_5d70, 0x0058_6170, 0x006f_ca90, 0x006f_cdb0, 0x00c8_e160, 0x0095_0290],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_3974, 0x447a_0000), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0101_ff48, 0x6000_0000), (0x0101_ff4c, 0x4019_21fb), (0x0102_40b0, 0x0000_0000), (0x0102_40b4, 0x4020_0000), (0x0102_40c0, 0x0000_0000), (0x0102_40c4, 0x4050_0000), (0x0102_8338, 0x0000_0000), (0x0102_833c, 0x4080_0000), (0x0108_b0b0, 0x4000_0000), (0x0108_b0b4, 0x3fa4_7ae1)];
    fn_0094c3d0: 0x0094_c3d0, [Object(0), Word, Word], floats: true,
        answers: [],
        data: [];
    fn_008a81e0: 0x008a_81e0, [Object(0), Object(1)], floats: false,
        answers: [],
        data: [];
    fn_008a8230: 0x008a_8230, [Object(0), Object(1)], floats: false,
        answers: [],
        data: [];
    fn_008a8290: 0x008a_8290, [Object(0), Object(1)], floats: true,
        answers: [],
        data: [];
    fn_008d4cc0: 0x008d_4cc0, [Word], floats: true,
        answers: [],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_008d4db0: 0x008d_4db0, [Word], floats: true,
        answers: [],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_008d4ff0: 0x008d_4ff0, [Word, Word], floats: false,
        answers: [0x008a_b3a0],
        data: [];
    fn_009795e0: 0x0097_95e0, [Object(0), Word, Float], floats: true,
        answers: [0x0043_b300, 0x004d_7d70, 0x00a6_7360, 0x00a6_7410, 0x00a6_73d0],
        data: [];
    fn_00979840: 0x0097_9840, [Object(0), Word], floats: true,
        answers: [0x0043_b300, 0x004d_7d70, 0x00a6_7360, 0x00a6_7410, 0x00a6_73d0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_00979a70: 0x0097_9a70, [Object(0), Word, Float, Float], floats: true,
        answers: [0x0043_b300, 0x0097_9840, 0x0097_95e0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_00979c80: 0x0097_9c80, [Object(0)], floats: false,
        answers: [0x0040_1030, 0x007b_9000],
        data: [];
    fn_0097ee90: 0x0097_ee90, [Object(0)], floats: true,
        answers: [],
        data: [];
    fn_0097eee0: 0x0097_eee0, [Object(0)], floats: true,
        answers: [],
        data: [];
    fn_00988750: 0x0098_8750, [Object(0)], floats: false,
        answers: [],
        data: [];
    fn_00988770: 0x0098_8770, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    fn_00988790: 0x0098_8790, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    fn_009887b0: 0x0098_87b0, [Object(0), Object(1), Object(2), Object(3), Object(4), Object(5), Object(6)], floats: true,
        answers: [0x0098_65d0, 0x0066_e590, 0x0057_5650, 0x0099_a360, 0x0057_5ca0, 0x0098_39b0, 0x005a_c750, 0x0098_bfb0],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6970, 0x7f7f_ffff), (0x0101_712c, 0x40a0_0000), (0x0102_0998, 0x0000_0000), (0x0102_099c, 0x4014_0000), (0x0102_fc70, 0x0000_0000), (0x0102_fc74, 0x4034_0000), (0x0103_5810, 0x0000_0000), (0x0103_5814, 0x4044_0000), (0x0108_a7a0, 0x0000_0000), (0x0108_a7a4, 0x4190_0000), (0x0108_d540, 0x7f7f_ffff), (0x0108_d6e0, 0x0000_0000), (0x0108_d6e4, 0x404b_8000)];
    fn_00990f20: 0x0099_0f20, [], floats: false,
        answers: [0x0099_1080, 0x0097_a990, 0x0098_4a50, 0x0099_0070, 0x009a_6050],
        data: [];
    fn_009911c0: 0x0099_11c0, [Object(0)], floats: false,
        answers: [0x0098_3080, 0x009a_4fb0, 0x009a_3e90, 0x0099_3820],
        data: [];
    fn_00991600: 0x0099_1600, [Object(0), Small], floats: false,
        answers: [0x0099_14d0, 0x0096_ae90, 0x0060_0bc0, 0x0043_8af0, 0x0097_ef50, 0x0099_1770],
        data: [];
    fn_00991770: 0x0099_1770, [Object(0)], floats: true,
        answers: [0x0098_78b0, 0x0066_b0d0, 0x0052_4cf0, 0x00aa_13e0, 0x00a5_ecb0, 0x00c5_6680, 0x00c5_a0f0, 0x0043_91c0, 0x0043_9410, 0x004b_6e90, 0x00b5_7e30, 0x00a5_a040, 0x00a5_9c60],
        data: [(0x0101_622c, 0x3e80_0000), (0x0101_6248, 0x3f00_0000), (0x0101_6264, 0x3f40_0000), (0x0101_62c0, 0x4000_0000), (0x0102_f070, 0x0000_0000), (0x0102_f074, 0x4040_0000), (0x0108_aff0, 0x3e23_d70a), (0x0108_da38, 0x3f1e_b852)];
    fn_00993db0: 0x0099_3db0, [Object(0), Word, Word, Word, Word, Word], floats: false,
        answers: [0x0099_3fd0, 0x0099_4a90, 0x0099_42d0],
        data: [];
    fn_00993fd0: 0x0099_3fd0, [Object(0), Of(&[0, 1, 2, 7])], floats: false,
        answers: [],
        data: [];
    fn_00994350: 0x0099_4350, [Object(0), Word, Word, Word, Word], floats: false,
        answers: [0x0099_4270, 0x0040_1460, 0x0040_1030],
        data: [];
    fn_00994830: 0x0099_4830, [Word], floats: false,
        answers: [],
        data: [];
    fn_00994a90: 0x0099_4a90, [Object(0)], floats: false,
        answers: [],
        data: [];
    fn_00994bd0: 0x0099_4bd0, [Object(0), Word, Small], floats: false,
        answers: [0x009a_a4e0, 0x0099_4e60, 0x00aa_54a0, 0x0099_4f10],
        data: [(0x010a_2720, 0x0000_0004)];
    fn_00994f10: 0x0099_4f10, [Object(0), Word, Word, Word, Small], floats: true,
        answers: [0x006a_7c40, 0x0099_50a0, 0x006b_8ec0, 0x0099_64c0, 0x0099_65c0, 0x0099_6420, 0x0099_3db0, 0x0099_59f0, 0x0099_6660, 0x0099_6560],
        data: [];
    fn_009aae70: 0x009a_ae70, [Object(0), Word, Word, Word], floats: false,
        answers: [0x009a_a1b0, 0x0040_6d00, 0x0044_a670, 0x0040_6d50, 0x00ec_408c],
        data: [];
    fn_009ab160: 0x009a_b160, [Object(0)], floats: true,
        answers: [0x009a_bd00, 0x004b_45b0, 0x0043_f8d0],
        data: [(0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000)];
    fn_009ed5f0: 0x009e_d5f0, [Object(0)], floats: false,
        answers: [0x0067_8fd0, 0x0048_39c0],
        data: [];
    fn_009ed700: 0x009e_d700, [Object(0)], floats: false,
        answers: [0x0067_9120, 0x0085_79b0, 0x0048_4ce0, 0x0048_39c0],
        data: [];
    fn_009ed8d0: 0x009e_d8d0, [Object(0)], floats: false,
        answers: [0x0067_9340, 0x0085_79e0, 0x0048_39c0, 0x0048_4d00],
        data: [];
    fn_009f6830: 0x009f_6830, [Object(0), Word, Word, Word, Word, Word, Word, Word, Word], floats: true,
        answers: [0x006d_cee0, 0x006d_3ac0, 0x006d_62e0],
        data: [(0x0101_3974, 0x447a_0000)];
    search_package_calculate_location_to_examine: 0x009f_6900, [Object(0), Object(1), Object(2)], floats: true,
        answers: [0x008e_3dc0, 0x0057_5d70, 0x006d_7110, 0x009f_6830, 0x0099_aa80],
        data: [(0x0101_3974, 0x447a_0000), (0x0101_3dc0, 0x4396_0000), (0x0102_2454, 0x4448_0000)];
    fn_009f9570: 0x009f_9570, [Object(0)], floats: false,
        answers: [0x0067_9120, 0x0048_4ce0, 0x0048_4d20],
        data: [];
    fn_009f9660: 0x009f_9660, [Object(0)], floats: false,
        answers: [0x0067_9340, 0x0048_4d00, 0x0048_4d40],
        data: [];
    vats_get_count: 0x005a_e380, [Object(0)], floats: false,
        answers: [],
        data: [];
    vats_clear_data: 0x009c_6ba0, [Object(0)], floats: true,
        answers: [0x009c_a410, 0x0058_ce50, 0x0052_93f0],
        data: [];
    vats_set_mode: 0x009c_6c30, [Object(0), Word, Small], floats: true,
        answers: [0x00aa_13e0, 0x00a7_d670, 0x009c_9a50, 0x0052_93f0, 0x0052_a440, 0x0058_ce50, 0x008b_b650, 0x0089_4cc0, 0x00a2_5410, 0x0088_d7d0, 0x0077_1700, 0x009c_9ae0, 0x00b5_eed0],
        data: [(0x0101_6248, 0x3f00_0000)];
    fn_009c7240: 0x009c_7240, [Object(0)], floats: true,
        answers: [0x0058_d630, 0x009c_9920, 0x0058_ce50, 0x009c_8e00, 0x0058_bb50, 0x009c_8c40, 0x0095_0110, 0x009c_9280, 0x008b_70d0, 0x0049_7ca0, 0x009c_95e0, 0x0058_c5d0, 0x005e_5130, 0x0057_3090, 0x004a_ae30, 0x0058_cbc0, 0x0058_ccf0, 0x0052_9df0, 0x0052_99a0, 0x009c_8950, 0x0058_cf60, 0x008a_7570, 0x00a2_4280, 0x009c_86b0, 0x008a_6970, 0x008a_6840, 0x004b_da70, 0x0096_6ea0, 0x009c_6c30, 0x008a_1710, 0x005e_58f0, 0x0088_b740, 0x009c_9ae0],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_41cc, 0x38d1_b717), (0x0101_6978, 0xe000_0000), (0x0101_697c, 0x3f50_624d), (0x0101_7870, 0x3e99_999a)];
    vats_free_head_action: 0x009c_86b0, [Object(0)], floats: true,
        answers: [0x009c_8870, 0x0063_f7b0, 0x008b_70d0, 0x0049_8910, 0x0056_8ad0, 0x004d_5c60],
        data: [];
    fn_009c88a0: 0x009c_88a0, [Object(0), Object(1), Object(2)], floats: false,
        answers: [0x009c_8870, 0x0090_5330],
        data: [];
    vats_quit_vats_playback: 0x009c_8950, [Object(0), Small, Small], floats: true,
        answers: [0x009c_8870, 0x0090_5330, 0x009c_a410],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_009c8ac0: 0x009c_8ac0, [Object(0), Object(1)], floats: true,
        answers: [0x0058_d510],
        data: [];
    fn_009c8c40: 0x009c_8c40, [Object(0), Word], floats: true,
        answers: [0x009c_95e0, 0x009c_9920],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    vats_get_line_of_sight: 0x009c_8f20, [Object(0), Object(1)], floats: true,
        answers: [0x0045_43c0, 0x00c8_2870, 0x004a_3c20, 0x0093_06d0, 0x0081_9250, 0x004a_3da0, 0x004a_3eb0, 0x004a_3a70, 0x0069_6c30, 0x004b_5820, 0x0056_f930, 0x004a_3bc0, 0x00ec_408c],
        data: [(0x0101_2638, 0x0000_0000), (0x0101_263c, 0x404e_0000)];
    vats_update_melee_attack: 0x009c_9280, [Object(0), Object(1)], floats: true,
        answers: [0x008c_4850, 0x008c_4890, 0x008c_4640, 0x0082_ed80, 0x008a_1710, 0x009a_69c0, 0x0057_5830, 0x006d_3780, 0x009c_8f20, 0x0049_3bd0, 0x0060_0950],
        data: [(0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000)];
    fn_009c95e0: 0x009c_95e0, [Object(0), Object(1)], floats: true,
        answers: [0x008b_70d0, 0x009c_9920, 0x0045_7990],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    vats_use_next_camera: 0x009c_9920, [Object(0)], floats: true,
        answers: [0x0058_ce50, 0x0095_0110, 0x0058_d630],
        data: [];
    fn_009c9ae0: 0x009c_9ae0, [Object(0), Word], floats: true,
        answers: [0x004a_0c10, 0x004b_3ae0, 0x0088_53a0, 0x00b5_b610, 0x0045_7990],
        data: [(0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000)];
    fn_009c9e90: 0x009c_9e90, [Object(0), Word], floats: false,
        answers: [0x009c_8870, 0x0090_5330, 0x0063_f7b0],
        data: [];
    vats_is_melee_command: 0x009c_9f60, [Object(0), Object(1)], floats: false,
        answers: [],
        data: [];
    fn_009c9fe0: 0x009c_9fe0, [Object(0), Object(1), Float], floats: true,
        answers: [0x0045_7910],
        data: [(0x0101_6410, 0x42c8_0000)];
    fn_009ca1f0: 0x009c_a1f0, [Object(0)], floats: false,
        answers: [0x009c_8950, 0x009c_a4a0, 0x009c_71a0, 0x009c_6c30, 0x0077_1700],
        data: [];
    fn_009ca2c0: 0x009c_a2c0, [Object(0), Word, Word], floats: false,
        answers: [0x009c_8950, 0x009c_a4a0, 0x009c_71a0, 0x009c_6c30],
        data: [];
    vats_clear_command_list: 0x009c_a410, [Object(0)], floats: false,
        answers: [0x008b_70d0, 0x0049_8910, 0x009c_8870],
        data: [];
    virtual_actor_path_handler_init: 0x009e_a820, [Object(0), Float, Float], floats: true,
        answers: [0x006e_7800],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    virtual_actor_path_handler_update: 0x009e_a8a0, [Object(0), Float], floats: true,
        answers: [0x008b_c7f0, 0x008a_0b10, 0x0058_9850, 0x004b_13c0, 0x009e_ad90, 0x0057_5d70, 0x008a_d1c0, 0x0093_34b0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2640, 0x0000_0000), (0x0101_2644, 0x40ac_2000), (0x0108_48d0, 0x0000_0000), (0x0108_48d4, 0x408c_2000)];
    virtual_actor_path_handler_use_door_at_node: 0x009e_ad90, [Object(0), Word], floats: true,
        answers: [0x008c_7aa0, 0x0087_b650, 0x0087_b190, 0x0057_5830, 0x0057_3170, 0x0047_4cb0, 0x0055_d520, 0x0093_34b0],
        data: [(0x0102_f078, 0x0000_0000), (0x0102_f07c, 0x40c3_8800)];
    bs_linear_task_thread_thread_proc: 0x008c_7720, [Object(0)], floats: false,
        answers: [0x0044_24e0, 0x0044_2550],
        data: [];
    fn_009ab390: 0x009a_b390, [Object(0), Float], floats: true,
        answers: [0x009c_3190, 0x009b_c8f0, 0x004a_0c10, 0x004b_13c0, 0x00a5_9400, 0x0093_44a0, 0x008b_0dd0, 0x004b_da70, 0x0052_4b80, 0x0052_4be0, 0x0047_6b70, 0x004e_44b0, 0x004e_4470, 0x0057_57d0, 0x0057_5770, 0x0057_57a0, 0x008b_bc10, 0x0052_4c40, 0x0057_5830, 0x009b_f470],
        data: [(0x0101_ff50, 0x40c9_0fdb), (0x0102_2958, 0x461c_4000), (0x0102_3128, 0xa000_0000), (0x0102_312c, 0x3f91_df46), (0x0103_1148, 0x47ae_147b), (0x0103_114c, 0x3f84_7ae1), (0x0105_3114, 0xc170_0000)];
    dialogue_package_speak: 0x009e_e0a0, [Object(0), Word], floats: true,
        answers: [0x0093_4250, 0x0093_3150, 0x00ad_9060, 0x00ad_bfd0, 0x0043_8470, 0x0083_c850, 0x0040_48e0, 0x0040_37d0, 0x0040_47f0, 0x0040_6d30, 0x00ad_7480, 0x00ad_8be0, 0x00ad_8b60, 0x00ad_8f20, 0x00ad_8870, 0x0070_5210, 0x00ec_408c],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_62c0, 0x4000_0000), (0x0101_7b78, 0x4120_0000), (0x0101_b268, 0x4248_0000)];
    character_progression_force_level: 0x008d_5300, [Object(0), Word], floats: false,
        answers: [0x0087_f9f0, 0x0064_8b50, 0x0047_dfe0, 0x008d_5270, 0x007d_f4e0, 0x007d_f5d0],
        data: [];
    flame_projectile_update_projectile: 0x009b_34c0, [Object(0), Float], floats: true,
        answers: [0x0043_f8d0, 0x009c_6330, 0x0057_5830, 0x009c_3190, 0x0057_8060, 0x0057_8170, 0x009b_c8f0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0102_90d0, 0x4000_0000), (0x0102_90d4, 0x3fd3_3333)];
    fn_009f1600: 0x009f_1600, [Word, Word], floats: true,
        answers: [0x0056_8e50, 0x0057_5d10, 0x0057_23b0, 0x0056_9160, 0x0057_85e0, 0x0089_1db0, 0x006d_cd70, 0x0056_8fa0, 0x006d_ce10, 0x006d_62c0],
        data: [(0x0101_e704, 0x4300_0000), (0x0102_2454, 0x4448_0000)];
    high_actor_culler_operate: 0x008d_6d40, [Object(0), Object(1)], floats: true,
        answers: [0x0041_3f40, 0x00c4_7150],
        data: [];
    missile_projectile_update_projectile: 0x009b_8030, [Object(0), Float], floats: true,
        answers: [0x009b_abe0, 0x009b_c8f0, 0x004b_5820, 0x0062_c250, 0x009c_6330, 0x0057_5830, 0x009b_f470, 0x009c_5f30, 0x009c_6030, 0x0045_7990, 0x009b_f300, 0x004b_3890, 0x0045_8e20, 0x00a6_8bf0, 0x0043_f8d0, 0x0055_d520, 0x009c_3190],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_008d54e0: 0x008d_54e0, [Word, Word], floats: false,
        answers: [],
        data: [];
    fn_008d6bb0: 0x008d_6bb0, [Object(0), Word], floats: false,
        answers: [0x00a6_94a0, 0x00aa_13e0, 0x00c4_fb10, 0x0066_b0d0, 0x00c3_5e00, 0x00c4_6970, 0x004a_ddc0, 0x0043_9920],
        data: [];
    fn_00906f80: 0x0090_6f80, [Object(0), Small, Small, Small], floats: false,
        answers: [],
        data: [];
    fn_00937fd0: 0x0093_7fd0, [], floats: false,
        answers: [],
        data: [];
    fn_009380e0: 0x0093_80e0, [Object(0)], floats: false,
        answers: [],
        data: [];
    fn_0096a850: 0x0096_a850, [Object(0)], floats: false,
        answers: [0x0096_af30, 0x0096_ad30, 0x0096_ae90],
        data: [];
    fn_0096ad30: 0x0096_ad30, [Object(0), Word], floats: false,
        answers: [0x0096_afc0, 0x004e_de70],
        data: [];
    fn_00982630: 0x0098_2630, [Object(0), Object(1)], floats: true,
        answers: [0x0045_7990, 0x0040_4040],
        data: [(0x0101_e568, 0x0000_0000), (0x0101_e56c, 0x406f_e000), (0x0102_31d8, 0x0000_0000), (0x0102_31dc, 0x4070_0000), (0x0102_40b0, 0x0000_0000), (0x0102_40b4, 0x4020_0000), (0x0102_f070, 0x0000_0000), (0x0102_f074, 0x4040_0000)];
    fn_00984290: 0x0098_4290, [Object(0)], floats: false,
        answers: [0x0040_1030, 0x0063_f7b0, 0x007b_9000],
        data: [];
    fn_0098f960: 0x0098_f960, [Object(0), Word, Word, Word], floats: false,
        answers: [0x00ec_7230],
        data: [];
    fn_009a3b20: 0x009a_3b20, [Object(0), Word, Word, Word], floats: false,
        answers: [0x00ec_7230],
        data: [];
    fn_009a49b0: 0x009a_49b0, [Object(0), Word, Float], floats: true,
        answers: [],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000)];
    fn_009a60e0: 0x009a_60e0, [Word, Float], floats: true,
        answers: [0x009a_6ae0, 0x009a_64d0, 0x0042_2700, 0x0088_b880],
        data: [(0x0101_6970, 0x7f7f_ffff)];
    fn_009aa1b0: 0x009a_a1b0, [Word, Word], floats: true,
        answers: [0x0000_0000],
        data: [];
    fn_009d69f0: 0x009d_69f0, [Object(0), Word, Float, Word], floats: true,
        answers: [0x0063_3c90],
        data: [];
    fn_009ed350: 0x009e_d350, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    fn_009f25f0: 0x009f_25f0, [Object(0), Word], floats: false,
        answers: [0x0067_9a90, 0x0048_39c0, 0x00ec_43fb, 0x0090_5330, 0x0063_f7b0],
        data: [];
    fn_009f6d50: 0x009f_6d50, [Object(0)], floats: true,
        answers: [0x0045_7fe0],
        data: [(0x0101_e704, 0x4300_0000), (0x0102_31a0, 0x4400_0000), (0x0103_2adc, 0x4380_0000)];
    fn_009f8fa0: 0x009f_8fa0, [Object(0), Object(1), Object(2), Word], floats: false,
        answers: [0x00ec_7230],
        data: [];
}
