//! The explored worlds of the functions in `engine_typed::forms`: what each takes, which callees answer made-up words and
//! the constants it reads.

use super::explore::Arg::{Double, Float, Object, Of, Small, Word};

worlds! {
    fn_0058fd40: 0x0058_fd40, [Object(0), Object(1)], floats: false,
        answers: [0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0047_27f0, 0x0090_5820, 0x0047_26f0, 0x00ec_408c],
        data: [];
    bgs_list_form_init_item: 0x0058_fe50, [Object(0)], floats: false,
        answers: [0x0048_4e60, 0x0048_5d50, 0x0048_39c0, 0x0090_5330, 0x0063_f7b0],
        data: [];
    bgs_movable_static_init_item: 0x004f_bb70, [Object(0)], floats: false,
        answers: [0x0047_8be0, 0x0048_aa80, 0x0048_4e60, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb],
        data: [];
    bgs_movable_static_load: 0x004f_bc70, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_7050, 0x0048_92d0, 0x0048_a7b0, 0x0047_81e0, 0x0048_61f0, 0x0047_27f0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    bgs_note_init_item: 0x005e_8900, [Object(0)], floats: false,
        answers: [0x0048_4e60, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb, 0x0090_5330, 0x0063_f7b0, 0x0047_b6a0],
        data: [];
    fn_005e8d60: 0x005e_8d60, [Object(0), Word], floats: false,
        answers: [0x00ec_43fb, 0x0048_5270, 0x005a_e380, 0x005f_65d0, 0x0040_1030, 0x004f_29c0, 0x0048_2c50, 0x0048_e270],
        data: [];
    fn_005e8f90: 0x005e_8f90, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    fn_005e9300: 0x005e_9300, [Object(0), Small], floats: false,
        answers: [],
        data: [];
    bgs_note_activate: 0x005e_9360, [Object(0), Word, Word, Word, Word, Word], floats: true,
        answers: [0x00ec_43fb, 0x0056_7790, 0x0057_85e0, 0x0047_e040, 0x0094_fd30, 0x0096_6a70, 0x0057_4400],
        data: [];
    bgs_open_close_form_is_open_close_form: 0x0047_a490, [Word], floats: false,
        answers: [],
        data: [];
    fn_0047a520: 0x0047_a520, [Object(0), Word], floats: false,
        answers: [0x0085_3130],
        data: [];
    bgs_open_close_form_handle_activate: 0x0047_a560, [Word, Word, Word], floats: true,
        answers: [0x0065_3270, 0x0047_a520, 0x00ec_43fb, 0x0057_2d30, 0x0057_2d50, 0x0057_2db0, 0x008c_7aa0, 0x0087_b140, 0x00c6_a270, 0x00c6_9ee0, 0x0047_aab0, 0x00ad_73b0, 0x00ad_8b60, 0x00ad_8830, 0x0041_e690, 0x0047_a3a0, 0x0047_b250],
        data: [(0x0101_712c, 0x40a0_0000), (0x0101_ab70, 0x7f7f_ffff)];
    fn_0047ac70: 0x0047_ac70, [Word, Word], floats: false,
        answers: [0x0047_ab40, 0x0041_3f40, 0x00ec_6da0, 0x005a_c750, 0x0041_e660, 0x0047_a3a0, 0x0041_e690, 0x008c_7aa0, 0x0087_b540, 0x006c_0720, 0x006c_0dc0, 0x0087_b580, 0x006c_0f10],
        data: [(0x0101_712c, 0x40a0_0000)];
    bgs_open_close_form_set_open_state: 0x0047_aec0, [Word, Small, Small], floats: true,
        answers: [0x008c_7aa0, 0x0087_b600, 0x0057_2d50, 0x0057_2db0, 0x0065_3270, 0x0047_a520, 0x0041_d490, 0x0047_b220, 0x0047_aab0, 0x00a5_9c60, 0x0041_3f40, 0x0057_8a30, 0x00c6_bd00, 0x0056_8e50, 0x006c_0720, 0x006c_0dc0, 0x006c_0f10],
        data: [(0x0101_ab70, 0x7f7f_ffff)];
    bgs_open_close_form_snap_havok_to_3d: 0x0047_b360, [Object(0)], floats: true,
        answers: [0x0063_3c90, 0x00c8_02d0, 0x00c8_0330, 0x00a5_9c60, 0x0045_cec0],
        data: [];
    bgs_projectile_init_item: 0x004f_d0c0, [Object(0)], floats: false,
        answers: [0x0047_8be0, 0x0048_4e60, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb],
        data: [];
    bgs_projectile_clone3d: 0x004f_d510, [Object(0), Word, Small], floats: true,
        answers: [0x0050_ee50, 0x004a_d050, 0x00a5_d2c0, 0x004a_d270, 0x004b_0e20, 0x004b_0ba0, 0x0050_fbf0],
        data: [];
    bgs_projectile_load: 0x004f_d6f0, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_7050, 0x0048_92d0, 0x0047_81e0, 0x0048_61f0, 0x0048_93e0, 0x0047_27f0, 0x004f_ccf0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    bgs_projectile_save: 0x004f_da00, [Object(0)], floats: false,
        answers: [0x0048_55a0, 0x0048_7010, 0x0048_91d0, 0x0047_7f20, 0x004f_ccf0, 0x0048_5e20, 0x0048_cee0, 0x0048_56f0, 0x0048_5910, 0x0048_5680],
        data: [];
    fn_004fdf60: 0x004f_df60, [Object(0)], floats: true,
        answers: [0x0048_7f50],
        data: [(0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000)];
    bgs_projectile_get_pre_clone_count: 0x004f_e080, [Object(0), Word], floats: false,
        answers: [0x0052_5b20, 0x004f_e160],
        data: [];
    tes_object_weap_get_form_clip_rounds: 0x004f_e160, [Object(0), Small], floats: true,
        answers: [0x004b_cf60],
        data: [];
    bgs_quest_objective_load: 0x005e_c370, [Object(0), Object(1)], floats: false,
        answers: [0x0047_26b0, 0x0047_27f0, 0x00ec_5ec0, 0x0047_2890, 0x005e_c440, 0x0047_26f0, 0x00ec_408c],
        data: [];
    // QOBJ (index) and NNAM (display text) are absent from the default chunk tags.
    // Both seeds read QOBJ then NNAM. The text size is zero for 55 and one for 145.
    bgs_quest_objective_load_known_chunks: 0x005e_c370, [Object(0), Object(1)], floats: false,
        answers: [0x0047_26b0, 0x0047_27f0, 0x00ec_5ec0, 0x0047_2890, 0x005e_c440, 0x0047_26f0, 0x00ec_408c],
        data: [], words: [0x4a42_4f51, 0x4d41_4e4e], seeds: [55, 145];
    fn_005ec460: 0x005e_c460, [Object(0)], floats: false,
        answers: [0x005e_c4d0],
        data: [];
    bgs_ragdoll_save: 0x005e_e110, [Object(0)], floats: false,
        answers: [0x0048_55a0, 0x0048_91d0, 0x0048_5910, 0x0048_5990, 0x005e_e380, 0x0048_5730, 0x005e_e580, 0x0040_48e0, 0x0048_56f0, 0x0048_5680],
        data: [];
    bgs_ragdoll_load: 0x005e_e640, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_92d0, 0x005e_ee80, 0x005e_f010, 0x005e_f1f0, 0x005e_f3d0, 0x0047_27f0, 0x005e_e380, 0x005e_e580, 0x0040_37f0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    fn_005ef1f0: 0x005e_f1f0, [Object(0), Word, Small], floats: false,
        answers: [0x0084_54f0, 0x005e_fa80, 0x005e_f9a0, 0x0072_ba80],
        data: [];
    fn_005ef3d0: 0x005e_f3d0, [Object(0), Word, Small], floats: false,
        answers: [0x0084_54f0, 0x005e_fc90, 0x005e_fbc0, 0x0072_ba80],
        data: [];
    fn_005efb30: 0x005e_fb30, [Object(0), Word, Word], floats: false,
        answers: [0x005e_f9a0],
        data: [];
    fn_005efd40: 0x005e_fd40, [Object(0), Word, Word], floats: false,
        answers: [0x005e_fbc0],
        data: [];
    power_attack_roll: 0x0064_4810, [Word, Float, Of(&[0, 1, 0x6b00, 0x100]), Of(&[0, 1, 0x6b00, 0x100]), Of(&[0, 1, 0x6b00, 0x100])], floats: true,
        answers: [0x0048_7f50],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000)];
    dodge_decision: 0x0064_4a70, [Word, Of(&[0, 1, 0x6b00, 0x100]), Of(&[0, 1, 0x6b00, 0x100]), Float, Float, Of(&[0, 1, 0x6b00, 0x100]), Of(&[0, 1, 0x6b00, 0x100]), Small], floats: true,
        answers: [0x0048_7f50],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_6ff0, 0x0000_0000), (0x0101_6ff4, 0x3ff8_0000), (0x0103_57a0, 0x0000_0000), (0x0103_57a4, 0x4048_8000)];
    two_handed: 0x0064_6cb0, [Word], floats: true,
        answers: [],
        data: [(0x0101_de30, 0x0000_0000), (0x0101_de34, 0x3fe8_0000), (0x0105_1680, 0xe000_0000), (0x0105_1684, 0x3fe5_70a3)];
    dismember_roll: 0x0064_6e50, [Word, Word, Word, Word, Word, Of(&[0, 1, 0x6b00, 0x100]), Word, Word], floats: true,
        answers: [0x0048_7f50],
        data: [(0x0101_6408, 0x4000_0000), (0x0101_640c, 0x3f84_7ae1)];
    vats_chance_to_hit: 0x0064_6f70, [Word, Word, Word, Word, Word, Float, Word, Word, Float, Float, Float, Word], floats: true,
        answers: [0x0064_7730, 0x0052_5ae0, 0x0064_6880, 0x0066_ef50, 0x0052_4b80, 0x0057_dd70, 0x005e_58f0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6410, 0x42c8_0000), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0101_ff40, 0x6000_0000), (0x0101_ff44, 0x4009_21fb), (0x0102_1928, 0x0000_0000), (0x0102_192c, 0x4008_0000), (0x0102_3128, 0xa000_0000), (0x0102_312c, 0x3f91_df46)];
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
    load: 0x0050_5e70, [Word, Word], floats: true,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_e3d0, 0x0050_6850, 0x0048_61f0, 0x0047_26f0, 0x00ec_408c],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000)];
    save: 0x0050_60f0, [Word], floats: false,
        answers: [0x0048_55a0, 0x0048_cee0, 0x0048_56f0, 0x0048_e370, 0x0050_6850, 0x0048_5e20, 0x0048_5680],
        data: [];
    copy: 0x0050_62a0, [Word, Word], floats: false,
        answers: [0x00ec_43fb, 0x0048_51b0, 0x0040_1460],
        data: [];
    compare: 0x0050_63d0, [Word, Word], floats: false,
        answers: [0x00ec_43fb, 0x0048_5270, 0x00ec_4835],
        data: [];
    data_defaults: 0x0050_6510, [Word], floats: true,
        answers: [],
        data: [(0x0101_6248, 0x3f00_0000), (0x0101_7b78, 0x4120_0000), (0x0102_3cd8, 0x437f_0000)];
    data_swap: 0x0050_6850, [Word], floats: false,
        answers: [],
        data: [];
    setup_particle_shader: 0x0050_7060, [Word, Word, Word], floats: true,
        answers: [0x0050_7550],
        data: [(0x0102_3cd8, 0x437f_0000)];
    color_divide: 0x0050_74e0, [Word, Word, Float], floats: true,
        answers: [],
        data: [];
    set_color_c4: 0x0050_7630, [Word, Word, Word, Word, Word], floats: false,
        answers: [],
        data: [];
    set_color_d4: 0x0050_7660, [Word, Word, Word, Word, Word], floats: false,
        answers: [],
        data: [];
    set_color_e4: 0x0050_7690, [Word, Word, Word, Word, Word], floats: false,
        answers: [],
        data: [];
    texture_effect_data: 0x0050_7830, [Word, Word, Word, Word], floats: true,
        answers: [0x00aa_13e0, 0x00b6_68b0, 0x0066_b0d0],
        data: [(0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000), (0x0102_3cd8, 0x437f_0000)];
    start_texture_shader: 0x0050_7b40, [Word, Word, Word], floats: false,
        answers: [0x00a5_9d30, 0x0041_3f40, 0x0040_8b20, 0x00b6_75c0],
        data: [];
    stop_texture_shader: 0x0050_7c90, [Word, Word, Word], floats: false,
        answers: [0x00a5_9d30, 0x00b6_75c0],
        data: [];
    fn_00512d40: 0x0051_2d40, [Object(0), Word], floats: false,
        answers: [0x0048_7f50],
        data: [];
    check_function_arguments: 0x005e_5b80, [Word, Word, Word, Word, Word, Word, Word], floats: false,
        answers: [],
        data: [];
    set_value: 0x005e_5c70, [Word, Word, Word, Word, Word], floats: true,
        answers: [0x005e_5b80],
        data: [];
    add_value: 0x005e_5cc0, [Word, Word, Word, Word, Word], floats: true,
        answers: [0x005e_5b80],
        data: [];
    multiply_value: 0x005e_5d20, [Word, Word, Word, Word, Word], floats: true,
        answers: [0x005e_5b80],
        data: [];
    add_random_value: 0x005e_5d80, [Word, Word, Word, Word, Word], floats: true,
        answers: [0x005e_5b80, 0x0047_6b70],
        data: [];
    add_scaled_count: 0x005e_5df0, [Word, Word, Word, Word, Word], floats: true,
        answers: [0x005e_5b80],
        data: [];
    set_absolute: 0x005e_5ea0, [Word, Word, Word, Word, Word], floats: true,
        answers: [0x005e_5b80, 0x0040_8840],
        data: [];
    set_negative_absolute: 0x005e_5ef0, [Word, Word, Word, Word, Word], floats: true,
        answers: [0x005e_5b80, 0x0040_8840],
        data: [];
    add_leveled_items: 0x005e_5f50, [Word, Word, Word, Word, Word], floats: false,
        answers: [0x005e_5b80, 0x0048_8350, 0x004b_f220, 0x0048_26d0, 0x0041_0360, 0x0041_9ad0, 0x0041_8800, 0x0041_9ed0, 0x005a_bf60, 0x0041_9f80, 0x0048_1680],
        data: [];
    add_activate_choice: 0x005e_61b0, [Word, Word, Word, Word, Word], floats: false,
        answers: [0x005e_5b80, 0x0041_3f40, 0x005a_c1e0, 0x005a_e3d0],
        data: [];
    create_data: 0x005e_6280, [Word], floats: true,
        answers: [0x005e_63f0, 0x005e_6540],
        data: [];
    one_value_duplicate: 0x005e_6670, [Word], floats: true,
        answers: [0x005e_63f0],
        data: [];
    one_value_compare: 0x005e_6700, [Word, Word], floats: true,
        answers: [0x00ec_43fb],
        data: [];
    two_value_duplicate: 0x005e_67f0, [Word], floats: true,
        answers: [],
        data: [];
    two_value_compare: 0x005e_6890, [Word, Word], floats: true,
        answers: [0x00ec_43fb],
        data: [];
    two_value_save: 0x005e_6900, [Word], floats: true,
        answers: [0x005e_6250, 0x0048_5990],
        data: [];
    two_value_load: 0x005e_6970, [Word, Word], floats: true,
        answers: [0x0047_2890],
        data: [];
    leveled_list_duplicate: 0x005e_69d0, [Word], floats: false,
        answers: [],
        data: [];
    leveled_list_load: 0x005e_6b00, [Word, Word], floats: false,
        answers: [0x0047_2890],
        data: [];
    leveled_list_init_item: 0x005e_6b70, [Word, Word], floats: false,
        answers: [0x0048_4e60, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb, 0x0047_4cb0],
        data: [];
    activate_choice_duplicate: 0x005e_6cd0, [Word], floats: false,
        answers: [0x005e_6540, 0x005e_6c60, 0x0041_3f40, 0x005a_a420],
        data: [];
    activate_choice_load: 0x005e_6ee0, [Word, Word], floats: false,
        answers: [0x0047_26b0, 0x005e_28b0, 0x005e_2a20, 0x0090_5820, 0x00ec_5ec0, 0x0047_2890, 0x0040_37f0, 0x0040_3d30, 0x005a_ae70, 0x0050_0910, 0x0047_27f0, 0x005e_6c60, 0x0047_2840, 0x00ec_408c],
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
    fn_004b1e80: 0x004b_1e80, [Object(0), Object(1), Object(2), Object(3)], floats: true, varied: 300,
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
    add_root_filename_list: 0x005f_f950, [Word, Word], floats: false,
        answers: [0x005f_38d0, 0x00ec_68e4, 0x005a_e3d0, 0x0063_f7b0, 0x0047_02f0],
        data: [];
    add_loaded_idle: 0x005f_fbf0, [Word, Word], floats: false,
        answers: [0x0096_a610],
        data: [];
    init_loaded_idles: 0x005f_fc20, [Word], floats: false,
        answers: [0x0096_ae90, 0x005f_edb0, 0x0060_0bc0],
        data: [];
    release_all: 0x005f_fd20, [Word], floats: false,
        answers: [0x004b_9ba0, 0x006b_7f20, 0x0040_1030, 0x0063_f7b0, 0x0047_02f0, 0x005f_ff90, 0x005e_03d0, 0x0043_8af0],
        data: [];
    clear_root_forms: 0x0060_0030, [Word], floats: false,
        answers: [0x004b_9ba0, 0x006b_7f20, 0x0086_3db0],
        data: [];
    add_root_idle_array: 0x0060_0170, [Word, Word, Word, Small], floats: false,
        answers: [0x0060_0560, 0x0040_6d30, 0x005f_f890, 0x0044_7850, 0x005f_f950, 0x0047_0200, 0x0044_7330, 0x00ec_408c],
        data: [];
    rebuild_root_filename_lists: 0x0060_03c0, [Word], floats: false,
        answers: [0x004b_9ba0, 0x006b_7f20, 0x0040_1030, 0x0063_f7b0, 0x0047_02f0, 0x0044_7330, 0x005f_f950],
        data: [];
    add_root_idle_array_of_model: 0x0060_04f0, [Word, Word], floats: false,
        answers: [0x0048_95b0, 0x0060_07f0, 0x0060_0170, 0x00ec_408c],
        data: [];
    root_idle_array: 0x0060_0560, [Word, Word], floats: false,
        answers: [0x0085_3130],
        data: [];
    root_idle_array_of_model: 0x0060_05c0, [Word, Word], floats: false,
        answers: [0x0048_95b0, 0x0060_07f0, 0x0060_0560, 0x00ec_408c],
        data: [];
    loose_idle_array: 0x0060_0630, [Word, Word], floats: false,
        answers: [0x0085_3130],
        data: [];
    loose_idle_array_of_model: 0x0060_0690, [Word, Word], floats: false,
        answers: [0x0048_95b0, 0x0060_07f0, 0x0060_0630, 0x00ec_408c],
        data: [];
    root_filename_list: 0x0060_0700, [Word, Word, Word], floats: false,
        answers: [0x0040_6d30, 0x0085_3130, 0x00ec_408c],
        data: [];
    idle_dir_name: 0x0060_07f0, [Word, Word], floats: false,
        answers: [0x0040_6d30, 0x0048_12f0, 0x0044_a670, 0x0040_6d50, 0x00ec_408c],
        data: [];
    idle_to_play: 0x0060_0950, [Word, Word, Word], floats: false,
        answers: [0x0057_15d0, 0x0060_07f0, 0x0060_0560, 0x005f_f2e0, 0x005f_f280, 0x00ec_408c],
        data: [];
    string_template_map_destruct: 0x0060_0d90, [Word], floats: false,
        answers: [0x00aa_10f0, 0x0060_0e50],
        data: [];
    fn_004bf4b0: 0x004b_f4b0, [Object(0), Word], floats: false,
        answers: [0x004b_f630, 0x004c_a200, 0x004c_a330, 0x0042_de90, 0x0044_59e0],
        data: [];
    fn_004bf660: 0x004b_f660, [Object(0), Word, Word], floats: false,
        answers: [0x004b_f630, 0x0040_3d30, 0x004c_a200, 0x004c_a330, 0x0042_de90, 0x0044_59e0],
        data: [];
    fn_004ce380: 0x004c_e380, [Object(0), Word, Word, Small, Small, Small, Small, Word, Word], floats: true,
        answers: [0x00ec_43fb, 0x0048_0db0, 0x005f_65d0, 0x004b_ddd0, 0x0048_2a90, 0x004c_0cf0, 0x004b_cb70, 0x0048_e8a0, 0x005a_e380, 0x0040_fe20, 0x0063_f7b0, 0x0047_0470, 0x0047_02f0, 0x0042_16f0, 0x0056_7790, 0x0041_8660, 0x0041_9700, 0x0041_8770, 0x0041_aed0, 0x004c_37d0, 0x004b_d5c0, 0x0041_9ad0, 0x0048_2720, 0x0040_6f60, 0x008a_dcf0, 0x0070_52f0, 0x0040_37d0, 0x0070_4af0, 0x0048_1eb0, 0x0041_0360],
        data: [(0x0101_62c0, 0x4000_0000)];
    inventory_changes_container_has_objects: 0x004c_ffe0, [Object(0), Word, Word, Word, Word, Word, Word], floats: false,
        answers: [0x004c_fe20, 0x0067_9e00, 0x0067_9ba0],
        data: [];
    fn_004d0900: 0x004d_0900, [Object(0), Small], floats: true,
        answers: [0x004b_da70, 0x005e_58f0, 0x004b_e380, 0x0048_ebc0, 0x0048_1eb0, 0x004b_c8f0, 0x0041_8ba0, 0x0041_8c00, 0x0041_8770, 0x004b_ddd0, 0x008b_a2f0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000), (0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000)];
    fn_004d1180: 0x004d_1180, [Object(0), Word], floats: true,
        answers: [0x004b_da70, 0x004b_ddd0, 0x004b_e380, 0x005e_58f0, 0x0048_ebc0, 0x00ec_43fb],
        data: [(0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000)];
    fn_004d4830: 0x004d_4830, [Object(0), Word, Word, Word], floats: false,
        answers: [0x0048_0db0, 0x0048_2a90],
        data: [];
    inventory_changes_get_item_group: 0x004d_4b00, [Object(0), Word, Word], floats: false,
        answers: [0x004c_a200, 0x004c_a330, 0x005a_e3d0, 0x0044_59e0, 0x004b_f630],
        data: [];
    inventory_changes_get_repair_item_group: 0x004d_4bd0, [Object(0), Word, Word], floats: false,
        answers: [0x004c_a200, 0x004c_a330, 0x0047_bb50, 0x005a_e3d0, 0x0044_59e0, 0x004b_f630],
        data: [];
    inventory_changes_get_item_mod_group: 0x004d_4ca0, [Object(0), Word, Word], floats: false,
        answers: [0x004c_a200, 0x004c_a330, 0x005a_e3d0, 0x0044_59e0, 0x004b_f630],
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
    fn_004d5c80: 0x004d_5c80, [Object(0)], floats: false,
        answers: [0x004d_5b60],
        data: [];
    fn_004d5d50: 0x004d_5d50, [], floats: false,
        answers: [0x004d_5dd0, 0x0040_3d30],
        data: [];
    misc_stat_manager_get_id_by_name: 0x004d_5eb0, [Word], floats: false,
        answers: [0x0040_4dc0],
        data: [];
    fn_004d5f20: 0x004d_5f20, [Word], floats: false,
        answers: [],
        data: [];
    fn_004d5f60: 0x004d_5f60, [Word], floats: false,
        answers: [],
        data: [];
    fn_004d5fa0: 0x004d_5fa0, [Object(0)], floats: false,
        answers: [0x0086_5e50],
        data: [];
    misc_stat_manager_load_game: 0x004d_6020, [Word], floats: false,
        answers: [0x0086_4980],
        data: [];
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
        answers: [0x0060_47c0, 0x004a_b250, 0x00ec_43fb, 0x0042_e8c0, 0x005f_1590, 0x004b_f220, 0x004c_8c10, 0x0044_59e0, 0x0093_44a0, 0x0060_6820, 0x0060_6050, 0x0060_62e0],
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
    fn_0067cb70: 0x0067_cb70, [Object(0), Word, Word, Word, Word, Word, Word], floats: true,
        answers: [],
        data: [];
    fn_0067cc20: 0x0067_cc20, [Object(0), Word, Word, Word, Word, Word], floats: true,
        answers: [],
        data: [];
    tes_use_weapon_package_data_copy: 0x0067_cd90, [Object(0), Object(1)], floats: true,
        answers: [0x00ec_43fb, 0x007b_3fa0, 0x0067_0b30, 0x0067_f4d0],
        data: [];
    tes_use_weapon_package_data_save: 0x0067_d350, [Object(0)], floats: true,
        answers: [0x0040_3d30, 0x0067_ca10, 0x0048_5990, 0x0068_02f0, 0x0067_f6c0],
        data: [];
    tes_use_weapon_package_data_set_attack_target: 0x0067_d470, [Object(0), Word], floats: false,
        answers: [0x007b_3fa0],
        data: [];
    tes_use_weapon_package_data_load_game: 0x0067_d6b0, [Object(0), Word], floats: false,
        answers: [0x0086_4980, 0x0086_48a0, 0x0048_39c0, 0x00ec_43fb, 0x0068_07b0, 0x0067_fbe0],
        data: [];
    package_event_action_load: 0x0067_dd20, [Object(0), Object(1)], floats: false,
        answers: [0x0040_1660, 0x005a_a0f0, 0x0047_26b0, 0x005e_28b0, 0x005e_2a20, 0x0090_5820, 0x00ec_5ec0, 0x0047_2890, 0x0040_37f0, 0x0040_3d30, 0x005a_ae70, 0x0050_0910, 0x0047_27f0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    package_event_action_init_item: 0x0067_e190, [Object(0), Object(1)], floats: false,
        answers: [0x0048_4e60, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb, 0x0047_4cb0, 0x0043_b2b0, 0x0048_4490, 0x005a_b400],
        data: [];
    create_entry: 0x005e_96e0, [Word], floats: false,
        answers: [],
        data: [];
    quest_entry_duplicate: 0x005e_9940, [Word], floats: false,
        answers: [],
        data: [];
    quest_entry_load: 0x005e_9b00, [Word, Word], floats: false,
        answers: [0x0047_26b0, 0x0047_2890, 0x0047_26f0],
        data: [];
    ability_entry_duplicate: 0x005e_9cc0, [Word], floats: false,
        answers: [],
        data: [];
    ability_entry_load: 0x005e_9e20, [Word, Word], floats: false,
        answers: [0x0047_26b0, 0x0047_2890, 0x0047_26f0],
        data: [];
    check_condition_filters: 0x005e_a060, [Word, Word, Word], floats: false,
        answers: [0x0055_a2f0, 0x0048_4490, 0x0057_5690, 0x0068_0c60, 0x0055_a430, 0x00ec_408c],
        data: [];
    entry_point_entry_duplicate: 0x005e_a3a0, [Word], floats: false,
        answers: [0x00ec_782f, 0x0068_0a70],
        data: [];
    entry_point_entry_load: 0x005e_a790, [Word, Word], floats: false,
        answers: [0x0047_26b0, 0x0047_2890, 0x00ec_782f, 0x0068_0960, 0x005e_6280, 0x0047_26f0],
        data: [];
    load_005eada0: 0x005e_ada0, [Word, Word], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_7050, 0x0048_e3d0, 0x0068_0960, 0x005e_96e0, 0x005e_b410, 0x0047_26f0, 0x00ec_408c],
        data: [];
    compare_005eb280: 0x005e_b280, [Word, Word], floats: false,
        answers: [0x00ec_43fb, 0x0048_5270, 0x0068_0b70, 0x005a_e380],
        data: [];
    player_sex_matches: 0x005e_b5e0, [Word], floats: false,
        answers: [0x0068_1600],
        data: [];
    apply_ranks: 0x005e_b6a0, [Word, Word, Word, Word, Word], floats: false,
        answers: [],
        data: [];
    build_description: 0x005e_bac0, [Word, Word, Word], floats: false,
        answers: [0x0068_0f70, 0x0040_6d00, 0x0041_3f40, 0x0040_6d50, 0x00ec_408c],
        data: [];
    tes_race_load: 0x0061_0cd0, [Object(0), Object(1)], floats: true,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_7050, 0x0047_27f0, 0x0048_d290, 0x0090_5820, 0x0048_61f0, 0x0048_0130, 0x0060_b340, 0x0040_3d30, 0x0060_b370, 0x0048_9100, 0x0047_2840, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb, 0x0061_3810, 0x0040_1030, 0x0061_3910, 0x0048_e3d0, 0x0048_92d0, 0x0061_1db0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    fn_00611e50: 0x0061_1e50, [Object(0)], floats: true,
        answers: [0x0096_11e0, 0x009d_2510, 0x0048_55a0, 0x0048_7010, 0x0048_2cb0, 0x0048_d330, 0x0048_bb70, 0x0061_1db0, 0x0048_5e20, 0x0048_5910, 0x0048_56d0, 0x0048_5710, 0x0048_56f0, 0x00ec_5ec0, 0x0048_0100, 0x0048_91d0, 0x0048_9240, 0x0048_e370, 0x005a_e380, 0x0040_1030, 0x0040_3d30, 0x0060_b370, 0x0048_5950, 0x0048_5680, 0x00ec_408c],
        data: [];
    tes_race_get_body_texture: 0x0061_49b0, [Object(0), Word, Word, Word, Word, Small], floats: true,
        answers: [0x0063_3c90, 0x00ec_782f, 0x0066_b0d0, 0x0060_45f0, 0x0061_4640, 0x0040_37d0, 0x00ec_5fce, 0x0045_cec0, 0x0045_68c0, 0x0061_47e0, 0x0061_48f0, 0x00a6_1b90, 0x0040_6d30, 0x0040_6d50, 0x0065_37d0, 0x0065_1b50, 0x0065_2af0, 0x0065_21e0, 0x0065_29a0, 0x00a6_1fb0, 0x0065_b410, 0x0043_8170, 0x00a5_fba0, 0x0043_81b0, 0x00a6_1c50, 0x00ec_408c],
        data: [];
    fn_004a8b40: 0x004a_8b40, [Word, Word, Object(0)], floats: false,
        answers: [0x0057_c850, 0x0084_d310],
        data: [];
    fn_004a8bb0: 0x004a_8bb0, [Object(0), Object(1), Small, Small], floats: true,
        answers: [0x004a_8fe0, 0x004a_8f50, 0x004a_7c40, 0x004a_8230, 0x004a_7d20, 0x004a_a3a0, 0x005a_e3d0, 0x0063_f7b0, 0x004a_a890, 0x0043_8af0, 0x0046_ffb0, 0x004a_a340],
        data: [];
    fn_004a8fe0: 0x004a_8fe0, [], floats: false,
        answers: [0x0044_f560],
        data: [];
    fn_004aa3d0: 0x004a_a3d0, [Object(0), Object(1), Small], floats: false,
        answers: [0x0057_c850, 0x0044_4ed0, 0x00a5_9d30],
        data: [];
    fn_004aa5d0: 0x004a_a5d0, [Object(0)], floats: false,
        answers: [0x004b_9ba0, 0x006b_7f20, 0x004a_a650, 0x0043_8af0],
        data: [];
    fn_004aa720: 0x004a_a720, [Object(0), Object(1), Word, Object(2)], floats: false,
        answers: [0x0085_3130, 0x004a_a830, 0x0084_4700, 0x0066_b0d0, 0x005f_65d0, 0x005a_e3d0],
        data: [];
    fn_004aa890: 0x004a_a890, [Object(0)], floats: false,
        answers: [0x004b_9ba0, 0x006b_7f20],
        data: [];
    fn_004b0aa0: 0x004b_0aa0, [Object(0), Word, Word], floats: false,
        answers: [0x004e_e8a0, 0x0090_5330, 0x004b_08e0],
        data: [];
    fn_004b0ba0: 0x004b_0ba0, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    fn_004b1070: 0x004b_1070, [Object(0)], floats: false,
        answers: [0x004b_1190],
        data: [];
    fn_004b10a0: 0x004b_10a0, [Object(0)], floats: false,
        answers: [0x004b_1190],
        data: [];
    fn_004b10f0: 0x004b_10f0, [Small, Small], floats: false,
        answers: [],
        data: [];
    fn_004b1190: 0x004b_1190, [Word], floats: false,
        answers: [],
        data: [];
    fn_004baf10: 0x004b_af10, [Object(0)], floats: true,
        answers: [0x0063_3c90, 0x0045_cec0, 0x0045_1570, 0x00aa_13e0, 0x00a5_ecb0, 0x0066_b0d0, 0x0040_1050, 0x00aa_1070, 0x00a7_5dc0, 0x0054_77f0, 0x00b6_fc90, 0x0043_8230, 0x00a7_1cc0, 0x0043_9410, 0x00b5_7e30, 0x004f_2ee0, 0x00a7_12f0, 0x00a5_9c60, 0x00a7_01b0, 0x00a7_5c20, 0x00a7_5650, 0x0049_ec80, 0x00b6_e110, 0x00a5_a040, 0x004a_0eb0, 0x00b6_60d0, 0x004a_0fd0, 0x00b6_b260, 0x00b6_b8d0, 0x00b6_bee0, 0x00b6_c0d0, 0x00b6_b790, 0x004b_c320, 0x004a_0f60],
        data: [(0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_62c0, 0x4000_0000), (0x0101_6968, 0x0000_0000), (0x0101_696c, 0x40a0_0000), (0x0101_a6b0, 0x0000_0000), (0x0101_a6b4, 0xbff0_0000)];
    fn_004bc1f0: 0x004b_c1f0, [Object(0), Float, Float, Float], floats: true,
        answers: [],
        data: [];
    fn_004bc450: 0x004b_c450, [Object(0), Object(1)], floats: false,
        answers: [],
        data: [];
    fn_004bc4c0: 0x004b_c4c0, [], floats: false,
        answers: [],
        data: [];
    fn_004d65a0: 0x004d_65a0, [Object(0), Word], floats: false,
        answers: [0x0085_3130, 0x005a_e3d0, 0x0046_ffb0],
        data: [(0x00fd_f28c, 0x00d8_1216)];
    fn_004d66d0: 0x004d_66d0, [Object(0), Word, Object(1)], floats: true,
        answers: [0x0041_3f40, 0x0040_6d00, 0x0040_6d50, 0x0043_b300, 0x0084_4700, 0x004d_9100, 0x005e_03d0, 0x004a_dd50, 0x0065_3270, 0x004d_8690, 0x004d_8830, 0x004d_7ab0, 0x004d_7df0, 0x00ec_408c],
        data: [(0x00fd_f28c, 0x00d8_1216), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000)];
    fn_004d74c0: 0x004d_74c0, [Word, Word, Word], floats: false,
        answers: [0x0040_3d30],
        data: [(0x00fd_f28c, 0x00d8_1216)];
    fn_004d75b0: 0x004d_75b0, [Word, Word, Word, Word], floats: false,
        answers: [0x004d_7890, 0x0040_3d30, 0x004d_74c0],
        data: [(0x00fd_f288, 0x00d8_1208), (0x00fd_f28c, 0x00d8_1216), (0x00fd_f2a4, 0x00d8_1280), (0x00fd_f2a8, 0x00d8_1290), (0x00fd_f2ac, 0x00d8_129c), (0x00fd_f2e0, 0x00d8_126e)];
    fn_004d78c0: 0x004d_78c0, [Word, Word, Word], floats: true,
        answers: [0x00a5_a040, 0x00a5_9c60, 0x00a6_6150, 0x00a6_6370, 0x0041_3f40, 0x0040_6d30, 0x0040_6d50, 0x00a6_40b0, 0x00a6_5300, 0x00ec_408c],
        data: [];
    fn_004d7ab0: 0x004d_7ab0, [Object(0), Word, Word], floats: false,
        answers: [0x0065_3270, 0x004d_9100, 0x004d_7d70, 0x004a_dd50, 0x005e_03d0, 0x00ec_408c],
        data: [(0x00fd_f28c, 0x00d8_1216)];
    fn_004d7df0: 0x004d_7df0, [Object(0), Word, Object(1)], floats: false,
        answers: [0x0065_3270, 0x004d_9100, 0x004a_dd50, 0x005e_03d0, 0x004d_80b0, 0x00ec_408c],
        data: [(0x00fd_f28c, 0x00d8_1216)];
    fn_004d80b0: 0x004d_80b0, [Object(0), Word, Word], floats: false,
        answers: [0x004d_9100, 0x004a_dd50, 0x005e_03d0, 0x0065_3270, 0x004a_e6a0, 0x00c8_d0d0, 0x004d_8630, 0x004d_8560, 0x004d_85a0, 0x004d_8530, 0x00ec_408c],
        data: [(0x00fd_f28c, 0x00d8_1216)];
    fn_004d8830: 0x004d_8830, [Object(0), Word, Word], floats: false,
        answers: [0x0041_3f40, 0x0040_6d00, 0x004d_8a40, 0x00ec_408c],
        data: [(0x00fd_f28c, 0x00d8_1216)];
    fn_004d8a40: 0x004d_8a40, [Object(0), Word, Word], floats: false,
        answers: [0x004d_9100, 0x005e_03d0],
        data: [(0x00fd_f28c, 0x00d8_1216)];
    fn_004d8b90: 0x004d_8b90, [Object(0), Word, Word], floats: true,
        answers: [0x004d_9100, 0x00ec_43fb, 0x0041_3f40, 0x0040_6d00, 0x005e_03d0, 0x00ec_408c, 0x0000_4d8c],
        data: [(0x00fd_f28c, 0x00d8_1216), (0x0101_db88, 0x0000_0000), (0x0101_db8c, 0x403e_0000)];
    fn_004de600: 0x004d_e600, [], floats: true,
        answers: [0x00a5_bdd0, 0x00a5_9c60],
        data: [(0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0102_28a0, 0x9999_999a), (0x0102_28a4, 0x3fd9_9999)];
    fn_004de8e0: 0x004d_e8e0, [Word, Float, Word, Float, Float], floats: true,
        answers: [0x004d_f040, 0x00aa_13e0, 0x004d_ea80, 0x00a5_bca0, 0x0043_8170, 0x00a5_b950, 0x0043_81b0, 0x00b8_1420, 0x00a5_9c60],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_004e0540: 0x004e_0540, [], floats: true,
        answers: [0x004d_ee10, 0x004d_ee70, 0x00aa_13e0, 0x00a7_12f0, 0x0066_b0d0, 0x00a5_9c60, 0x00a7_01b0, 0x00a5_ecb0, 0x0063_fb70],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_1598, 0x0000_0000), (0x0101_159c, 0xbfe0_0000), (0x0101_6248, 0x3f00_0000), (0x0102_2958, 0x461c_4000), (0x0102_295c, 0xbf00_0000), (0x0102_2960, 0x3f80_0054)];
    fn_004e08a0: 0x004e_08a0, [Word], floats: true,
        answers: [0x00aa_13e0, 0x00a5_ecb0, 0x0040_1050, 0x004d_fea0, 0x0047_6b70, 0x004d_ff00, 0x004b_4500, 0x00a7_4410, 0x00b8_1200, 0x004d_fe80, 0x0043_9410, 0x00b5_7e30],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_6248, 0x3f00_0000)];
    fn_004e1650: 0x004e_1650, [Object(0)], floats: true,
        answers: [0x0063_3c90, 0x004e_d7a0, 0x004e_d7d0, 0x004e_d800, 0x00aa_13e0, 0x00a5_ecb0, 0x0066_b0d0, 0x0043_8170],
        data: [(0x0101_6248, 0x3f00_0000), (0x0101_e2bc, 0x3dcc_cccd)];
    fn_004e19c0: 0x004e_19c0, [Object(0)], floats: false,
        answers: [0x004e_6620, 0x0066_b0d0, 0x00b6_da10, 0x004e_d900, 0x004b_9900, 0x004e_dbd0, 0x004e_dad0, 0x004e_d9d0, 0x004a_1a30, 0x0045_cec0],
        data: [];
    fn_004e1bc0: 0x004e_1bc0, [Object(0), Word, Word], floats: true,
        answers: [0x0046_dd00, 0x004a_0c10, 0x0064_28b0, 0x004e_3320, 0x004e_21b0, 0x004e_8950, 0x004e_8a00, 0x004e_8ec0, 0x004e_6a80],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_5f5c, 0xff7f_ffff), (0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0102_31b0, 0xe000_0000), (0x0102_31b4, 0x47ef_ffff)];
    fn_004e2050: 0x004e_2050, [Float, Double], floats: true,
        answers: [],
        data: [];
    fn_004e2080: 0x004e_2080, [Float, Double], floats: true,
        answers: [],
        data: [];
    fn_004fa500: 0x004f_a500, [Object(0), Small, Word, Small], floats: false,
        answers: [0x0044_a670, 0x004f_a670, 0x004f_a610],
        data: [];
    fn_004fa6f0: 0x004f_a6f0, [Object(0), Word, Word, Word, Float], floats: true,
        answers: [0x0047_6b70, 0x004a_0c10, 0x00aa_13e0, 0x0068_2b00, 0x0068_90b0],
        data: [(0x0101_2054, 0xbf80_0000), (0x0101_7b78, 0x4120_0000), (0x0102_0758, 0x0000_0000), (0x0102_075c, 0x4024_0000), (0x0102_49d8, 0x42b4_0000)];
    fn_00507e30: 0x0050_7e30, [Object(0), Object(1), Float, Float, Float, Of(&[0, 1, 0x6b00, 0x100])], floats: true,
        answers: [0x0050_8090, 0x0050_8240, 0x0050_8140, 0x0050_81d0],
        data: [];
    fn_005081d0: 0x0050_81d0, [Object(0), Float], floats: true,
        answers: [0x004e_44b0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_00508240: 0x0050_8240, [Object(0), Float], floats: true,
        answers: [0x004e_44b0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_005082b0: 0x0050_82b0, [Object(0), Float, Float, Float, Of(&[0, 1, 0x6b00, 0x100]), Float, Float, Float, Float, Float], floats: true,
        answers: [0x0040_8840],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0102_6994, 0x3ea8_f5c3), (0x0102_6998, 0x6000_0000), (0x0102_699c, 0x3fd5_1eb8)];
    fn_0050de60: 0x0050_de60, [Object(0), Word, Word, Word], floats: true,
        answers: [0x0048_7f50, 0x004e_44b0, 0x008c_7aa0, 0x0087_ad50, 0x00a5_9c60, 0x0040_8840, 0x0045_cec0],
        data: [(0x0101_1588, 0x0000_0000), (0x0101_158c, 0x3fe0_0000), (0x0101_1590, 0x0000_0000), (0x0101_1594, 0x4000_0000), (0x0101_2054, 0xbf80_0000), (0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6408, 0x4000_0000), (0x0101_640c, 0x3f84_7ae1), (0x0101_81bc, 0x3d4c_cccd), (0x0101_e2bc, 0x3dcc_cccd), (0x0101_ff48, 0x6000_0000), (0x0101_ff4c, 0x4019_21fb), (0x0102_0998, 0x0000_0000), (0x0102_099c, 0x4014_0000), (0x0102_1928, 0x0000_0000), (0x0102_192c, 0x4008_0000), (0x0102_90b0, 0x0000_0000), (0x0102_90b4, 0x3fd0_0000), (0x0102_90b8, 0x4000_0000), (0x0102_90bc, 0x3fe3_3333), (0x0102_90c0, 0xa000_0000), (0x0102_90c4, 0x3fd9_9999), (0x0102_90c8, 0xc000_0000), (0x0102_90cc, 0x4004_cccc), (0x0102_90d0, 0x4000_0000), (0x0102_90d4, 0x3fd3_3333), (0x0102_90d8, 0x4000_0000), (0x0102_90dc, 0x3ffb_3333), (0x0102_90e0, 0xc000_0000), (0x0102_90e4, 0x3ff4_cccc), (0x0102_90e8, 0x2000_0000), (0x0102_90ec, 0x41ac_71c7), (0x0102_90f0, 0x4000_0000), (0x0102_90f4, 0x3ff3_3333), (0x0102_90f8, 0xa000_0000), (0x0102_90fc, 0x3ff1_9999), (0x0102_9100, 0x6000_0000), (0x0102_9104, 0x41b5_5555)];
    fn_0050e6c0: 0x0050_e6c0, [], floats: true,
        answers: [],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    fn_0050fe50: 0x0050_fe50, [Object(0), Object(1)], floats: true,
        answers: [0x0050_fd90, 0x0044_4ed0, 0x0063_3c90, 0x0044_72a0, 0x0092_c870, 0x00aa_13e0, 0x00b4_e150, 0x0040_c110, 0x0045_c6b0, 0x0050_fdf0, 0x0044_7080, 0x00ec_408c],
        data: [(0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000)];
    fn_00510130: 0x0051_0130, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    fn_005101e0: 0x0051_01e0, [Object(0), Word, Word], floats: false,
        answers: [],
        data: [];
    fn_005102e0: 0x0051_02e0, [Object(0)], floats: false,
        answers: [],
        data: [];
    fn_00510360: 0x0051_0360, [Object(0), Word], floats: false,
        answers: [],
        data: [];
    fn_005111e0: 0x0051_11e0, [Object(0), Word], floats: false,
        answers: [0x00ec_43fb, 0x0051_10e0, 0x0050_1c90, 0x0040_37d0, 0x0048_5270],
        data: [];
    fn_005113f0: 0x0051_13f0, [Object(0), Word, Word, Small, Word, Word], floats: true,
        answers: [0x008b_e940, 0x0095_0a60, 0x0049_6080, 0x0057_85e0, 0x0056_7790, 0x008c_0ec0, 0x00ad_7480, 0x0041_a6a0, 0x00ad_8b60, 0x00ad_8f20, 0x00ad_8830, 0x0047_a560, 0x0047_b250, 0x0083_25b0],
        data: [];
    count_cell: 0x004a_7d20, [Word, Word], floats: false,
        answers: [0x004a_9600, 0x0042_f4e0, 0x0057_c850, 0x0084_d310, 0x0043_8af0, 0x004a_8090, 0x0042_fe80, 0x004a_9970],
        data: [];
    collect_addon_nodes: 0x004a_80c0, [Word], floats: false,
        answers: [0x004a_7c80, 0x004a_9690, 0x0048_cee0, 0x0040_6d30, 0x0040_6d50, 0x0044_7080, 0x00c5_11f0, 0x0065_3270, 0x004a_82d0, 0x0045_a5e0, 0x00ec_408c],
        data: [];
    collect_from_node: 0x004a_8230, [Word, Word, Word, Of(&[0, 1])], floats: false,
        answers: [0x0043_8af0, 0x004a_80c0, 0x0040_3d30, 0x004a_82d0],
        data: [];
    collect_recursive: 0x004a_82d0, [Word, Word, Word, Word, Word], floats: false,
        answers: [0x0041_3f40, 0x00ec_7ec0, 0x0043_b300, 0x0065_3270, 0x0044_4ed0, 0x0056_5580, 0x005f_65d0, 0x0090_5820, 0x0041_f050, 0x004a_8b00, 0x004a_9240, 0x00a5_9d30, 0x00b7_0790, 0x00b7_0590, 0x0085_3130, 0x0084_4700, 0x00b7_0680, 0x004a_1ff0, 0x004a_8090, 0x00a7_2550, 0x00b5_b4a0, 0x0045_a1c0],
        data: [];
    build_m_number_string: 0x004a_9120, [Float, Word, Word], floats: true,
        answers: [0x004a_9050, 0x0040_6f60],
        data: [(0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000), (0x0101_ecb8, 0x0000_0000), (0x0101_ecbc, 0x4090_0000), (0x0101_ece0, 0x0000_0000), (0x0101_ece4, 0x4130_0000)];
    model_score: 0x004a_9240, [Word], floats: false,
        answers: [0x00ec_408c],
        data: [];
    insert_entry: 0x004a_9690, [Word, Word, Word], floats: false,
        answers: [0x004a_9a60, 0x004a_9b50, 0x004a_9ab0, 0x006a_8500],
        data: [];
    texture_data_map_base_construct: 0x004a_97e0, [Word, Word], floats: false,
        answers: [0x00aa_1070, 0x0040_3d30],
        data: [];
    cell_map_base_construct: 0x004a_98e0, [Word, Word], floats: false,
        answers: [0x00aa_1070, 0x0040_3d30],
        data: [];
    append_entry: 0x004a_9a60, [Word, Word], floats: false,
        answers: [0x006b_3fd0, 0x004a_9ab0],
        data: [];
    move_entries: 0x004a_9b50, [Word, Word, Word, Word], floats: false,
        answers: [0x00ec_7230],
        data: [];
    texture_flag_map_base_construct: 0x004a_9c50, [Word, Word], floats: false,
        answers: [0x00aa_1070, 0x0040_3d30],
        data: [];
    actor_map_base_construct: 0x004a_9ef0, [Word, Word], floats: false,
        answers: [0x00aa_1070, 0x0040_3d30],
        data: [];
    int_map_base_construct: 0x004a_a080, [Word, Word], floats: false,
        answers: [0x00aa_1070, 0x0040_3d30],
        data: [];
    light_map_base_construct: 0x004a_a210, [Word, Word], floats: false,
        answers: [0x00aa_1070, 0x0040_3d30],
        data: [];
    init_item: 0x004f_fcb0, [Word], floats: false,
        answers: [0x0051_0770, 0x0048_4e60, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb, 0x0043_b2b0, 0x005a_b400, 0x0068_0a20],
        data: [];
    set_thread_word: 0x004f_ffe0, [Word], floats: false,
        answers: [],
        data: [];
    load_00500000: 0x0050_0000, [Word, Word], floats: false,
        answers: [0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_7050, 0x0048_92d0, 0x0048_a7b0, 0x0047_27f0, 0x0048_cd90, 0x0047_81e0, 0x005e_28b0, 0x005e_2a20, 0x0090_5820, 0x0040_37f0, 0x0040_3d30, 0x005a_ae70, 0x0050_0910, 0x0050_0960, 0x0050_1170, 0x0068_0960, 0x0047_26f0, 0x00ec_408c],
        data: [];
    save_00500a40: 0x0050_0a40, [Word], floats: false,
        answers: [0x0048_55a0, 0x0048_7010, 0x0048_a520, 0x0048_cca0, 0x0047_7f20, 0x0048_2cb0, 0x0048_5910, 0x0048_5990, 0x0044_a670, 0x0048_56f0, 0x0048_58f0, 0x005a_be00, 0x0068_0910, 0x0048_5680],
        data: [];
    copy_00500cb0: 0x0050_0cb0, [Word, Word], floats: false,
        answers: [0x00ec_43fb, 0x0040_1460, 0x0050_1050, 0x0050_0960, 0x0050_1c10, 0x005a_a420, 0x0068_0a70, 0x0050_1170, 0x0051_1120],
        data: [];
    compare_00500e60: 0x0050_0e60, [Word, Word], floats: false,
        answers: [0x00ec_43fb, 0x00ec_4835, 0x005a_e380, 0x0050_1c30, 0x005a_b240, 0x0068_0b70, 0x0051_11e0],
        data: [];
    clear_items: 0x0050_1050, [Word], floats: false,
        answers: [0x0050_10c0],
        data: [];
    add_item: 0x0050_1170, [Word, Word], floats: false,
        answers: [0x0090_5820],
        data: [];
    hack_lock_level: 0x0050_11a0, [Word, Word], floats: true,
        answers: [0x0050_1a30, 0x0056_7e10, 0x0087_f9f0],
        data: [];
    activate: 0x0050_1310, [Word, Word, Word, Word, Word, Word], floats: true,
        answers: [0x0047_b250, 0x0096_6c60, 0x0050_17a0, 0x004b_d510, 0x0066_e950, 0x0040_6f60, 0x0070_52f0, 0x00ad_7550, 0x00ad_8830, 0x0040_37d0, 0x0050_12c0, 0x0056_7790, 0x0057_85e0, 0x0047_e040, 0x0094_fd30, 0x0047_a560],
        data: [(0x0101_62c0, 0x4000_0000)];
    handle_open_finish: 0x0050_15f0, [Word, Word, Word], floats: true,
        answers: [0x0096_6c60, 0x0070_9470, 0x0050_17a0, 0x004b_d510, 0x0066_e950, 0x0040_6f60, 0x0070_52f0, 0x0040_37d0, 0x0047_a560],
        data: [(0x0101_62c0, 0x4000_0000)];
    is_hack_eligible: 0x0050_1760, [Word, Word, Float], floats: true,
        answers: [0x0050_17a0],
        data: [];
    min_skill_to_hack: 0x0050_17a0, [Word, Word], floats: true,
        answers: [0x0050_11a0],
        data: [(0x0101_6970, 0x7f7f_ffff)];
    lock_out: 0x0050_1930, [Word, Word], floats: false,
        answers: [0x0041_bf50, 0x0041_be10],
        data: [];
    is_locked_out: 0x0050_1990, [Word], floats: true,
        answers: [0x0041_bf50, 0x005e_58f0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000)];
    is_unlocked: 0x0050_1ae0, [Word, Word], floats: false,
        answers: [0x0041_c060],
        data: [];
    conversation_copy: 0x0061_c210, [Word, Word, Word], floats: false,
        answers: [0x0061_c330, 0x0041_3f40, 0x0090_5820],
        data: [];
    conversation_init_item: 0x0061_c360, [Object(0), Object(1)], floats: false,
        answers: [0x0061_a310, 0x0061_9d00, 0x0041_3f40, 0x0048_4e60, 0x0048_5d50, 0x0048_39c0, 0x0061_e2b0, 0x00ec_623a, 0x0040_37d0, 0x00ec_408c],
        data: [];
    clear_responses: 0x0061_cad0, [Word], floats: false,
        answers: [0x0061_cb30],
        data: [];
    copy_responses: 0x0061_cb60, [Word, Word], floats: false,
        answers: [0x0061_cad0, 0x0061_6ce0, 0x0061_74d0, 0x0061_cc60],
        data: [];
    link_last: 0x0061_cc90, [Word, Word], floats: false,
        answers: [],
        data: [];
    construct: 0x0061_ccd0, [Word, Word], floats: false,
        answers: [0x0048_3370, 0x0061_cf40],
        data: [];
    destructor: 0x0061_ceb0, [Word], floats: false,
        answers: [0x0061_cff0, 0x0046_ffb0, 0x0040_37d0, 0x0068_08b0, 0x0048_3630],
        data: [];
    clear_data: 0x0061_cff0, [Word], floats: false,
        answers: [0x0061_a310, 0x0061_d140, 0x0068_0fe0, 0x0061_d230, 0x0061_d250, 0x005a_a0f0, 0x005a_a420, 0x005a_a1a0, 0x0061_d110],
        data: [];
    leave_topic: 0x0061_d140, [Word, Word], floats: false,
        answers: [0x0061_9c50, 0x0061_bdc0, 0x0061_9fe0],
        data: [];
    clear_topics: 0x0061_d250, [Word], floats: false,
        answers: [],
        data: [];
    init_item_0061d290: 0x0061_d290, [Word], floats: false,
        answers: [0x0048_4e60, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb, 0x0063_f7b0, 0x0090_5330, 0x0061_a310, 0x0061_9d00, 0x0061_e2b0, 0x00ec_623a, 0x0040_37d0, 0x0068_0a20, 0x0061_c360, 0x0061_7580, 0x00ec_408c],
        data: [];
    ranks_before: 0x0061_d710, [Word, Word], floats: false,
        answers: [0x00ec_43fb, 0x0061_a310, 0x0048_4020],
        data: [];
    owner_condition_answer: 0x0061_d820, [Word, Word, Small, Small], floats: false,
        answers: [0x0061_a310],
        data: [];
    detailed_string: 0x0061_d950, [Word, Word], floats: false,
        answers: [0x0061_a310, 0x00ec_623a, 0x0061_9d00, 0x0061_e780, 0x0040_6f60, 0x00ec_408c],
        data: [];
    load_flags: 0x0061_db30, [Word, Word], floats: false,
        answers: [0x0048_4da0],
        data: [];
    save_flags: 0x0061_db80, [Word, Word], floats: false,
        answers: [],
        data: [];
    load_0061dbd0: 0x0061_dbd0, [Word, Word], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x0068_0960, 0x0047_27f0, 0x0048_5d50, 0x0047_2890, 0x0061_e180, 0x0090_5820, 0x0041_3f40, 0x0061_cfd0, 0x0047_26f0, 0x0061_9820, 0x00ec_408c],
        data: [];
    copy_conditions: 0x0061_e0f0, [Word, Word], floats: false,
        answers: [0x0068_0a70, 0x0068_08b0],
        data: [];
    set_conversation: 0x0061_e180, [Word, Word], floats: false,
        answers: [0x0061_c210, 0x0061_d110],
        data: [];
    display_text: 0x0061_e2b0, [Word, Word, Small], floats: false,
        answers: [0x0040_37f0, 0x0061_e780, 0x0040_4820],
        data: [];
    copy_0061e330: 0x0061_e330, [Word, Word], floats: false,
        answers: [0x00ec_43fb, 0x0048_51b0, 0x0061_d250, 0x0090_5820, 0x0061_d230, 0x0061_e780, 0x0061_6ce0, 0x0061_74d0, 0x0061_cc60, 0x0061_cfd0, 0x0061_eb60, 0x005a_a420, 0x0061_e0f0, 0x0061_e180],
        data: [];
    may_say: 0x0061_e600, [Word, Word, Word, Word, Word], floats: false,
        answers: [0x0068_0c60],
        data: [];
    response_list: 0x0061_e780, [Word, Word], floats: false,
        answers: [0x0061_cb60, 0x0061_d230, 0x0048_4e60, 0x0047_39b0, 0x0047_23a0, 0x0047_2660, 0x0047_26b0, 0x0061_6ce0, 0x0061_7530, 0x0061_7580, 0x0061_cc60, 0x00ec_5ec0, 0x0047_2890, 0x0061_eb40, 0x0047_27f0, 0x0048_5d50, 0x0048_39c0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    result_script: 0x0061_eb60, [Word, Word], floats: false,
        answers: [0x005a_a0f0, 0x005a_a420, 0x0048_4490, 0x005a_a1a0, 0x0048_4e60, 0x0047_39b0, 0x0047_23a0, 0x0047_2660, 0x0047_26b0, 0x005e_28b0, 0x005e_2a20, 0x0090_5820, 0x00ec_5ec0, 0x0047_2890, 0x0040_37f0, 0x0040_3d30, 0x005a_ae70, 0x0050_0910, 0x0047_27f0, 0x0047_26f0, 0x005a_b400, 0x00ec_408c],
        data: [];
    run_result: 0x0061_f170, [Word, Word, Word], floats: false,
        answers: [0x0061_eb60, 0x0041_8830, 0x005a_c1e0, 0x0061_f220, 0x0093_5920],
        data: [];
    init_values: 0x0057_ef10, [Word], floats: false,
        answers: [0x0040_37f0, 0x0057_e9c0],
        data: [];
    load_0057ef80: 0x0057_ef80, [Word, Word], floats: true,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_7050, 0x0048_6620, 0x0048_61f0, 0x0057_f3a0, 0x0048_e3d0, 0x0047_27f0, 0x0040_37f0, 0x0047_26f0, 0x00ec_408c],
        data: [(0x0101_622c, 0x3e80_0000), (0x0101_6248, 0x3f00_0000), (0x0101_6410, 0x42c8_0000)];
    shader_data_swap: 0x0057_f3a0, [Word], floats: false,
        answers: [],
        data: [];
    init_item_0057f8b0: 0x0057_f8b0, [Word], floats: false,
        answers: [0x0048_4e60, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb, 0x0040_3ea0],
        data: [];
    save_0057fbf0: 0x0057_fbf0, [Word], floats: false,
        answers: [0x0048_55a0, 0x0048_7010, 0x0048_cee0, 0x0048_56f0, 0x0048_58f0, 0x0040_48e0, 0x0048_5910, 0x0048_5e00, 0x0057_f3a0, 0x0048_5990, 0x0048_5710, 0x0048_5680],
        data: [];
    copy_0057fde0: 0x0057_fde0, [Word, Word], floats: false,
        answers: [0x00ec_43fb, 0x0048_51b0, 0x0040_1460, 0x0057_fef0],
        data: [];
    compare_0057ff10: 0x0057_ff10, [Word, Word], floats: false,
        answers: [0x00ec_43fb, 0x0048_5270, 0x00ec_4835],
        data: [];
    alpha_fraction: 0x0058_0100, [Word], floats: true,
        answers: [],
        data: [(0x0101_7a40, 0x0000_0000), (0x0101_7a44, 0x4059_0000)];
    placeable_auto_water: 0x0058_0130, [Word], floats: false,
        answers: [0x004f_c1b0, 0x0048_4490, 0x0040_6d00, 0x00ec_408c],
        data: [];
    placeable_lod_water: 0x0058_0330, [Word], floats: false,
        answers: [0x004f_c1b0, 0x0048_4490, 0x0040_6d00, 0x00ec_408c],
        data: [];
    tes_object_weap_load: 0x0051_f630, [Object(0), Object(1)], floats: true,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_7050, 0x0048_92d0, 0x0048_a7b0, 0x0048_e3d0, 0x0047_a290, 0x0047_27f0, 0x0048_cd90, 0x0047_2840, 0x0047_81e0, 0x0048_61f0, 0x0040_3d30, 0x0052_0ff0, 0x0066_eba0, 0x0052_14d0, 0x0048_93e0, 0x0040_37f0, 0x0047_26f0, 0x0052_5a90, 0x00ec_408c],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_6248, 0x3f00_0000), (0x0101_e2bc, 0x3dcc_cccd)];
    fn_00523150: 0x0052_3150, [Object(0), Object(1)], floats: true,
        answers: [0x0052_5980, 0x005e_58f0, 0x0048_7f50, 0x00ec_43fb, 0x0052_5700, 0x008b_bc10, 0x0048_cee0, 0x004b_da70, 0x0052_4c40, 0x00a5_9400, 0x0063_3c90, 0x00c5_84a0, 0x0066_b0d0, 0x00a5_b950, 0x004b_6e90, 0x00b5_7e30, 0x00a5_a040, 0x00a5_9c60, 0x0045_cec0, 0x0083_ac30, 0x008b_0dd0, 0x0052_4b80, 0x0052_4be0, 0x0059_a030, 0x0098_07f0, 0x0049_94f0, 0x004b_1550, 0x0045_7990, 0x004b_54c0, 0x0052_4cf0, 0x00c5_5d50, 0x0052_5a90, 0x009a_8bf0, 0x009a_8600, 0x0067_6140, 0x0047_4a80, 0x00a2_55b0, 0x004b_cf60, 0x0052_5b20, 0x0093_44a0, 0x0047_6b70, 0x004e_44b0, 0x004e_4470, 0x009b_ca60, 0x009c_8b90, 0x009c_8c40, 0x004b_d8d0, 0x0057_1b50, 0x0064_6260, 0x0052_4db0],
        data: [(0x0101_2060, 0x0000_0000), (0x0101_2064, 0x0000_0000), (0x0101_2070, 0x0000_0000), (0x0101_2074, 0x3ff0_0000), (0x0101_6248, 0x3f00_0000), (0x0101_7a3c, 0x4580_0000), (0x0101_7b70, 0x0000_0000), (0x0101_7b74, 0x408f_4000), (0x0101_ff38, 0x3fc9_0fdb), (0x0101_ff50, 0x40c9_0fdb), (0x0102_3128, 0xa000_0000), (0x0102_312c, 0x3f91_df46), (0x0102_31a0, 0x4400_0000), (0x0102_caf8, 0xc0a0_0000), (0x0102_cafc, 0x42c0_0000)];
    fn_00590350: 0x0059_0350, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_e3d0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    bgs_message_load: 0x0059_0880, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_7050, 0x0047_27f0, 0x0059_0b60, 0x0040_37f0, 0x0059_11d0, 0x0068_0960, 0x0047_26f0, 0x00ec_408c],
        data: [];
    bgs_pickup_putdown_sounds_init_item: 0x0047_b6a0, [Object(0), Object(1)], floats: false,
        answers: [0x0048_4e60, 0x0048_5d50, 0x0048_39c0, 0x00ec_43fb, 0x0047_4cb0],
        data: [];
    fn_004fc540: 0x004f_c540, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_92d0, 0x0048_61f0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    bgs_static_collection_load: 0x004f_e390, [Object(0), Object(1)], floats: false,
        answers: [0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_92d0, 0x0048_a7b0, 0x0047_26f0, 0x00ec_408c],
        data: [];
    tes_ambush_package_data_copy: 0x0067_ae50, [Object(0), Object(1)], floats: false,
        answers: [0x00ec_43fb, 0x0067_0b30, 0x0067_f4d0],
        data: [];
    tes_dialogue_package_data_load_game: 0x0067_b7d0, [Object(0), Object(1)], floats: false,
        answers: [0x0086_4980, 0x0086_48a0, 0x0048_39c0, 0x00ec_43fb, 0x0067_fbe0],
        data: [];
    tes_eat_package_data_copy: 0x0067_ba40, [Object(0), Object(1)], floats: false,
        answers: [0x00ec_43fb, 0x0067_0b30, 0x0067_f4d0],
        data: [];
    tes_escort_package_data_copy: 0x0067_bd30, [Object(0), Object(1)], floats: false,
        answers: [0x00ec_43fb, 0x0067_0b30, 0x0067_f4d0],
        data: [];
    fn_004aabb0: 0x004a_abb0, [Object(0), Word], floats: false,
        answers: [0x004a_a3a0],
        data: [];
    fn_004d60c0: 0x004d_60c0, [], floats: false,
        answers: [],
        data: [];
    fn_004da3f0: 0x004d_a3f0, [Object(0)], floats: false,
        answers: [0x0085_79e0, 0x0040_1050],
        data: [];
    fn_004ee920: 0x004e_e920, [Object(0)], floats: false,
        answers: [0x004e_e360, 0x0063_3c90, 0x006e_5cc0, 0x0045_cec0],
        data: [];
    fn_004f9e30: 0x004f_9e30, [Object(0)], floats: false,
        answers: [0x0040_1030, 0x004f_9ec0, 0x0063_f7b0],
        data: [];
    fn_0050c6c0: 0x0050_c6c0, [Object(0)], floats: true,
        answers: [0x0050_f6f0, 0x0040_2d00, 0x0048_a3d0, 0x0040_2c20, 0x0047_a130, 0x0050_c990],
        data: [];
    fn_00511b20: 0x0051_1b20, [Object(0), Object(1)], floats: false,
        answers: [0x0047_2660, 0x0048_5110, 0x0047_26b0, 0x00ec_5ec0, 0x0047_2890, 0x0048_92d0, 0x0048_a7b0, 0x0047_27f0, 0x0047_26f0, 0x00ec_408c],
        data: [];
}
