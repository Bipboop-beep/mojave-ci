use super::DestroyDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::forms::{destroy, FORMS};

#[test]
fn destroy_from_004012a0() {
    Diff::new(entry!(0x0040_12a0, destroy::scalar_deleting_destructor_1(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0040_12d0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9d10, destroy::scalar_deleting_destructor_5(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0044_9c50)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9e70, destroy::scalar_deleting_destructor_6(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0044_9d60)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9f20, destroy::scalar_deleting_destructor_7(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0044_9ec0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0045_df10, destroy::tes_object_list_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0051_0110)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0045_df40, destroy::tes_idle_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x005f_fb60)
    .run()
    .assert_same();
    Diff::new(entry!(0x0045_df70, destroy::bgs_camera_path_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0058_b7d0).run().assert_same();
    Diff::new(
        entry!(0x0046_01a0, destroy::tesdatahandler_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0047_09f0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_4820, destroy::run_scalar_deleting_destructor_1(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0047_4760)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_4850, destroy::run_scalar_deleting_destructor_2(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0047_3f00)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_52e0, destroy::run_scalar_deleting_destructor_3(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0047_5310)
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_53a0, destroy::bgsdestructibleobjectform_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0047_5220).run().assert_same();
    Diff::new(entry!(0x0047_9160, destroy::bs_simple_array_ni_node_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0047_9140).run().assert_same();
    Diff::new(entry!(0x0047_91c0, destroy::ni_t_map_tes_object_refr_p_unsigned_int_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0047_9260).run().assert_same();
    Diff::new(entry!(0x0047_92f0, destroy::ni_t_map_base_tes_object_refr_p_unsigned_int_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0047_92c0).run().assert_same();
    Diff::new(entry!(0x0048_a440, destroy::tes_model_texture_swap_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0048_a490).run().assert_same();
    Diff::new(entry!(0x0048_b3b0, destroy::bs_map_int_tex_swap_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0048_b460).run().assert_same();
    Diff::new(entry!(0x0048_b530, destroy::bs_map_base_int_tex_swap_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0048_b4c0).run().assert_same();
    Diff::new(entry!(0x004a_4ba0, destroy::scalar_deleting_destructor_10(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004a_4bd0)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_a650, destroy::scalar_deleting_destructor_11(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004a_a680)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_0160, destroy::scalar_deleting_destructor_12(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004a_fc20)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_0190, destroy::scalar_deleting_destructor_13(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004a_de20)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_0850, destroy::scalar_deleting_destructor_14(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004b_07b0)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_08e0, destroy::scalar_deleting_destructor_15(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004b_0cf0)
        .run()
        .assert_same();
}

#[test]
fn destroy_from_004b0f40() {
    Diff::new(entry!(0x004b_0f40, destroy::scalar_deleting_destructor_16(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004b_0de0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004b_5160, destroy::bhk_serializable_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x00c8_77b0)
    .run()
    .assert_same();
    Diff::new(entry!(0x004b_5230, destroy::bhk_mouse_spring_action_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x00c8_6cb0).run().assert_same();
    Diff::new(entry!(0x004b_9900, destroy::globalfunc_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0043_81b0)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_9980, destroy::ni_t_map_vertex_dist_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x004b_9cd0).run().assert_same();
    Diff::new(entry!(0x004b_9db0, destroy::ni_t_map_base_vertex_dist_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x004b_9d30).run().assert_same();
    Diff::new(entry!(0x004d_4e10, destroy::ni_tmap_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004d_4eb0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004d_4f40, destroy::ni_tmap_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x004d_4f10)
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_5dd0, destroy::miscstats_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004d_5c20)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_8fd0, destroy::scalar_deleting_destructor_17(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004d_9070)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_9130, destroy::scalar_deleting_destructor_18(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004d_90d0)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_9160, destroy::scalar_deleting_destructor_19(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004d_9190)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_91e0, destroy::scalar_deleting_destructor_20(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004d_91b0)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_9240, destroy::bgs_addon_node_sound_handle_extra_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x004f_9270).run().assert_same();
    Diff::new(entry!(0x004f_9480, destroy::bgs_constructible_object_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x004f_94b0).run().assert_same();
    Diff::new(entry!(0x004f_9d60, destroy::scalar_deleting_destructor_21(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004f_9db0)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_9ec0, destroy::scalar_deleting_destructor_22(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004f_9ef0)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_c170, destroy::scalar_deleting_destructor_23(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004f_bac0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004f_c240, destroy::bgsplaceablewater_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x004f_c270)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x004f_cf50, destroy::bgsprojectile_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x004f_cf80)
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_e2e0, destroy::scalar_deleting_destructor_24(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004f_e310)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_e6e0, destroy::scalar_deleting_destructor_25(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004f_e710)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_fb70, destroy::scalar_deleting_destructor_26(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x004f_fba0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0050_10c0, destroy::bgsterminal_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0050_10f0)
    .run()
    .assert_same();
}

#[test]
fn destroy_from_00502850() {
    Diff::new(entry!(0x0050_2850, destroy::tes_ammo_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0050_2880)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_3d10, destroy::scalar_deleting_destructor_27(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0050_3d40)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0050_4540, destroy::tescasinochips_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0050_4570)
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_5080, destroy::scalar_deleting_destructor_28(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0050_50b0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8dc0, destroy::scalar_deleting_destructor_29(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0050_8510)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8eb0, destroy::scalar_deleting_destructor_30(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0050_8ee0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9c90, destroy::scalar_deleting_destructor_31(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0050_9cc0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_a670, destroy::scalar_deleting_destructor_32(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0050_a6a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_a820, destroy::scalar_deleting_destructor_33(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0050_a850)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_aea0, destroy::scalar_deleting_destructor_34(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0050_aed0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_b490, destroy::scalar_deleting_destructor_35(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0050_b4c0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_b980, destroy::scalar_deleting_destructor_36(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0050_b9b0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_c840, destroy::scalar_deleting_destructor_37(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0050_c870)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_05f0, destroy::scalar_deleting_destructor_38(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0051_0640)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_19e0, destroy::scalar_deleting_destructor_39(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0051_1a10)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_1f30, destroy::scalar_deleting_destructor_40(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0051_1f60)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_2ba0, destroy::scalar_deleting_destructor_41(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0051_2bd0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_46a0, destroy::scalar_deleting_destructor_42(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0051_46d0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_5580, destroy::run_scalar_deleting_destructor_4(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0051_55b0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0051_6210, destroy::tesobjectcont_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0051_6240)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_74d0, destroy::scalar_deleting_destructor_43(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0051_7500)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_9b50, destroy::ni_t_pointer_map_int_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0051_9bf0).run().assert_same();
    Diff::new(entry!(0x0051_9c80, destroy::ni_t_map_base_ni_t_pointer_allocator_unsigned_int_int_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0051_9c50).run().assert_same();
    Diff::new(entry!(0x0051_9e40, destroy::scalar_deleting_destructor_44(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0051_9e70)
        .run()
        .assert_same();
}

#[test]
fn destroy_from_0051a810() {
    Diff::new(entry!(0x0051_a810, destroy::scalar_deleting_destructor_45(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0051_a840)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_b1d0, destroy::scalar_deleting_destructor_46(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0051_b200)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0051_cfa0, destroy::ni_billboard_node_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0051_cfe0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_d160, destroy::bs_shader_texture_set_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0051_d1c0).run().assert_same();
    Diff::new(
        entry!(0x0051_d220, destroy::bs_texture_set_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x004a_7090)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0052_b380, destroy::tesimagespace_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0052_b3b0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_baa0, destroy::tesimagespacemodifier_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0052_bbd0).run().assert_same();
    Diff::new(
        entry!(0x0054_0ce0, destroy::teslandtexture_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0054_0d10)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0057_ede0, destroy::teswaterform_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0057_ee10)
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_08b0, destroy::scalar_deleting_destructor_47(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0058_08e0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_2e00, destroy::scalar_deleting_destructor_48(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0058_2e30)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_9930, destroy::scalar_deleting_destructor_49(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0058_9960)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b420, destroy::scalar_deleting_destructor_50(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0058_b450)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_bc60, destroy::scalar_deleting_destructor_51(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0058_bc00)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_bc90, destroy::scalar_deleting_destructor_52(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0058_b830)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_dbe0, destroy::scalar_deleting_destructor_53(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0058_dc10)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_f850, destroy::bs_map_bgs_impact_data_p_bgs_impact_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0058_f900).run().assert_same();
    Diff::new(entry!(0x0058_f9a0, destroy::bs_map_base_bgs_impact_data_p_bgs_impact_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0058_f960).run().assert_same();
    Diff::new(
        entry!(0x0058_fa60, destroy::bgslistform_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0058_fa90)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0059_02a0, destroy::bgsmenuicon_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0059_02d0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0059_05e0, destroy::scalar_deleting_destructor_54(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0059_0610)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0059_2380, destroy::bgstextureset_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0059_23c0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0059_af90, destroy::tescaravan_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0059_afc0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_b910, destroy::scalar_deleting_destructor_55(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0059_b940)
        .run()
        .assert_same();
}

#[test]
fn destroy_from_005a67b0() {
    Diff::new(
        entry!(0x005a_67b0, destroy::tesloadscreen_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x005a_67e0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_2c70, destroy::tessound_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x005e_2ca0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_64e0, destroy::bgsentrypointfunction_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x005e_6490).run().assert_same();
    Diff::new(entry!(0x005e_65d0, destroy::bgs_entry_point_function_data_activate_choice_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x005e_6600).run().assert_same();
    Diff::new(entry!(0x005e_9fd0, destroy::bgs_entry_point_perk_entry_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x005e_a000).run().assert_same();
    Diff::new(entry!(0x005e_ab80, destroy::bgsperk_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x005e_abb0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_c110, destroy::bgs_quest_objective_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x005e_c140).run().assert_same();
    Diff::new(entry!(0x005e_dac0, destroy::scalar_deleting_destructor_56(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x005e_dc30)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_f560, destroy::bs_simple_array_char_const_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x005e_ee10).run().assert_same();
    Diff::new(entry!(0x005e_f590, destroy::bs_simple_array_short_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x005e_ee60).run().assert_same();
    Diff::new(entry!(0x005e_f5c0, destroy::bs_simple_array_foot_ik_leg_data_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x005e_eff0).run().assert_same();
    Diff::new(entry!(0x005e_f5f0, destroy::bs_simple_array_look_ik_head_data_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x005e_f1d0).run().assert_same();
    Diff::new(entry!(0x005e_f620, destroy::bs_simple_array_grab_ik_arm_data_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x005e_f3b0).run().assert_same();
    Diff::new(entry!(0x005f_66e0, destroy::scalar_deleting_destructor_57(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x005f_6710)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005f_78b0, destroy::tescreature_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x005f_77b0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_c0f0, destroy::teseyes_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x005f_c120)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_c730, destroy::scalar_deleting_destructor_58(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x005f_c760)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_c8d0, destroy::scalar_deleting_destructor_59(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x005f_c900)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_db60, destroy::scalar_deleting_destructor_60(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x005f_db90)
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_e130, destroy::scalar_deleting_destructor_61(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x005f_e180)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005f_ff90, destroy::idle_anim_root_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x005f_ffc0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_bc60, destroy::tesnpc_scalar_deleting_destructor_1(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0060_b9b0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_bc90, destroy::tesnpc_scalar_deleting_destructor_2(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0060_13a0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_bcc0, destroy::bs_simple_array_bgs_head_part_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0060_bac0).run().assert_same();
}

#[test]
fn destroy_from_0060bcf0() {
    Diff::new(entry!(0x0060_bcf0, destroy::bs_scrap_array_bgs_head_part_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0060_bae0).run().assert_same();
    Diff::new(
        entry!(0x0061_5480, destroy::tes_reputation_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0061_54b0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0061_7e50, destroy::scalar_deleting_destructor_62(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0061_7f40)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_86a0, destroy::run_scalar_deleting_destructor_5(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0061_86d0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_8890, destroy::run_scalar_deleting_destructor_6(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0061_88c0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_97f0, destroy::testopic_scalar_deleting_destructor_1(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0061_8920)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_c0f0, destroy::testopic_scalar_deleting_destructor_2(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0061_bf50)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0061_cb30, destroy::testopicinfo_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0061_6dc0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0061_ce10, destroy::testopicinfo_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0061_ceb0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0061_d110, destroy::testopicinfo_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_destroy(0x0061_c190)
    .run()
    .assert_same();
    Diff::new(entry!(0x0067_0880, destroy::run_scalar_deleting_destructor_7(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0067_08b0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_0b30, destroy::package_location_destructor(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0067_f110)
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_0b60, destroy::scalar_deleting_destructor_63(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_destroy(0x0047_97c0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_ad90, destroy::tes_ambush_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0067_adc0).run().assert_same();
    Diff::new(entry!(0x0067_b1e0, destroy::tes_dialogue_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0067_b280).run().assert_same();
    Diff::new(entry!(0x0067_b980, destroy::tes_eat_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0067_b9b0).run().assert_same();
    Diff::new(entry!(0x0067_bc30, destroy::tes_escort_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0067_bca0).run().assert_same();
    Diff::new(entry!(0x0067_c010, destroy::tes_follow_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0067_c080).run().assert_same();
    Diff::new(entry!(0x0067_c7a0, destroy::tes_use_item_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0067_c7d0).run().assert_same();
    Diff::new(entry!(0x0067_cb40, destroy::tes_use_weapon_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0067_ccd0).run().assert_same();
    Diff::new(entry!(0x0067_d990, destroy::packagedatauseweapon_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_destroy(0x0067_d9c0).run().assert_same();
}
