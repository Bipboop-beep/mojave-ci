use super::check_destroy;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::forms::{destroy, FORMS};

#[test]
fn destroy_from_004012a0() {
    check_destroy(
        Diff::new(entry!(0x0040_12a0, destroy::destroy_004012a0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0040_12d0,
    );
    check_destroy(
        Diff::new(entry!(0x0044_9d10, destroy::destroy_00449d10(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0044_9c50,
    );
    check_destroy(
        Diff::new(entry!(0x0044_9e70, destroy::destroy_00449e70(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0044_9d60,
    );
    check_destroy(
        Diff::new(entry!(0x0044_9f20, destroy::destroy_00449f20(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0044_9ec0,
    );
    check_destroy(
        Diff::new(entry!(0x0045_df10, destroy::destroy_0045df10(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0051_0110,
    );
    check_destroy(
        Diff::new(entry!(0x0045_df40, destroy::destroy_0045df40(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005f_fb60,
    );
    check_destroy(
        Diff::new(entry!(0x0045_df70, destroy::destroy_0045df70(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0058_b7d0,
    );
    check_destroy(
        Diff::new(entry!(0x0046_01a0, destroy::destroy_004601a0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0047_09f0,
    );
    check_destroy(
        Diff::new(entry!(0x0047_4820, destroy::destroy_00474820(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0047_4760,
    );
    check_destroy(
        Diff::new(entry!(0x0047_4850, destroy::destroy_00474850(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0047_3f00,
    );
    check_destroy(
        Diff::new(entry!(0x0047_52e0, destroy::destroy_004752e0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0047_5310,
    );
    check_destroy(
        Diff::new(entry!(0x0047_53a0, destroy::destroy_004753a0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0047_5220,
    );
    check_destroy(Diff::new(entry!(0x0047_9160, destroy::bs_simple_array_ni_node_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0047_9140);
    check_destroy(Diff::new(entry!(0x0047_91c0, destroy::ni_t_map_tes_object_refr_p_unsigned_int_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0047_9260);
    check_destroy(Diff::new(entry!(0x0047_92f0, destroy::ni_t_map_base_tes_object_refr_p_unsigned_int_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0047_92c0);
    check_destroy(Diff::new(entry!(0x0048_a440, destroy::tes_model_texture_swap_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0048_a490);
    check_destroy(Diff::new(entry!(0x0048_b3b0, destroy::bs_map_int_tex_swap_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0048_b460);
    check_destroy(Diff::new(entry!(0x0048_b530, destroy::bs_map_base_int_tex_swap_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0048_b4c0);
    check_destroy(
        Diff::new(entry!(0x004a_4ba0, destroy::destroy_004a4ba0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004a_4bd0,
    );
    check_destroy(
        Diff::new(entry!(0x004a_a650, destroy::destroy_004aa650(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004a_a680,
    );
    check_destroy(
        Diff::new(entry!(0x004b_0160, destroy::destroy_004b0160(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004a_fc20,
    );
    check_destroy(
        Diff::new(entry!(0x004b_0190, destroy::destroy_004b0190(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004a_de20,
    );
    check_destroy(
        Diff::new(entry!(0x004b_0850, destroy::destroy_004b0850(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004b_07b0,
    );
    check_destroy(
        Diff::new(entry!(0x004b_08e0, destroy::destroy_004b08e0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004b_0cf0,
    );
}

#[test]
fn destroy_from_004b0f40() {
    check_destroy(
        Diff::new(entry!(0x004b_0f40, destroy::destroy_004b0f40(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004b_0de0,
    );
    check_destroy(Diff::new(entry!(0x004b_5160, destroy::bhk_serializable_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x00c8_77b0);
    check_destroy(Diff::new(entry!(0x004b_5230, destroy::bhk_mouse_spring_action_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x00c8_6cb0);
    check_destroy(
        Diff::new(entry!(0x004b_9900, destroy::destroy_004b9900(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0043_81b0,
    );
    check_destroy(Diff::new(entry!(0x004b_9980, destroy::ni_t_map_vertex_dist_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x004b_9cd0);
    check_destroy(Diff::new(entry!(0x004b_9db0, destroy::ni_t_map_base_vertex_dist_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x004b_9d30);
    check_destroy(
        Diff::new(
            entry!(0x004d_4e10, destroy::ni_tmap_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&FORMS),
        0x004d_4eb0,
    );
    check_destroy(
        Diff::new(
            entry!(0x004d_4f40, destroy::ni_tmap_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&FORMS),
        0x004d_4f10,
    );
    check_destroy(
        Diff::new(entry!(0x004d_5dd0, destroy::destroy_004d5dd0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004d_5c20,
    );
    check_destroy(
        Diff::new(entry!(0x004d_8fd0, destroy::destroy_004d8fd0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004d_9070,
    );
    check_destroy(
        Diff::new(entry!(0x004d_9130, destroy::destroy_004d9130(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004d_90d0,
    );
    check_destroy(
        Diff::new(entry!(0x004d_9160, destroy::destroy_004d9160(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004d_9190,
    );
    check_destroy(
        Diff::new(entry!(0x004d_91e0, destroy::destroy_004d91e0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004d_91b0,
    );
    check_destroy(Diff::new(entry!(0x004f_9240, destroy::bgs_addon_node_sound_handle_extra_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x004f_9270);
    check_destroy(Diff::new(entry!(0x004f_9480, destroy::bgs_constructible_object_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x004f_94b0);
    check_destroy(
        Diff::new(entry!(0x004f_9d60, destroy::destroy_004f9d60(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004f_9db0,
    );
    check_destroy(
        Diff::new(entry!(0x004f_9ec0, destroy::destroy_004f9ec0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004f_9ef0,
    );
    check_destroy(
        Diff::new(entry!(0x004f_c170, destroy::destroy_004fc170(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004f_bac0,
    );
    check_destroy(
        Diff::new(entry!(0x004f_c240, destroy::destroy_004fc240(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004f_c270,
    );
    check_destroy(
        Diff::new(entry!(0x004f_cf50, destroy::destroy_004fcf50(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004f_cf80,
    );
    check_destroy(
        Diff::new(entry!(0x004f_e2e0, destroy::destroy_004fe2e0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004f_e310,
    );
    check_destroy(
        Diff::new(entry!(0x004f_e6e0, destroy::destroy_004fe6e0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004f_e710,
    );
    check_destroy(
        Diff::new(entry!(0x004f_fb70, destroy::destroy_004ffb70(Ptr, u32) -> Ptr)).family(&FORMS),
        0x004f_fba0,
    );
    check_destroy(
        Diff::new(entry!(0x0050_10c0, destroy::destroy_005010c0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_10f0,
    );
}

#[test]
fn destroy_from_00502850() {
    check_destroy(
        Diff::new(entry!(0x0050_2850, destroy::destroy_00502850(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_2880,
    );
    check_destroy(
        Diff::new(entry!(0x0050_3d10, destroy::destroy_00503d10(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_3d40,
    );
    check_destroy(
        Diff::new(entry!(0x0050_4540, destroy::destroy_00504540(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_4570,
    );
    check_destroy(
        Diff::new(entry!(0x0050_5080, destroy::destroy_00505080(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_50b0,
    );
    check_destroy(
        Diff::new(entry!(0x0050_8dc0, destroy::destroy_00508dc0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_8510,
    );
    check_destroy(
        Diff::new(entry!(0x0050_8eb0, destroy::destroy_00508eb0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_8ee0,
    );
    check_destroy(
        Diff::new(entry!(0x0050_9c90, destroy::destroy_00509c90(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_9cc0,
    );
    check_destroy(
        Diff::new(entry!(0x0050_a670, destroy::destroy_0050a670(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_a6a0,
    );
    check_destroy(
        Diff::new(entry!(0x0050_a820, destroy::destroy_0050a820(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_a850,
    );
    check_destroy(
        Diff::new(entry!(0x0050_aea0, destroy::destroy_0050aea0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_aed0,
    );
    check_destroy(
        Diff::new(entry!(0x0050_b490, destroy::destroy_0050b490(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_b4c0,
    );
    check_destroy(
        Diff::new(entry!(0x0050_b980, destroy::destroy_0050b980(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_b9b0,
    );
    check_destroy(
        Diff::new(entry!(0x0050_c840, destroy::destroy_0050c840(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0050_c870,
    );
    check_destroy(
        Diff::new(entry!(0x0051_05f0, destroy::destroy_005105f0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0051_0640,
    );
    check_destroy(
        Diff::new(entry!(0x0051_19e0, destroy::destroy_005119e0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0051_1a10,
    );
    check_destroy(
        Diff::new(entry!(0x0051_1f30, destroy::destroy_00511f30(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0051_1f60,
    );
    check_destroy(
        Diff::new(entry!(0x0051_2ba0, destroy::destroy_00512ba0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0051_2bd0,
    );
    check_destroy(
        Diff::new(entry!(0x0051_46a0, destroy::destroy_005146a0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0051_46d0,
    );
    check_destroy(
        Diff::new(entry!(0x0051_5580, destroy::destroy_00515580(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0051_55b0,
    );
    check_destroy(
        Diff::new(entry!(0x0051_6210, destroy::destroy_00516210(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0051_6240,
    );
    check_destroy(
        Diff::new(entry!(0x0051_74d0, destroy::destroy_005174d0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0051_7500,
    );
    check_destroy(Diff::new(entry!(0x0051_9b50, destroy::ni_t_pointer_map_int_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0051_9bf0);
    check_destroy(Diff::new(entry!(0x0051_9c80, destroy::ni_t_map_base_ni_t_pointer_allocator_unsigned_int_int_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0051_9c50);
    check_destroy(
        Diff::new(entry!(0x0051_9e40, destroy::destroy_00519e40(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0051_9e70,
    );
}

#[test]
fn destroy_from_0051a810() {
    check_destroy(
        Diff::new(entry!(0x0051_a810, destroy::destroy_0051a810(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0051_a840,
    );
    check_destroy(
        Diff::new(entry!(0x0051_b1d0, destroy::destroy_0051b1d0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0051_b200,
    );
    check_destroy(Diff::new(entry!(0x0051_cfa0, destroy::ni_billboard_node_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0051_cfe0);
    check_destroy(Diff::new(entry!(0x0051_d160, destroy::bs_shader_texture_set_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0051_d1c0);
    check_destroy(Diff::new(entry!(0x0051_d220, destroy::bs_texture_set_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x004a_7090);
    check_destroy(
        Diff::new(entry!(0x0052_b380, destroy::destroy_0052b380(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0052_b3b0,
    );
    check_destroy(
        Diff::new(entry!(0x0052_baa0, destroy::destroy_0052baa0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0052_bbd0,
    );
    check_destroy(
        Diff::new(entry!(0x0054_0ce0, destroy::destroy_00540ce0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0054_0d10,
    );
    check_destroy(
        Diff::new(entry!(0x0057_ede0, destroy::destroy_0057ede0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0057_ee10,
    );
    check_destroy(
        Diff::new(entry!(0x0058_08b0, destroy::destroy_005808b0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0058_08e0,
    );
    check_destroy(
        Diff::new(entry!(0x0058_2e00, destroy::destroy_00582e00(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0058_2e30,
    );
    check_destroy(
        Diff::new(entry!(0x0058_9930, destroy::destroy_00589930(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0058_9960,
    );
    check_destroy(
        Diff::new(entry!(0x0058_b420, destroy::destroy_0058b420(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0058_b450,
    );
    check_destroy(
        Diff::new(entry!(0x0058_bc60, destroy::destroy_0058bc60(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0058_bc00,
    );
    check_destroy(
        Diff::new(entry!(0x0058_bc90, destroy::destroy_0058bc90(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0058_b830,
    );
    check_destroy(
        Diff::new(entry!(0x0058_dbe0, destroy::destroy_0058dbe0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0058_dc10,
    );
    check_destroy(Diff::new(entry!(0x0058_f850, destroy::bs_map_bgs_impact_data_p_bgs_impact_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0058_f900);
    check_destroy(Diff::new(entry!(0x0058_f9a0, destroy::bs_map_base_bgs_impact_data_p_bgs_impact_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0058_f960);
    check_destroy(
        Diff::new(entry!(0x0058_fa60, destroy::destroy_0058fa60(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0058_fa90,
    );
    check_destroy(
        Diff::new(entry!(0x0059_02a0, destroy::destroy_005902a0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0059_02d0,
    );
    check_destroy(
        Diff::new(entry!(0x0059_05e0, destroy::destroy_005905e0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0059_0610,
    );
    check_destroy(
        Diff::new(entry!(0x0059_2380, destroy::destroy_00592380(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0059_23c0,
    );
    check_destroy(
        Diff::new(entry!(0x0059_af90, destroy::destroy_0059af90(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0059_afc0,
    );
    check_destroy(
        Diff::new(entry!(0x0059_b910, destroy::destroy_0059b910(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0059_b940,
    );
}

#[test]
fn destroy_from_005a67b0() {
    check_destroy(
        Diff::new(entry!(0x005a_67b0, destroy::destroy_005a67b0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005a_67e0,
    );
    check_destroy(
        Diff::new(entry!(0x005e_2c70, destroy::destroy_005e2c70(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005e_2ca0,
    );
    check_destroy(
        Diff::new(entry!(0x005e_64e0, destroy::destroy_005e64e0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005e_6490,
    );
    check_destroy(Diff::new(entry!(0x005e_65d0, destroy::bgs_entry_point_function_data_activate_choice_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x005e_6600);
    check_destroy(Diff::new(entry!(0x005e_9fd0, destroy::bgs_entry_point_perk_entry_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x005e_a000);
    check_destroy(
        Diff::new(entry!(0x005e_ab80, destroy::destroy_005eab80(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005e_abb0,
    );
    check_destroy(Diff::new(entry!(0x005e_c110, destroy::bgs_quest_objective_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x005e_c140);
    check_destroy(
        Diff::new(entry!(0x005e_dac0, destroy::destroy_005edac0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005e_dc30,
    );
    check_destroy(Diff::new(entry!(0x005e_f560, destroy::bs_simple_array_char_const_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x005e_ee10);
    check_destroy(Diff::new(entry!(0x005e_f590, destroy::bs_simple_array_short_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x005e_ee60);
    check_destroy(Diff::new(entry!(0x005e_f5c0, destroy::bs_simple_array_foot_ik_leg_data_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x005e_eff0);
    check_destroy(Diff::new(entry!(0x005e_f5f0, destroy::bs_simple_array_look_ik_head_data_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x005e_f1d0);
    check_destroy(Diff::new(entry!(0x005e_f620, destroy::bs_simple_array_grab_ik_arm_data_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x005e_f3b0);
    check_destroy(
        Diff::new(entry!(0x005f_66e0, destroy::destroy_005f66e0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005f_6710,
    );
    check_destroy(
        Diff::new(entry!(0x005f_78b0, destroy::destroy_005f78b0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005f_77b0,
    );
    check_destroy(
        Diff::new(entry!(0x005f_c0f0, destroy::destroy_005fc0f0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005f_c120,
    );
    check_destroy(
        Diff::new(entry!(0x005f_c730, destroy::destroy_005fc730(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005f_c760,
    );
    check_destroy(
        Diff::new(entry!(0x005f_c8d0, destroy::destroy_005fc8d0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005f_c900,
    );
    check_destroy(
        Diff::new(entry!(0x005f_db60, destroy::destroy_005fdb60(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005f_db90,
    );
    check_destroy(
        Diff::new(entry!(0x005f_e130, destroy::destroy_005fe130(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005f_e180,
    );
    check_destroy(
        Diff::new(entry!(0x005f_ff90, destroy::destroy_005fff90(Ptr, u32) -> Ptr)).family(&FORMS),
        0x005f_ffc0,
    );
    check_destroy(
        Diff::new(entry!(0x0060_bc60, destroy::destroy_0060bc60(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0060_b9b0,
    );
    check_destroy(
        Diff::new(entry!(0x0060_bc90, destroy::destroy_0060bc90(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0060_13a0,
    );
    check_destroy(Diff::new(entry!(0x0060_bcc0, destroy::bs_simple_array_bgs_head_part_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0060_bac0);
}

#[test]
fn destroy_from_0060bcf0() {
    check_destroy(Diff::new(entry!(0x0060_bcf0, destroy::bs_scrap_array_bgs_head_part_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0060_bae0);
    check_destroy(
        Diff::new(entry!(0x0061_5480, destroy::destroy_00615480(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0061_54b0,
    );
    check_destroy(
        Diff::new(entry!(0x0061_7e50, destroy::destroy_00617e50(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0061_7f40,
    );
    check_destroy(
        Diff::new(entry!(0x0061_86a0, destroy::destroy_006186a0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0061_86d0,
    );
    check_destroy(
        Diff::new(entry!(0x0061_8890, destroy::destroy_00618890(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0061_88c0,
    );
    check_destroy(
        Diff::new(entry!(0x0061_97f0, destroy::destroy_006197f0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0061_8920,
    );
    check_destroy(
        Diff::new(entry!(0x0061_c0f0, destroy::destroy_0061c0f0(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0061_bf50,
    );
    check_destroy(
        Diff::new(entry!(0x0061_cb30, destroy::destroy_0061cb30(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0061_6dc0,
    );
    check_destroy(
        Diff::new(entry!(0x0061_ce10, destroy::destroy_0061ce10(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0061_ceb0,
    );
    check_destroy(
        Diff::new(entry!(0x0061_d110, destroy::destroy_0061d110(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0061_c190,
    );
    check_destroy(
        Diff::new(entry!(0x0067_0880, destroy::destroy_00670880(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0067_08b0,
    );
    check_destroy(
        Diff::new(entry!(0x0067_0b30, destroy::package_location_destructor(Ptr, u32) -> Ptr))
            .family(&FORMS),
        0x0067_f110,
    );
    check_destroy(
        Diff::new(entry!(0x0067_0b60, destroy::destroy_00670b60(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0047_97c0,
    );
    check_destroy(Diff::new(entry!(0x0067_ad90, destroy::tes_ambush_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0067_adc0);
    check_destroy(Diff::new(entry!(0x0067_b1e0, destroy::tes_dialogue_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0067_b280);
    check_destroy(Diff::new(entry!(0x0067_b980, destroy::tes_eat_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0067_b9b0);
    check_destroy(Diff::new(entry!(0x0067_bc30, destroy::tes_escort_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0067_bca0);
    check_destroy(Diff::new(entry!(0x0067_c010, destroy::tes_follow_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0067_c080);
    check_destroy(Diff::new(entry!(0x0067_c7a0, destroy::tes_use_item_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0067_c7d0);
    check_destroy(Diff::new(entry!(0x0067_cb40, destroy::tes_use_weapon_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS), 0x0067_ccd0);
    check_destroy(
        Diff::new(entry!(0x0067_d990, destroy::destroy_0067d990(Ptr, u32) -> Ptr)).family(&FORMS),
        0x0067_d9c0,
    );
}
