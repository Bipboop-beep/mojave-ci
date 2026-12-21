//! The explored worlds of the functions in `engine_typed::ai`: what each takes, which callees answer made-up words and
//! the constants it reads.

use super::explore::Arg::{Float, Object, Small, Word};
use super::worlds;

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
    detailed_actor_path_handler_check_goal_reached: 0x009e_8000, [Object(0)], floats: true,
        answers: [0x006d_5340, 0x0040_8840, 0x0047_4cb0, 0x0055_d520, 0x0088_53a0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_6970, 0x7f7f_ffff), (0x0109_2508, 0x0000_0000), (0x0109_250c, 0x40d9_0000)];
    fn_009e8790: 0x009e_8790, [Object(0)], floats: true,
        answers: [],
        data: [];
    detailed_actor_path_handler_warp_to_next_node: 0x009e_8800, [Object(0)], floats: true,
        answers: [0x0058_9850, 0x008b_e350, 0x009e_3c00, 0x006d_cd70, 0x006d_d6f0, 0x0042_fb00, 0x006d_d640, 0x006d_7490, 0x0042_fa40, 0x009d_f010],
        data: [(0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0101_e6ec, 0x4280_0000), (0x0101_e704, 0x4300_0000), (0x0102_90b8, 0x4000_0000), (0x0102_90bc, 0x3fe3_3333)];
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
    mobile_object_init_havok: 0x0093_0c70, [Object(0)], floats: true,
        answers: [0x0057_b520, 0x0045_43c0, 0x008a_ad40, 0x00c6_c210, 0x0042_e8c0, 0x0043_8170, 0x0041_3f40, 0x0043_81b0, 0x00c6_a200, 0x0093_06d0, 0x00c6_da50, 0x0081_0510, 0x0055_3300, 0x00c7_41e0, 0x0063_3c90, 0x0081_0640, 0x0043_b4f0, 0x0070_c440, 0x0062_6cb0, 0x00c6_de10, 0x0093_1ed0, 0x00ca_2ad0, 0x0081_0660, 0x00c6_d7a0, 0x00b6_b910, 0x00c6_a350, 0x0087_e130, 0x008e_4e50, 0x0042_2b90, 0x0041_d6d0, 0x0062_b8d0, 0x00ec_408c],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_622c, 0x3e80_0000)];
    fn_009344d0: 0x0093_44d0, [Object(0), Object(1), Object(2), Word, Word, Word, Object(3), Object(4), Object(5), Small, Small, Small, Small, Small], floats: true,
        answers: [0x0040_c0e0, 0x0040_37d0, 0x0040_6d30, 0x0093_4250, 0x0057_23b0, 0x004d_5ad0, 0x0090_5f30, 0x004d_52d0, 0x0093_5f00, 0x0093_44a0, 0x004d_5930, 0x00ad_7480, 0x00ad_9060, 0x00ad_c050, 0x00ad_8be0, 0x00ad_8b60, 0x00ad_8f20, 0x00ad_89b0, 0x00ad_8870, 0x00ad_8b30, 0x004d_5850, 0x00ec_408c],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000), (0x0101_db88, 0x0000_0000), (0x0101_db8c, 0x403e_0000), (0x0101_df44, 0x3e4c_cccd), (0x0102_09a8, 0x2000_0000), (0x0102_09ac, 0x3fa1_1111)];
}
