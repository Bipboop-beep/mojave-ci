//! Havok callbacks with unused arguments, fixed answers and non-deleting destruction.
use super::{any_slot, object, Diff, Input, LOG, VT_FN};
use engine_core::{entry, Ptr};
use engine_typed::havok::{callbacks, HAVOK};

fn check_leaf(diff: Diff, arguments: usize) {
    diff.family(&HAVOK)
        .inputs(&[Input::Of(&[0, 0x53ac_21bf, u32::MAX])])
        .setup(move |_, c| {
            (0..arguments)
                .map(|i| c.word(0).rotate_left(i as u32))
                .collect()
        })
        .run()
        .assert_same();
}

fn check_cleanup(diff: Diff) {
    diff.family(&HAVOK)
        .inputs(&[Input::Of(&[0, 0x87ed_0631])])
        .setup(|e, c| {
            e.map(LOG, 0x1000);
            e.register(VT_FN, any_slot);
            vec![object(e, 8, &[], &[c.word(0)])]
        })
        .run()
        .assert_same();
}

#[test]
fn metadata_from_00c69220() {
    check_leaf(
        Diff::new(entry!(0x00c6_9220, callbacks::bhk_world_get_rtti(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00c6_b940, callbacks::bhk_ni_collision_object_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00c7_fa60, callbacks::bhk_stiff_spring_constraint_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00c8_7c80, callbacks::bhk_ref_object_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00c8_8370, callbacks::weapon_object_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00c8_8400, callbacks::bhk_limited_hinge_constraint_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00c8_a790, callbacks::bhk_binary_action_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00c9_03d0, callbacks::return_constant_00c903d0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00ca_34b0, callbacks::hk_packed_ni_tri_strips_data_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00ca_5300, callbacks::bhk_packed_ni_tri_strips_shape_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00ca_6600, callbacks::bhk_ni_tri_strips_shape_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00ca_9910, callbacks::bhk_malleable_constraint_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_8460, callbacks::bhk_orient_hinged_body_action_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_9250, callbacks::bhk_force_controller_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_9b50, callbacks::bhk_ball_and_socket_constraint_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_9c00, callbacks::bhk_ragdoll_constraint_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_a1c0, callbacks::bhk_ragdoll_template_data_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_af80, callbacks::bhk_ragdoll_template_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_b8a0, callbacks::hkp_unary_action_get_class_type() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_04c0, callbacks::hk_ostream_get_class_type() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_0770, callbacks::hk_array_stream_writer_get_class_type() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_1e30, callbacks::bhk_extra_data_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_2b30, callbacks::bhk_spring_action_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_32e0, callbacks::bhk_motor_action_get_rtti() -> u32)),
        0,
    );
}

#[test]
fn metadata_from_00cc3a20() {
    check_leaf(
        Diff::new(entry!(0x00cc_3a20, callbacks::bhk_dashpot_action_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_5ed0, callbacks::bhk_ragdoll_limits_constraint_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_74c0, callbacks::bhk_prismatic_constraint_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_7d70, callbacks::bhk_fixed_constraint_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_7d90, callbacks::bhk_generic_constraint_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_84f0, callbacks::bhk_hinge_limits_constraint_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_9db0, callbacks::bhk_mopp_bv_tree_shape_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_b130, callbacks::bhk_plane_shape_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_b150, callbacks::bhk_height_field_shape_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_b990, callbacks::bhk_extended_mesh_shape_data_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_bb30, callbacks::bhk_extended_mesh_shape_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cd_2890, callbacks::return_constant_00cd2890() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cd_4b50, callbacks::hk_matrix3_get_identity() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cf_41b0, callbacks::bhk_position_constraint_motor_get_rtti() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cf_4ef0, callbacks::hkp_binary_action_get_class_type() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cf_69b0, callbacks::return_constant_00cf69b0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(
            entry!(0x00cf_dad0, callbacks::hkp_simple_constraint_contact_mgr_get_class_type() -> u32),
        ),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d0_78d0, callbacks::hkp_simulation_island_get_class_type() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d1_0790, callbacks::return_constant_00d10790() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d1_07a0, callbacks::hkp_null_agent_get_null_agent() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(
            entry!(0x00d2_7560, callbacks::hk_buffered_stream_writer_get_class_type() -> u32),
        ),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d4_7f90, callbacks::return_constant_00d47f90() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d4_8360, callbacks::return_constant_00d48360() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d4_95f0, callbacks::return_constant_00d495f0() -> u32)),
        0,
    );
}

#[test]
fn metadata_from_00d9f6e0() {
    check_leaf(
        Diff::new(entry!(0x00d9_f6e0, callbacks::return_constant_00d9f6e0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(
            entry!(0x00d9_fc60, callbacks::hkp_default_toi_resource_mgr_get_class_type() -> u32),
        ),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00da_0910, callbacks::return_constant_00da0910() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00da_0950, callbacks::return_constant_00da0950() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00da_0b20, callbacks::return_constant_00da0b20() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00dc_0eb0, callbacks::hk_native_resource_get_name() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00dc_0fb0, callbacks::hk_version_util_get_current_version() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_b590, callbacks::return_constant_00dfb590() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_b8d0, callbacks::return_constant_00dfb8d0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_bb70, callbacks::return_constant_00dfbb70() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_bd30, callbacks::return_constant_00dfbd30() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_bf60, callbacks::return_constant_00dfbf60() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c070, callbacks::return_constant_00dfc070() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c140, callbacks::return_constant_00dfc140() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c290, callbacks::return_constant_00dfc290() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c2b0, callbacks::return_constant_00dfc2b0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c480, callbacks::return_constant_00dfc480() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c530, callbacks::return_constant_00dfc530() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c630, callbacks::return_constant_00dfc630() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c6d0, callbacks::return_constant_00dfc6d0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c740, callbacks::return_constant_00dfc740() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c910, callbacks::return_constant_00dfc910() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c9a0, callbacks::return_constant_00dfc9a0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ca30, callbacks::return_constant_00dfca30() -> u32)),
        0,
    );
}

#[test]
fn metadata_from_00dfcaa0() {
    check_leaf(
        Diff::new(entry!(0x00df_caa0, callbacks::return_constant_00dfcaa0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cb10, callbacks::return_constant_00dfcb10() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cc00, callbacks::return_constant_00dfcc00() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cc70, callbacks::return_constant_00dfcc70() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cce0, callbacks::return_constant_00dfcce0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cd50, callbacks::return_constant_00dfcd50() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cea0, callbacks::return_constant_00dfcea0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d120, callbacks::return_constant_00dfd120() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_db60, callbacks::return_constant_00dfdb60() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_db80, callbacks::return_constant_00dfdb80() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_de50, callbacks::return_constant_00dfde50() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_dfc0, callbacks::return_constant_00dfdfc0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_e350, callbacks::return_constant_00dfe350() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_e4a0, callbacks::return_constant_00dfe4a0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_e510, callbacks::return_constant_00dfe510() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_e6a0, callbacks::return_constant_00dfe6a0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_e710, callbacks::return_constant_00dfe710() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_eb00, callbacks::return_constant_00dfeb00() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_eb70, callbacks::return_constant_00dfeb70() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ebe0, callbacks::return_constant_00dfebe0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ec20, callbacks::return_constant_00dfec20() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ec80, callbacks::return_constant_00dfec80() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_eca0, callbacks::return_constant_00dfeca0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ece0, callbacks::return_constant_00dfece0() -> u32)),
        0,
    );
}

#[test]
fn metadata_from_00dfed20() {
    check_leaf(
        Diff::new(entry!(0x00df_ed20, callbacks::return_constant_00dfed20() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ee10, callbacks::return_constant_00dfee10() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_eeb0, callbacks::return_constant_00dfeeb0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_eef0, callbacks::return_constant_00dfeef0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ef40, callbacks::return_constant_00dfef40() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_f000, callbacks::return_constant_00dff000() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_f0e0, callbacks::return_constant_00dff0e0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_f430, callbacks::return_constant_00dff430() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_f5f0, callbacks::return_constant_00dff5f0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_f610, callbacks::return_constant_00dff610() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_f630, callbacks::return_constant_00dff630() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_faf0, callbacks::return_constant_00dffaf0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_fc90, callbacks::return_constant_00dffc90() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_fdb0, callbacks::return_constant_00dffdb0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_fe10, callbacks::return_constant_00dffe10() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_fe50, callbacks::return_constant_00dffe50() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_feb0, callbacks::return_constant_00dffeb0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_fef0, callbacks::return_constant_00dffef0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ff50, callbacks::return_constant_00dfff50() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_fff0, callbacks::return_constant_00dffff0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0150, callbacks::return_constant_00e00150() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0190, callbacks::return_constant_00e00190() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0320, callbacks::return_constant_00e00320() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0360, callbacks::return_constant_00e00360() -> u32)),
        0,
    );
}

#[test]
fn metadata_from_00e00480() {
    check_leaf(
        Diff::new(entry!(0x00e0_0480, callbacks::return_constant_00e00480() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_05a0, callbacks::return_constant_00e005a0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0780, callbacks::return_constant_00e00780() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_07e0, callbacks::return_constant_00e007e0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0820, callbacks::return_constant_00e00820() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0970, callbacks::return_constant_00e00970() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0a10, callbacks::return_constant_00e00a10() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0b30, callbacks::return_constant_00e00b30() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0d20, callbacks::return_constant_00e00d20() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0dc0, callbacks::return_constant_00e00dc0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0ed0, callbacks::return_constant_00e00ed0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_0f40, callbacks::return_constant_00e00f40() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_10b0, callbacks::return_constant_00e010b0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_1130, callbacks::return_constant_00e01130() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_1370, callbacks::return_constant_00e01370() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_13e0, callbacks::return_constant_00e013e0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_1440, callbacks::return_constant_00e01440() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_14c0, callbacks::hk_memory_mesh_shape_get_class_type() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_1540, callbacks::return_constant_00e01540() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_1580, callbacks::return_constant_00e01580() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_15c0, callbacks::return_constant_00e015c0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_1670, callbacks::return_constant_00e01670() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_16b0, callbacks::return_constant_00e016b0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_18f0, callbacks::return_constant_00e018f0() -> u32)),
        0,
    );
}

#[test]
fn metadata_from_00e01a00() {
    check_leaf(
        Diff::new(entry!(0x00e0_1a00, callbacks::return_constant_00e01a00() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_1a40, callbacks::return_constant_00e01a40() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_1b20, callbacks::return_constant_00e01b20() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_1f60, callbacks::return_constant_00e01f60() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_2370, callbacks::return_constant_00e02370() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_23b0, callbacks::return_constant_00e023b0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_2490, callbacks::return_constant_00e02490() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_24d0, callbacks::return_constant_00e024d0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_2510, callbacks::return_constant_00e02510() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_2550, callbacks::return_constant_00e02550() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_2590, callbacks::return_constant_00e02590() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_2640, callbacks::return_constant_00e02640() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_26f0, callbacks::return_constant_00e026f0() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_27a0, callbacks::return_constant_00e027a0() -> u32)),
        0,
    );
}

#[test]
fn constant_from_00c69230() {
    check_leaf(
        Diff::new(entry!(0x00c6_9230, callbacks::bhk_world_q_cinfo_size(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(
            entry!(0x00c9_0e30, callbacks::constant_00c90e30(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        ),
        10,
    );
    check_leaf(
        Diff::new(entry!(0x00c9_a420, callbacks::constant_00c9a420(u32, u32) -> bool)),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00c9_e1a0, callbacks::constant_00c9e1a0(Ptr, u32, u32) -> u32)),
        3,
    );
    check_leaf(
        Diff::new(
            entry!(0x00ca_3550, callbacks::hk_packed_ni_tri_strips_shape_get_type(Ptr) -> u32),
        ),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00ca_98f0, callbacks::constant_00ca98f0() -> u8)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_1570, callbacks::hk_stream_reader_set_mark(Ptr, u32) -> u32)),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_1580, callbacks::hk_stream_reader_rewind_to_mark(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_1590, callbacks::hk_stream_reader_seek(Ptr, u32, u32) -> u32)),
        3,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_15d0, callbacks::hk_stream_writer_seek(Ptr, u32, u32) -> u32)),
        3,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_c440, callbacks::constant_00cbc440(Ptr, u32, u32) -> u32)),
        3,
    );
    check_leaf(
        Diff::new(entry!(0x00cb_e230, callbacks::hkp_hinge_constraint_data_get_type(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(
            entry!(0x00cb_f270, callbacks::hk_memory_allocator_can_alloc_total(Ptr, u32) -> bool),
        ),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00cc_9dc0, callbacks::bhk_mopp_bv_tree_shape_q_cinfo_size() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(
            entry!(0x00cd_0730, callbacks::hk_free_list_memory_system_get_memory_snapshot(Ptr, u32) -> u32),
        ),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00cd_2930, callbacks::hkp_world_object_set_shape(Ptr, u32) -> u32)),
        2,
    );
    check_leaf(
        Diff::new(
            entry!(0x00cd_8050, callbacks::hkp_sphere_shape_get_num_collision_spheres_impl(Ptr) -> u32),
        ),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00cd_87f0, callbacks::constant_00cd87f0(Ptr, u32, u32) -> u32)),
        3,
    );
    check_leaf(
        Diff::new(
            entry!(0x00cd_f6b0, callbacks::hkp_malleable_constraint_data_get_type(Ptr) -> u32),
        ),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00cf_2460, callbacks::hkp_aabb_phantom_get_type(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d0_43d0, callbacks::constant_00d043d0(u32, u32, u32, u32) -> u32)),
        4,
    );
    check_leaf(
        Diff::new(entry!(0x00d0_43e0, callbacks::constant_00d043e0(u32, u32, u32, u32) -> u32)),
        4,
    );
    check_leaf(
        Diff::new(entry!(0x00d1_0ac0, callbacks::get_type(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(
            entry!(0x00d1_f1d0, callbacks::hkp_shape_container_get_collision_filter_info(Ptr, u32) -> u32),
        ),
        2,
    );
}

#[test]
fn constant_from_00d1f220() {
    check_leaf(
        Diff::new(entry!(0x00d1_f220, callbacks::hkp_simple_shape_phantom_get_type(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d2_2d60, callbacks::constant_00d22d60(Ptr, u32, u32) -> u32)),
        3,
    );
    check_leaf(
        Diff::new(entry!(0x00d2_6390, callbacks::constant_00d26390(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d2_6440, callbacks::constant_00d26440(Ptr, u32) -> u32)),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00d2_b8b0, callbacks::constant_00d2b8b0(Ptr, u32, u32, u32) -> u32)),
        4,
    );
    check_leaf(
        Diff::new(entry!(0x00d4_6c90, callbacks::returns_true_00d46c90(Ptr, u32) -> u32)),
        2,
    );
    check_leaf(
        Diff::new(
            entry!(0x00d4_dec0, callbacks::hkp_breakable_constraint_data_get_type(Ptr) -> u32),
        ),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d5_2fb0, callbacks::hkp_hinge_limits_data_get_type(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d5_3c90, callbacks::hkp_ball_socket_chain_data_get_type(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(
            entry!(0x00d5_4280, callbacks::hkp_ball_and_socket_constraint_data_get_type(Ptr) -> u32),
        ),
        1,
    );
    check_leaf(
        Diff::new(
            entry!(0x00d5_71b0, callbacks::hkp_cylinder_shape_get_num_collision_spheres_impl(Ptr) -> u32),
        ),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d5_84f0, callbacks::constant_00d584f0(Ptr, u32, u32) -> u32)),
        3,
    );
    check_leaf(
        Diff::new(entry!(0x00d5_e0d0, callbacks::constant_00d5e0d0(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d5_e0e0, callbacks::constant_00d5e0e0(Ptr, u32) -> u32)),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00d5_e880, callbacks::hk_solver_allocator_block_alloc(Ptr, u32) -> u32)),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00d8_47b0, callbacks::point_to_plane_get_type(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(
            entry!(0x00d9_27f0, callbacks::hkp_simple_contact_constraint_data_get_solver_results(Ptr, u32) -> u32),
        ),
        2,
    );
    check_leaf(
        Diff::new(
            entry!(0x00d9_2810, callbacks::hkp_simple_contact_constraint_data_get_type(Ptr) -> u32),
        ),
        1,
    );
    check_leaf(
        Diff::new(
            entry!(0x00d9_fb70, callbacks::hkp_default_toi_resource_mgr_resources_depleted(Ptr) -> u32),
        ),
        1,
    );
    check_leaf(
        Diff::new(
            entry!(0x00d9_fb80, callbacks::hkp_default_toi_resource_mgr_cannot_solve(Ptr, u32) -> u32),
        ),
        2,
    );
    check_leaf(
        Diff::new(
            entry!(0x00da_2b20, callbacks::hk_stack_tracer_get_stack_trace(Ptr, u32, u32) -> u32),
        ),
        3,
    );
    check_leaf(
        Diff::new(
            entry!(0x00db_a5b0, callbacks::hk_serialize_deprecated_save_xml_packfile(u32, u32, u32, u32, u32, u32) -> u32),
        ),
        6,
    );
    check_leaf(
        Diff::new(
            entry!(0x00db_a5c0, callbacks::hk_serialize_deprecated_is_loadable(u32, u32) -> u32),
        ),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00db_b120, callbacks::hk_data_world_native_new_class(Ptr, u32) -> u32)),
        2,
    );
}

#[test]
fn constant_from_00dbb130() {
    check_leaf(
        Diff::new(
            entry!(0x00db_b130, callbacks::hk_data_world_native_new_array(Ptr, u32, u32) -> u32),
        ),
        3,
    );
    check_leaf(
        Diff::new(entry!(0x00db_ba40, callbacks::constant_00dbba40(Ptr, u32) -> u64)),
        2,
    );
    check_leaf(
        Diff::new(
            entry!(0x00dc_eb80, callbacks::hkp_physics_system_with_contacts_clone(Ptr) -> u32),
        ),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_efc0, callbacks::pulley_get_type(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_4e50, callbacks::hk_object_resource_get_name() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(
            entry!(0x00e0_63d0, callbacks::hkp_constraint_chain_instance_action_clone(Ptr, u32, u32) -> Ptr),
        ),
        3,
    );
    check_leaf(
        Diff::new(entry!(0x00e0_9620, callbacks::constant_00e09620(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00e3_af30, callbacks::hkp_stiff_spring_chain_data_get_type(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00e3_b5b0, callbacks::hkp_rotational_constraint_data_get_type() -> u32)),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e3_b670, callbacks::powered_chain_get_type(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00e3_c9d0, callbacks::constant_00e3c9d0(Ptr, u32, u32) -> u32)),
        3,
    );
    check_leaf(
        Diff::new(entry!(0x00e3_ca00, callbacks::constant_00e3ca00(Ptr, u32) -> u32)),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00e4_9030, callbacks::constant_00e49030(Ptr) -> u32)),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00e6_0670, callbacks::constant_00e60670() -> u32)),
        0,
    );
}

#[test]
fn empty_from_00c6c760() {
    check_leaf(
        Diff::new(entry!(
            0x00c6_c760,
            callbacks::ignore_00c6c760(Ptr, u32, u32, u32)
        )),
        4,
    );
    check_leaf(
        Diff::new(entry!(
            0x00c9_e390,
            callbacks::hkp_phantom_callback_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)
        )),
        4,
    );
    check_leaf(
        Diff::new(entry!(
            0x00cb_bff0,
            callbacks::hk_memory_system_garbage_collect(Ptr)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00cd_3b00,
            callbacks::hkp_character_state_enter_state(Ptr, u32, u32, u32, u32)
        )),
        5,
    );
    check_leaf(
        Diff::new(entry!(
            0x00cd_3b10,
            callbacks::hkp_character_state_leave_state(Ptr, u32, u32, u32, u32)
        )),
        5,
    );
    check_leaf(
        Diff::new(entry!(
            0x00cf_2f90,
            callbacks::entity_added_callback(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00cf_2fa0,
            callbacks::entity_deleted_callback(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00cf_b060,
            callbacks::ignore_00cfb060(u32, u32, u32, u32, u32)
        )),
        5,
    );
    check_leaf(
        Diff::new(entry!(
            0x00cf_c580,
            callbacks::ignore_00cfc580(Ptr, u32, u32, u32, u32, u32)
        )),
        6,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d0_2200,
            callbacks::assert_there_is_no_collision_information_for_agent(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d0_2210,
            callbacks::assert_there_is_no_collision_information_for_entities(Ptr, u32, u32, u32)
        )),
        4,
    );
    check_leaf(
        Diff::new(entry!(0x00d0_5db0, callbacks::ignore_00d05db0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d0_5de0, callbacks::ignore_00d05de0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d0_7120, callbacks::ignore_00d07120(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d0_8370, callbacks::ignore_00d08370(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00d0_8380, callbacks::ignore_00d08380(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00d0_a2a0, callbacks::ignore_00d0a2a0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00d0_b520, callbacks::ignore_00d0b520(Ptr, u32))),
        2,
    );
    check_leaf(Diff::new(entry!(0x00d0_bc50, callbacks::hkp_continuous_simulation_assert_there_is_no_collision_information_for_entities(Ptr, u32, u32, u32))), 4);
    check_leaf(
        Diff::new(entry!(
            0x00d0_bcf0,
            callbacks::hkp_continuous_simulation_assert_there_is_no_collision_information_for_agent(
                Ptr, u32
            )
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00d1_0760, callbacks::ignore_00d10760())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d1_0770, callbacks::ignore_00d10770())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d1_0780, callbacks::ignore_00d10780())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d1_0ff0, callbacks::check_determinism(Ptr))),
        1,
    );
}

#[test]
fn empty_from_00d1dec0() {
    check_leaf(
        Diff::new(entry!(
            0x00d1_dec0,
            callbacks::hkp_keyframed_rigid_motion_set_mass(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_ded0,
            callbacks::hkp_keyframed_rigid_motion_set_mass_inv(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_dee0,
            callbacks::hkp_keyframed_rigid_motion_set_inertia_local(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_def0,
            callbacks::hkp_keyframed_rigid_motion_set_inertia_inv_local(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_df00,
            callbacks::hkp_keyframed_rigid_motion_apply_linear_impulse(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_df10,
            callbacks::hkp_keyframed_rigid_motion_apply_point_impulse(Ptr, u32, u32)
        )),
        3,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_df20,
            callbacks::hkp_keyframed_rigid_motion_apply_angular_impulse(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_df30,
            callbacks::hkp_keyframed_rigid_motion_apply_force(Ptr, u32, u32)
        )),
        3,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_df40,
            callbacks::hkp_keyframed_rigid_motion_apply_force_ov2(Ptr, u32, u32, u32)
        )),
        4,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_df50,
            callbacks::hkp_keyframed_rigid_motion_apply_torque(Ptr, u32, u32)
        )),
        3,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_df60,
            callbacks::hkp_keyframed_rigid_motion_set_step_position(Ptr, u32, u32)
        )),
        3,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_e130,
            callbacks::hkp_fixed_rigid_motion_set_step_position(Ptr, u32, u32)
        )),
        3,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_e140,
            callbacks::hkp_fixed_rigid_motion_set_linear_velocity(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d1_e150,
            callbacks::hkp_fixed_rigid_motion_set_angular_velocity(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00d1_f100, callbacks::ignore_00d1f100(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d1_f120, callbacks::ignore_00d1f120(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d1_f170, callbacks::ignore_00d1f170(u32, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00d1_fa10, callbacks::ignore_00d1fa10(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d2_13f0,
            callbacks::ignore_00d213f0(Ptr, u32, u32)
        )),
        3,
    );
    check_leaf(
        Diff::new(entry!(0x00d2_1400, callbacks::ignore_00d21400(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d2_1d00,
            callbacks::ignore_00d21d00(Ptr, u32, u32, u32, u32, u32, u32)
        )),
        7,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d2_2db0,
            callbacks::hk_display_capsule_get_wireframe_geometry(Ptr, u32, u32)
        )),
        3,
    );
    check_leaf(
        Diff::new(entry!(0x00d3_9090, callbacks::ignore_00d39090())),
        0,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d3_dd00,
            callbacks::ignore_00d3dd00(Ptr, u32, u32, u32, u32)
        )),
        5,
    );
}

#[test]
fn empty_from_00d3fde0() {
    check_leaf(
        Diff::new(entry!(0x00d3_fde0, callbacks::ignore_00d3fde0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d4_2700,
            callbacks::hkp_phantom_agent_process_collision(u32, u32, u32, u32, u32)
        )),
        5,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d4_2750,
            callbacks::hkp_phantom_agent_get_closest_points(u32, u32, u32, u32, u32)
        )),
        5,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d4_2760,
            callbacks::ignore_00d42760(u32, u32, u32, u32)
        )),
        4,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d4_2770,
            callbacks::hkp_phantom_agent_linear_cast(Ptr, u32, u32, u32, u32, u32)
        )),
        6,
    );
    check_leaf(
        Diff::new(entry!(0x00d4_2780, callbacks::ignore_00d42780())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d4_b150, callbacks::ignore_00d4b150())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d4_b290, callbacks::ignore_00d4b290())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d4_b2b0, callbacks::ignore_00d4b2b0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d4_b360, callbacks::ignore_00d4b360())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d4_b370, callbacks::ignore_00d4b370())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d4_bef0, callbacks::ignore_00d4bef0(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d5_8500,
            callbacks::hk_display_cylinder_get_wireframe_geometry(Ptr, u32, u32)
        )),
        3,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d5_e890,
            callbacks::hk_solver_allocator_block_free(Ptr, u32, u32)
        )),
        3,
    );
    check_leaf(
        Diff::new(entry!(
            0x00d5_fab0,
            callbacks::hk_free_list_allocator_reserve_pages_from_system_memory(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00d6_add0, callbacks::ignore_00d6add0(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00d8_7bd0, callbacks::ignore_00d87bd0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00d8_7be0, callbacks::ignore_00d87be0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00d8_8300, callbacks::shutdown_solver())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00d8_92d0, callbacks::hk_solve_upload())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00da_0600, callbacks::ignore_00da0600())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00da_0620, callbacks::ignore_00da0620())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00da_0640, callbacks::ignore_00da0640())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00da_0650, callbacks::ignore_00da0650())),
        0,
    );
}

#[test]
fn empty_from_00da0960() {
    check_leaf(
        Diff::new(entry!(
            0x00da_0960,
            callbacks::hkp_material_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_0980,
            callbacks::hkp_material_finish_loaded_object(u32, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_0990,
            callbacks::hk_range_real_attribute_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_09b0,
            callbacks::hk_range_int32_attribute_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_09d0,
            callbacks::hk_ui_attribute_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_09f0,
            callbacks::hk_gizmo_attribute_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_0a10,
            callbacks::hk_modeler_node_type_attribute_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_0a30,
            callbacks::hk_link_attribute_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_0a50,
            callbacks::hk_semantics_attribute_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_0a70,
            callbacks::hk_description_attribute_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_0a90,
            callbacks::hk_array_type_attribute_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_0ab0,
            callbacks::hk_data_object_type_attribute_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_0ad0,
            callbacks::hk_documentation_attribute_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00da_2da0, callbacks::ignore_00da2da0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(
            0x00da_be80,
            callbacks::hkp_gsk_base_agent_process_collision(Ptr, u32, u32, u32, u32)
        )),
        5,
    );
    check_leaf(
        Diff::new(entry!(0x00dc_cb20, callbacks::ignore_00dccb20(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00dc_cb40, callbacks::ignore_00dccb40(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00dc_ee70,
            callbacks::hk_load_velocity_accumulators(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00dd_4b00, callbacks::ignore_00dd4b00())),
        0,
    );
    check_leaf(
        Diff::new(entry!(
            0x00dd_51e0,
            callbacks::hkp_mopp_shape_mediator_set_splitting_plane_directions(Ptr, u32, u32)
        )),
        3,
    );
    check_leaf(
        Diff::new(entry!(
            0x00de_1d10,
            callbacks::hk_display_convex_build_geometry(Ptr)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8140, callbacks::ignore_00de8140(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8160, callbacks::ignore_00de8160(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8180, callbacks::ignore_00de8180(Ptr))),
        1,
    );
}

#[test]
fn empty_from_00de81c0() {
    check_leaf(
        Diff::new(entry!(0x00de_81c0, callbacks::ignore_00de81c0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_81e0, callbacks::ignore_00de81e0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8200, callbacks::ignore_00de8200(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8220, callbacks::ignore_00de8220(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8240, callbacks::ignore_00de8240(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8260, callbacks::ignore_00de8260(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8280, callbacks::ignore_00de8280(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_82a0, callbacks::ignore_00de82a0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_82c0, callbacks::ignore_00de82c0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_82e0, callbacks::ignore_00de82e0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8300, callbacks::ignore_00de8300(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8320, callbacks::ignore_00de8320(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8340, callbacks::ignore_00de8340(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8360, callbacks::ignore_00de8360(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8380, callbacks::ignore_00de8380(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_83a0, callbacks::ignore_00de83a0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_83c0, callbacks::ignore_00de83c0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_83e0, callbacks::ignore_00de83e0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8400, callbacks::ignore_00de8400(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8420, callbacks::ignore_00de8420(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8440, callbacks::ignore_00de8440(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8460, callbacks::ignore_00de8460(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8480, callbacks::ignore_00de8480(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_84a0, callbacks::ignore_00de84a0(Ptr))),
        1,
    );
}

#[test]
fn empty_from_00de84c0() {
    check_leaf(
        Diff::new(entry!(0x00de_84c0, callbacks::ignore_00de84c0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_84e0, callbacks::ignore_00de84e0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8500, callbacks::ignore_00de8500(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8520, callbacks::ignore_00de8520(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8540, callbacks::ignore_00de8540(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8590, callbacks::ignore_00de8590(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_85a0, callbacks::ignore_00de85a0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_85b0, callbacks::ignore_00de85b0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_85c0, callbacks::ignore_00de85c0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_85d0, callbacks::ignore_00de85d0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_85e0, callbacks::ignore_00de85e0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_85f0, callbacks::ignore_00de85f0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8600, callbacks::ignore_00de8600(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8610, callbacks::ignore_00de8610(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8620, callbacks::ignore_00de8620(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8630, callbacks::ignore_00de8630(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8640, callbacks::ignore_00de8640(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8650, callbacks::ignore_00de8650(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8660, callbacks::ignore_00de8660(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8670, callbacks::ignore_00de8670(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8680, callbacks::ignore_00de8680(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8690, callbacks::ignore_00de8690(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_86a0, callbacks::ignore_00de86a0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_86b0, callbacks::ignore_00de86b0(Ptr, u32))),
        2,
    );
}

#[test]
fn empty_from_00de86c0() {
    check_leaf(
        Diff::new(entry!(0x00de_86c0, callbacks::ignore_00de86c0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_86d0, callbacks::ignore_00de86d0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_86e0, callbacks::ignore_00de86e0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_86f0, callbacks::ignore_00de86f0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8700, callbacks::ignore_00de8700(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8710, callbacks::ignore_00de8710(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8720, callbacks::ignore_00de8720(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8730, callbacks::ignore_00de8730(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8740, callbacks::ignore_00de8740(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00de_8760, callbacks::ignore_00de8760(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_3160,
            callbacks::hk_kd_tree_builder_sparse_writer_flush(Ptr)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_64a0, callbacks::ignore_00df64a0(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_6540, callbacks::ignore_00df6540(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_b250,
            callbacks::hkp_vehicle_suspension_suspension_wheel_parameters_cleanup_loaded_object(
                u32
            )
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_b350,
            callbacks::hk_mesh_section_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_b370,
            callbacks::hk_mesh_section_cinfo_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_b4b0,
            callbacks::hka_key_frame_hierarchy_utility_control_data_finish_loaded_object(u32, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_b4c0,
            callbacks::hka_key_frame_hierarchy_utility_control_data_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_b4e0,
            callbacks::hka_key_frame_hierarchy_utility_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_b500,
            callbacks::hka_wavelet_compressed_animation_compression_params_cleanup_loaded_object(
                u32
            )
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_b520,
            callbacks::hka_wavelet_compressed_animation_quantization_format_finish_loaded_object(
                u32, u32
            )
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_b530,
            callbacks::hka_wavelet_compressed_animation_quantization_format_cleanup_loaded_object(
                u32
            )
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_b850, callbacks::ignore_00dfb850(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_b870, callbacks::ignore_00dfb870(u32))),
        1,
    );
}

#[test]
fn empty_from_00dfb910() {
    check_leaf(
        Diff::new(entry!(0x00df_b910, callbacks::ignore_00dfb910())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_b930, callbacks::ignore_00dfb930())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_b9c0, callbacks::ignore_00dfb9c0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_bab0, callbacks::ignore_00dfbab0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_bb00, callbacks::ignore_00dfbb00())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_bb10, callbacks::ignore_00dfbb10())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_bcb0, callbacks::ignore_00dfbcb0(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_bdb0, callbacks::ignore_00dfbdb0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_be80,
            callbacks::hkp_vehicle_friction_description_axis_description_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_bea0,
            callbacks::hkp_vehicle_friction_description_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_bec0,
            callbacks::hkp_vehicle_friction_status_axis_status_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_bee0,
            callbacks::hkp_vehicle_friction_status_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_bf00,
            callbacks::hkp_vehicle_friction_status_finish_loaded_object(u32, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_bf10,
            callbacks::hkp_vehicle_default_suspension_wheel_spring_suspension_cleanup_loaded_object(
                u32
            )
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c020, callbacks::ignore_00dfc020())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c0f0, callbacks::ignore_00dfc0f0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c210, callbacks::ignore_00dfc210(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c270, callbacks::ignore_00dfc270(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c3c0, callbacks::ignore_00dfc3c0(u32, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c3d0, callbacks::ignore_00dfc3d0(u32, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c430, callbacks::ignore_00dfc430(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c4c0, callbacks::ignore_00dfc4c0(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c4e0, callbacks::ignore_00dfc4e0(u32))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c570, callbacks::ignore_00dfc570())),
        0,
    );
}

#[test]
fn empty_from_00dfc580() {
    check_leaf(
        Diff::new(entry!(0x00df_c580, callbacks::ignore_00dfc580())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c5a0, callbacks::ignore_00dfc5a0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c5c0, callbacks::ignore_00dfc5c0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c5e0, callbacks::ignore_00dfc5e0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c640, callbacks::ignore_00dfc640())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c650, callbacks::ignore_00dfc650())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c670, callbacks::ignore_00dfc670())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c6b0, callbacks::ignore_00dfc6b0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c6e0, callbacks::ignore_00dfc6e0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c720, callbacks::ignore_00dfc720())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c750, callbacks::ignore_00dfc750())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c7d0, callbacks::ignore_00dfc7d0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c8b0, callbacks::ignore_00dfc8b0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c8f0, callbacks::ignore_00dfc8f0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c920, callbacks::ignore_00dfc920())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c960, callbacks::ignore_00dfc960())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c9b0, callbacks::ignore_00dfc9b0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_c9f0, callbacks::ignore_00dfc9f0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ca40, callbacks::ignore_00dfca40())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ca80, callbacks::ignore_00dfca80())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cab0, callbacks::ignore_00dfcab0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_caf0, callbacks::ignore_00dfcaf0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cb20, callbacks::ignore_00dfcb20())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cba0, callbacks::ignore_00dfcba0())),
        0,
    );
}

#[test]
fn empty_from_00dfcbe0() {
    check_leaf(
        Diff::new(entry!(0x00df_cbe0, callbacks::ignore_00dfcbe0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cc10, callbacks::ignore_00dfcc10())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cc50, callbacks::ignore_00dfcc50())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cc80, callbacks::ignore_00dfcc80())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ccc0, callbacks::ignore_00dfccc0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ccf0, callbacks::ignore_00dfccf0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cd30, callbacks::ignore_00dfcd30())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cd60, callbacks::ignore_00dfcd60())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cdc0, callbacks::ignore_00dfcdc0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ce40, callbacks::ignore_00dfce40())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ce80, callbacks::ignore_00dfce80())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ceb0, callbacks::ignore_00dfceb0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_ced0, callbacks::ignore_00dfced0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_cee0, callbacks::ignore_00dfcee0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d0b0, callbacks::ignore_00dfd0b0())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d1a0, callbacks::ignore_00dfd1a0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d220, callbacks::ignore_00dfd220(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d2b0, callbacks::ignore_00dfd2b0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d340, callbacks::ignore_00dfd340(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d350, callbacks::ignore_00dfd350(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d4d0, callbacks::ignore_00dfd4d0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d4f0, callbacks::ignore_00dfd4f0(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d510, callbacks::ignore_00dfd510(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d520, callbacks::ignore_00dfd520(Ptr, u32))),
        2,
    );
}

#[test]
fn empty_from_00dfd530() {
    check_leaf(
        Diff::new(entry!(0x00df_d530, callbacks::ignore_00dfd530(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d550, callbacks::ignore_00dfd550(Ptr))),
        1,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d660, callbacks::ignore_00dfd660(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00df_d960, callbacks::ignore_00dfd960(u32, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_ddb0,
            callbacks::hk_packfile_section_header_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_ddd0,
            callbacks::hk_packfile_header_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_ddf0,
            callbacks::hk_trace_stream_title_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_de60,
            callbacks::hk_swept_transform_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_de80,
            callbacks::hk_sphere_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_dea0,
            callbacks::hk_motion_state_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_df20,
            callbacks::hk_monitor_stream_frame_info_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_e080,
            callbacks::hk_geometry_triangle_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_e0b0,
            callbacks::hk_geometry_finish_loaded_object(u32, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_e0d0,
            callbacks::hk_custom_attributes_attribute_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_e0f0,
            callbacks::hk_custom_attributes_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_e110,
            callbacks::hk_contact_point_material_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_e130,
            callbacks::hk_contact_point_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_e150,
            callbacks::hk_color_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_e170,
            callbacks::hk_class_member_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_e190,
            callbacks::hk_class_enum_item_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_e1b0,
            callbacks::hk_class_enum_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_e1d0,
            callbacks::hk_class_cleanup_loaded_object(u32)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00df_e200,
            callbacks::hk_bit_field_finish_loaded_object(u32, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00e0_4e60,
            callbacks::hk_object_resource_get_imports_exports(Ptr, u32, u32)
        )),
        3,
    );
}

#[test]
fn empty_from_00e063c0() {
    check_leaf(
        Diff::new(entry!(
            0x00e0_63c0,
            callbacks::hkp_constraint_chain_instance_action_apply_action(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00e0_6480,
            callbacks::hkp_mopp_code_generator_validate_jump_commands(Ptr)
        )),
        1,
    );
    check_leaf(
        Diff::new(entry!(
            0x00e0_af40,
            callbacks::hk_display_sphere_get_wireframe_geometry(Ptr, u32, u32)
        )),
        3,
    );
    check_leaf(
        Diff::new(entry!(
            0x00e2_f270,
            callbacks::hka_animation_clear_all_cache_keys(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00e3_60e0, callbacks::ignore_00e360e0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00e3_c600,
            callbacks::hkp_multi_ray_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)
        )),
        4,
    );
    check_leaf(
        Diff::new(entry!(0x00e4_67c0, callbacks::ignore_00e467c0(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00e4_6e70, callbacks::ignore_00e46e70(Ptr, u32))),
        2,
    );
    check_leaf(
        Diff::new(entry!(
            0x00e4_a020,
            callbacks::hk_memory_mesh_shape_unlock_section(Ptr, u32)
        )),
        2,
    );
    check_leaf(
        Diff::new(entry!(0x00e5_2f10, callbacks::ignore_00e52f10())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e5_2f20, callbacks::ignore_00e52f20())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e5_2f30, callbacks::ignore_00e52f30())),
        0,
    );
    check_leaf(
        Diff::new(entry!(0x00e5_cee0, callbacks::ignore_00e5cee0())),
        0,
    );
}

#[test]
fn cleanup_from_00cf6980() {
    check_cleanup(Diff::new(
        entry!(0x00cf_6980, callbacks::cleanup_00cf6980(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d1_f150, callbacks::cleanup_00d1f150(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d4_8330, callbacks::cleanup_00d48330(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d4_9510, callbacks::cleanup_00d49510(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d4_9580, callbacks::cleanup_00d49580(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d4_b190, callbacks::cleanup_00d4b190(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d4_b1f0, callbacks::cleanup_00d4b1f0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d4_b250, callbacks::cleanup_00d4b250(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d4_b320, callbacks::cleanup_00d4b320(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d4_be50, callbacks::cleanup_00d4be50(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d4_beb0, callbacks::cleanup_00d4beb0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d4_bf30, callbacks::cleanup_00d4bf30(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d6_adf0, callbacks::cleanup_00d6adf0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00d6_aeb0, callbacks::cleanup_00d6aeb0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00da_0720, callbacks::cleanup_00da0720(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00da_0740, callbacks::cleanup_00da0740(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(entry!(
        0x00da_08a0,
        callbacks::hkp_keyframed_rigid_motion_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00da_08c0,
        callbacks::hkp_max_size_motion_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00da_0af0,
        callbacks::hkp_single_shape_container_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(
        entry!(0x00db_7c00, callbacks::cleanup_00db7c00(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00dc_ed30, callbacks::cleanup_00dced30(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_6460, callbacks::cleanup_00df6460(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(entry!(
        0x00df_b270,
        callbacks::hkp_mopp_bv_tree_shape_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_b3f0,
        callbacks::hk_memory_resource_handle_cleanup_loaded_object(Ptr)
    )));
}

#[test]
fn cleanup_from_00dfb450() {
    check_cleanup(Diff::new(entry!(
        0x00df_b450,
        callbacks::hk_memory_resource_container_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_b550,
        callbacks::hka_wavelet_compressed_animation_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(
        entry!(0x00df_b890, callbacks::cleanup_00dfb890(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_b9a0, callbacks::cleanup_00dfb9a0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_ba70, callbacks::cleanup_00dfba70(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_bb30, callbacks::cleanup_00dfbb30(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_bcd0, callbacks::cleanup_00dfbcd0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(entry!(
        0x00df_bf30,
        callbacks::hkp_vehicle_default_suspension_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(
        entry!(0x00df_c040, callbacks::cleanup_00dfc040(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_c110, callbacks::cleanup_00dfc110(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(entry!(
        0x00df_c230,
        callbacks::cleanup_00dfc230(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_c250,
        callbacks::cleanup_00dfc250(Ptr)
    )));
    check_cleanup(Diff::new(
        entry!(0x00df_c380, callbacks::cleanup_00dfc380(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_c450, callbacks::cleanup_00dfc450(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_c500, callbacks::cleanup_00dfc500(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(entry!(
        0x00df_c600,
        callbacks::cleanup_00dfc600(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_c690,
        callbacks::cleanup_00dfc690(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_c700,
        callbacks::cleanup_00dfc700(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_c790,
        callbacks::cleanup_00dfc790(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_c7f0,
        callbacks::cleanup_00dfc7f0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_c8d0,
        callbacks::cleanup_00dfc8d0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_c940,
        callbacks::cleanup_00dfc940(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_c9d0,
        callbacks::cleanup_00dfc9d0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_ca60,
        callbacks::cleanup_00dfca60(Ptr)
    )));
}

#[test]
fn cleanup_from_00dfcad0() {
    check_cleanup(Diff::new(entry!(
        0x00df_cad0,
        callbacks::cleanup_00dfcad0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_cb60,
        callbacks::cleanup_00dfcb60(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_cbc0,
        callbacks::cleanup_00dfcbc0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_cc30,
        callbacks::cleanup_00dfcc30(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_cca0,
        callbacks::cleanup_00dfcca0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_cd10,
        callbacks::cleanup_00dfcd10(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_ce00,
        callbacks::cleanup_00dfce00(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_ce60,
        callbacks::cleanup_00dfce60(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_cf00,
        callbacks::cleanup_00dfcf00(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_d0d0,
        callbacks::cleanup_00dfd0d0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_d1c0,
        callbacks::cleanup_00dfd1c0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_d240,
        callbacks::cleanup_00dfd240(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_d2e0,
        callbacks::cleanup_00dfd2e0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_d620,
        callbacks::cleanup_00dfd620(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_d7a0,
        callbacks::cleanup_00dfd7a0(Ptr)
    )));
    check_cleanup(Diff::new(
        entry!(0x00df_d940, callbacks::cleanup_00dfd940(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_da70, callbacks::cleanup_00dfda70(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_db00, callbacks::cleanup_00dfdb00(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_db20, callbacks::cleanup_00dfdb20(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(entry!(
        0x00df_de10,
        callbacks::hk_trace_stream_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_df50,
        callbacks::hk_monitor_stream_color_table_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_e270,
        callbacks::hka_ragdoll_instance_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_e2b0,
        callbacks::hka_skeleton_mapper_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_e320,
        callbacks::hka_interleaved_uncompressed_animation_cleanup_loaded_object(Ptr)
    )));
}

#[test]
fn cleanup_from_00dfe430() {
    check_cleanup(Diff::new(
        entry!(0x00df_e430, callbacks::cleanup_00dfe430(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_e470, callbacks::cleanup_00dfe470(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_e6e0, callbacks::cleanup_00dfe6e0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_e970, callbacks::cleanup_00dfe970(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_eaa0, callbacks::cleanup_00dfeaa0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_eb40, callbacks::cleanup_00dfeb40(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_ebb0, callbacks::cleanup_00dfebb0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_ebf0, callbacks::cleanup_00dfebf0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_ec30, callbacks::cleanup_00dfec30(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_ec50, callbacks::cleanup_00dfec50(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_ecb0, callbacks::cleanup_00dfecb0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_ecf0, callbacks::cleanup_00dfecf0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_ede0, callbacks::cleanup_00dfede0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_ee80, callbacks::cleanup_00dfee80(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_eec0, callbacks::cleanup_00dfeec0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_ef00, callbacks::cleanup_00dfef00(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_ef80, callbacks::cleanup_00dfef80(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_efd0, callbacks::cleanup_00dfefd0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(entry!(
        0x00df_f0b0,
        callbacks::cleanup_00dff0b0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_f120,
        callbacks::cleanup_00dff120(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_f190,
        callbacks::cleanup_00dff190(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_f1d0,
        callbacks::cleanup_00dff1d0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_f250,
        callbacks::cleanup_00dff250(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_f300,
        callbacks::cleanup_00dff300(Ptr)
    )));
}

#[test]
fn cleanup_from_00dff370() {
    check_cleanup(Diff::new(entry!(
        0x00df_f370,
        callbacks::cleanup_00dff370(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_f3c0,
        callbacks::cleanup_00dff3c0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_f4e0,
        callbacks::cleanup_00dff4e0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_f540,
        callbacks::cleanup_00dff540(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_f580,
        callbacks::cleanup_00dff580(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_f5a0,
        callbacks::cleanup_00dff5a0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_f5c0,
        callbacks::cleanup_00dff5c0(Ptr)
    )));
    check_cleanup(Diff::new(
        entry!(0x00df_f9e0, callbacks::cleanup_00dff9e0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_fa30, callbacks::cleanup_00dffa30(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_fba0, callbacks::cleanup_00dffba0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_fc10, callbacks::cleanup_00dffc10(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00df_fc60, callbacks::cleanup_00dffc60(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(entry!(
        0x00df_fd80,
        callbacks::hkp_velocity_constraint_motor_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_fdc0,
        callbacks::hkp_thin_box_motion_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_fe20,
        callbacks::hkp_spring_damper_constraint_motor_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_fe60,
        callbacks::hkp_sphere_motion_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_fec0,
        callbacks::hkp_position_constraint_motor_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_ff00,
        callbacks::hkp_point_to_path_constraint_data_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_ff60,
        callbacks::hkp_malleable_constraint_data_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00df_ffc0,
        callbacks::hkp_linear_parametric_curve_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_00a0,
        callbacks::cleanup_00e000a0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0100,
        callbacks::cleanup_00e00100(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0160,
        callbacks::cleanup_00e00160(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_01a0,
        callbacks::cleanup_00e001a0(Ptr)
    )));
}

#[test]
fn cleanup_from_00e00220() {
    check_cleanup(Diff::new(entry!(
        0x00e0_0220,
        callbacks::cleanup_00e00220(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_02d0,
        callbacks::cleanup_00e002d0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0330,
        callbacks::cleanup_00e00330(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0370,
        callbacks::cleanup_00e00370(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0430,
        callbacks::cleanup_00e00430(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0490,
        callbacks::cleanup_00e00490(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0550,
        callbacks::cleanup_00e00550(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_05b0,
        callbacks::cleanup_00e005b0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0670,
        callbacks::cleanup_00e00670(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0720,
        callbacks::cleanup_00e00720(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0790,
        callbacks::cleanup_00e00790(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_07f0,
        callbacks::cleanup_00e007f0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0930,
        callbacks::hkp_remove_terminals_mopp_modifier_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_09c0,
        callbacks::hkp_plane_shape_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0a20,
        callbacks::hkp_null_collision_filter_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0ae0,
        callbacks::hkp_multi_sphere_shape_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0b40,
        callbacks::hkp_group_filter_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0c70,
        callbacks::hkp_fast_mesh_shape_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0cf0,
        callbacks::hkp_default_convex_list_filter_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0d30,
        callbacks::hkp_cylinder_shape_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_0d90,
        callbacks::hkp_convex_vertices_connectivity_cleanup_loaded_object(Ptr)
    )));
    check_cleanup(Diff::new(
        entry!(0x00e0_0e70, callbacks::cleanup_00e00e70(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_0ee0, callbacks::cleanup_00e00ee0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_0f50, callbacks::cleanup_00e00f50(Ptr) -> u32),
    ));
}

#[test]
fn cleanup_from_00e01050() {
    check_cleanup(Diff::new(
        entry!(0x00e0_1050, callbacks::cleanup_00e01050(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_10c0, callbacks::cleanup_00e010c0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(entry!(
        0x00e0_11f0,
        callbacks::cleanup_00e011f0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_1320,
        callbacks::cleanup_00e01320(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_1380,
        callbacks::cleanup_00e01380(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_13f0,
        callbacks::cleanup_00e013f0(Ptr)
    )));
    check_cleanup(Diff::new(entry!(
        0x00e0_1450,
        callbacks::cleanup_00e01450(Ptr)
    )));
    check_cleanup(Diff::new(
        entry!(0x00e0_1510, callbacks::cleanup_00e01510(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_1550, callbacks::cleanup_00e01550(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_1590, callbacks::cleanup_00e01590(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_1640, callbacks::cleanup_00e01640(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_1680, callbacks::cleanup_00e01680(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_16c0, callbacks::cleanup_00e016c0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_18c0, callbacks::cleanup_00e018c0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_19d0, callbacks::cleanup_00e019d0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_1a10, callbacks::cleanup_00e01a10(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_1af0, callbacks::cleanup_00e01af0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_1cd0, callbacks::cleanup_00e01cd0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_1e00, callbacks::cleanup_00e01e00(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_1e40, callbacks::cleanup_00e01e40(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_1f30, callbacks::cleanup_00e01f30(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_20e0, callbacks::cleanup_00e020e0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_2120, callbacks::cleanup_00e02120(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_2260, callbacks::cleanup_00e02260(Ptr) -> u32),
    ));
}

#[test]
fn cleanup_from_00e02340() {
    check_cleanup(Diff::new(
        entry!(0x00e0_2340, callbacks::cleanup_00e02340(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_2380, callbacks::cleanup_00e02380(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_2460, callbacks::cleanup_00e02460(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_24a0, callbacks::cleanup_00e024a0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_24e0, callbacks::cleanup_00e024e0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_2520, callbacks::cleanup_00e02520(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_2560, callbacks::cleanup_00e02560(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_2610, callbacks::cleanup_00e02610(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_26c0, callbacks::cleanup_00e026c0(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_2720, callbacks::cleanup_00e02720(Ptr) -> u32),
    ));
    check_cleanup(Diff::new(
        entry!(0x00e0_2760, callbacks::cleanup_00e02760(Ptr) -> u32),
    ));
}
