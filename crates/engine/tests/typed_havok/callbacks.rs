//! Havok callbacks with unused arguments, fixed answers and non-deleting destruction.
use super::{any_slot, object, Diff, Input, LOG, VT_FN};
use engine_core::{entry, Ptr};
use engine_typed::havok::{callbacks, HAVOK};

trait CallbackDiff {
    fn with_leaf(self, arguments: usize) -> Self;
    fn with_cleanup(self) -> Self;
}

impl CallbackDiff for Diff {
    fn with_leaf(self, arguments: usize) -> Self {
        self.family(&HAVOK)
            .inputs(&[Input::Of(&[0, 0x53ac_21bf, u32::MAX])])
            .setup(move |_, c| {
                (0..arguments)
                    .map(|i| c.word(0).rotate_left(i as u32))
                    .collect()
            })
    }

    fn with_cleanup(self) -> Self {
        self.family(&HAVOK)
            .inputs(&[Input::Of(&[0, 0x87ed_0631])])
            .setup(|e, c| {
                e.map(LOG, 0x1000);
                e.register(VT_FN, any_slot);
                vec![object(e, 8, &[], &[c.word(0)])]
            })
    }
}

#[test]
fn metadata_from_00c69220() {
    Diff::new(entry!(0x00c6_9220, callbacks::bhk_world_get_rtti(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_b940, callbacks::bhk_ni_collision_object_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c7_fa60, callbacks::bhk_stiff_spring_constraint_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_7c80, callbacks::bhk_ref_object_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_8370, callbacks::weapon_object_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_8400, callbacks::bhk_limited_hinge_constraint_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_a790, callbacks::bhk_binary_action_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_03d0, callbacks::hkreferencedobject_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_34b0, callbacks::hk_packed_ni_tri_strips_data_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_5300, callbacks::bhk_packed_ni_tri_strips_shape_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_6600, callbacks::bhk_ni_tri_strips_shape_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_9910, callbacks::bhk_malleable_constraint_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_8460, callbacks::bhk_orient_hinged_body_action_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_9250, callbacks::bhk_force_controller_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_9b50, callbacks::bhk_ball_and_socket_constraint_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_9c00, callbacks::bhk_ragdoll_constraint_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_a1c0, callbacks::bhk_ragdoll_template_data_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_af80, callbacks::bhk_ragdoll_template_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_b8a0, callbacks::hkp_unary_action_get_class_type() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_04c0, callbacks::hk_ostream_get_class_type() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_0770, callbacks::hk_array_stream_writer_get_class_type() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_1e30, callbacks::bhk_extra_data_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_2b30, callbacks::bhk_spring_action_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_32e0, callbacks::bhk_motor_action_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
}

#[test]
fn metadata_from_00cc3a20() {
    Diff::new(entry!(0x00cc_3a20, callbacks::bhk_dashpot_action_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_5ed0, callbacks::bhk_ragdoll_limits_constraint_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_74c0, callbacks::bhk_prismatic_constraint_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_7d70, callbacks::bhk_fixed_constraint_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_7d90, callbacks::bhk_generic_constraint_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_84f0, callbacks::bhk_hinge_limits_constraint_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_9db0, callbacks::bhk_mopp_bv_tree_shape_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_b130, callbacks::bhk_plane_shape_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_b150, callbacks::bhk_height_field_shape_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_b990, callbacks::bhk_extended_mesh_shape_data_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_bb30, callbacks::bhk_extended_mesh_shape_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_2890, callbacks::get_metadata_1() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_4b50, callbacks::hk_matrix3_get_identity() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_41b0, callbacks::bhk_position_constraint_motor_get_rtti() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_4ef0, callbacks::hkp_binary_action_get_class_type() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_69b0, callbacks::hk_referenced_object_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cf_dad0, callbacks::hkp_simple_constraint_contact_mgr_get_class_type() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_78d0, callbacks::hkp_simulation_island_get_class_type() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_0790, callbacks::get_metadata_2() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_07a0, callbacks::hkp_null_agent_get_null_agent() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_7560, callbacks::hk_buffered_stream_writer_get_class_type() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_7f90, callbacks::get_metadata_3() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_8360, callbacks::hkp_physics_data_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_95f0, callbacks::hkp_storage_sampled_height_field_shape_get_metadata() -> u32)).with_leaf(0).run().assert_same();
}

#[test]
fn metadata_from_00d9f6e0() {
    Diff::new(entry!(0x00d9_f6e0, callbacks::hkp_simulation_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_fc60, callbacks::hkp_default_toi_resource_mgr_get_class_type() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_0910, callbacks::hkp_keyframed_rigid_motion_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_0950, callbacks::hkp_max_size_motion_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_0b20, callbacks::hkp_single_shape_container_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_0eb0, callbacks::hk_native_resource_get_name() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_0fb0, callbacks::hk_version_util_get_current_version() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_b590, callbacks::hka_wavelet_compressed_animation_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_b8d0, callbacks::hka_spline_compressed_animation_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_bb70, callbacks::hka_delta_compressed_animation_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_bd30, callbacks::hkp_vehicle_linear_cast_wheel_collide_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_bf60, callbacks::hkp_vehicle_default_suspension_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c070, callbacks::hkp_vehicle_default_brake_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c140, callbacks::hkp_vehicle_data_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c290, callbacks::hkp_tyremarks_wheel_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c2b0, callbacks::hkp_tyremarks_info_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_c480, callbacks::hkp_serialized_display_rb_transforms_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_c530, callbacks::hkp_powered_chain_mapper_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c630, callbacks::hkp_mopp_code_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c6d0, callbacks::hkp_wheel_constraint_data_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_c740, callbacks::hkp_stiff_spring_constraint_data_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_c910, callbacks::hkp_rotational_constraint_data_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c9a0, callbacks::hkp_ragdoll_limits_data_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ca30, callbacks::hkp_ragdoll_constraint_data_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
}

#[test]
fn metadata_from_00dfcaa0() {
    Diff::new(entry!(0x00df_caa0, callbacks::hkp_pulley_constraint_data_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cb10, callbacks::hkp_prismatic_constraint_data_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_cc00, callbacks::hkp_point_to_plane_constraint_data_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_cc70, callbacks::hkp_limited_hinge_constraint_data_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_cce0, callbacks::hkp_hinge_limits_data_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cd50, callbacks::hkp_hinge_constraint_data_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_cea0, callbacks::hkp_ball_and_socket_constraint_data_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_d120, callbacks::hkp_multi_ray_shape_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_db60, callbacks::hkx_sparsely_animated_enum_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_db80, callbacks::hkx_enum_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_de50, callbacks::hk_trace_stream_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_dfc0, callbacks::hk_monitor_stream_color_table_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_e350, callbacks::hka_interleaved_uncompressed_animation_get_metadata() -> u32)).with_leaf(0).run().assert_same();
    Diff::new(
        entry!(0x00df_e4a0, callbacks::hka_footstep_analysis_info_container_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_e510, callbacks::hka_default_animated_reference_frame_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_e6a0, callbacks::hka_animation_preview_color_container_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_e710, callbacks::hka_animation_container_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_eb00, callbacks::hkp_vehicle_ray_cast_wheel_collide_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_eb70, callbacks::hkp_vehicle_ray_cast_batching_manager_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_ebe0, callbacks::hkp_vehicle_manager_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ec20, callbacks::hkp_vehicle_linear_cast_batching_manager_get_metadata() -> u32)).with_leaf(0).run().assert_same();
    Diff::new(entry!(0x00df_ec80, callbacks::hkp_vehicle_driver_input_analog_status_get_metadata() -> u32)).with_leaf(0).run().assert_same();
    Diff::new(entry!(0x00df_eca0, callbacks::hkp_vehicle_default_analog_driver_input_get_metadata() -> u32)).with_leaf(0).run().assert_same();
    Diff::new(
        entry!(0x00df_ece0, callbacks::hkp_vehicle_default_velocity_damper_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
}

#[test]
fn metadata_from_00dfed20() {
    Diff::new(
        entry!(0x00df_ed20, callbacks::hkp_vehicle_default_transmission_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_ee10, callbacks::hkp_vehicle_default_steering_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_eeb0, callbacks::hkp_vehicle_default_engine_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_eef0, callbacks::hkp_vehicle_default_aerodynamics_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_ef40, callbacks::hkp_reject_chassis_listener_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_f000, callbacks::hkp_serialized_display_marker_list_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_f0e0, callbacks::hkp_serialized_display_marker_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_f430, callbacks::hkp_group_collision_filter_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_f5f0, callbacks::hkp_display_binding_data_rigid_body_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_f610, callbacks::hkp_display_binding_data_physics_system_get_metadata() -> u32)).with_leaf(0).run().assert_same();
    Diff::new(entry!(0x00df_f630, callbacks::hkp_display_binding_data_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_faf0, callbacks::get_metadata_4() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_fc90, callbacks::hkp_convex_piece_stream_data_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_fdb0, callbacks::hkp_velocity_constraint_motor_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_fe10, callbacks::hkp_thin_box_motion_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_fe50, callbacks::hkp_spring_damper_constraint_motor_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_feb0, callbacks::hkp_sphere_motion_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_fef0, callbacks::hkp_position_constraint_motor_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_ff50, callbacks::hkp_point_to_path_constraint_data_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_fff0, callbacks::hkp_linear_parametric_curve_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0150, callbacks::hkp_fixed_rigid_motion_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_0190, callbacks::hkp_default_world_memory_watch_dog_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_0320, callbacks::hkp_character_motion_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0360, callbacks::hkp_callback_constraint_motor_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
}

#[test]
fn metadata_from_00e00480() {
    Diff::new(entry!(0x00e0_0480, callbacks::hkp_box_motion_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_05a0, callbacks::hkp_triangle_shape_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0780, callbacks::hkp_transform_shape_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_07e0, callbacks::hkp_sphere_shape_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0820, callbacks::hkp_shape_info_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_0970, callbacks::hkp_remove_terminals_mopp_modifier_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_0a10, callbacks::hkp_plane_shape_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0b30, callbacks::hkp_multi_sphere_shape_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0d20, callbacks::hkp_default_convex_list_filter_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_0dc0, callbacks::hkp_convex_vertices_connectivity_get_metadata() -> u32),
    )
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_0ed0, callbacks::hkp_convex_translate_shape_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0f40, callbacks::hkp_convex_transform_shape_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_10b0, callbacks::hkp_convex_list_shape_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1130, callbacks::hkp_compressed_sampled_height_field_shape_get_metadata() -> u32)).with_leaf(0).run().assert_same();
    Diff::new(entry!(0x00e0_1370, callbacks::hkp_capsule_shape_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_13e0, callbacks::hkp_bv_shape_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1440, callbacks::hkp_box_shape_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_14c0, callbacks::hk_memory_mesh_shape_get_class_type() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1540, callbacks::hkx_vertex_vector_data_channel_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1580, callbacks::hkx_vertex_selection_channel_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_15c0, callbacks::hkx_vertex_int_data_channel_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1670, callbacks::hkx_vertex_float_data_channel_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_16b0, callbacks::hkx_triangle_selection_channel_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_18f0, callbacks::hkx_sparsely_animated_string_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
}

#[test]
fn metadata_from_00e01a00() {
    Diff::new(entry!(0x00e0_1a00, callbacks::hkx_sparsely_animated_int_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1a40, callbacks::hkx_sparsely_animated_bool_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1b20, callbacks::hkx_skin_binding_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1f60, callbacks::hkx_mesh_section_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2370, callbacks::hkx_light_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_23b0, callbacks::hkx_index_buffer_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2490, callbacks::hkx_edge_selection_channel_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_24d0, callbacks::hkx_camera_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2510, callbacks::hkx_attribute_holder_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2550, callbacks::hkx_animated_vector_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2590, callbacks::hkx_animated_quaternion_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2640, callbacks::hkx_animated_matrix_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_26f0, callbacks::hkx_animated_float_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_27a0, callbacks::hk_ostream_get_metadata() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
}

#[test]
fn constant_from_00c69230() {
    Diff::new(entry!(0x00c6_9230, callbacks::bhk_world_q_cinfo_size(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(
            entry!(0x00c9_0e30, callbacks::return_zero_3(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        ).with_leaf(10).run().assert_same();
    Diff::new(entry!(0x00c9_a420, callbacks::return_false(u32, u32) -> bool))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_e1a0, callbacks::return_constant_5(Ptr, u32, u32) -> u32))
        .with_leaf(3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_3550, callbacks::hk_packed_ni_tri_strips_shape_get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_98f0, callbacks::bhkmalleableconstraint_return_constant() -> u8))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_1570, callbacks::hk_stream_reader_set_mark(Ptr, u32) -> u32))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_1580, callbacks::hk_stream_reader_rewind_to_mark(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_1590, callbacks::hk_stream_reader_seek(Ptr, u32, u32) -> u32))
        .with_leaf(3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_15d0, callbacks::hk_stream_writer_seek(Ptr, u32, u32) -> u32))
        .with_leaf(3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_c440, callbacks::hkmemorysystem_return_1(Ptr, u32, u32) -> u32))
        .with_leaf(3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_e230, callbacks::hkp_hinge_constraint_data_get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cb_f270, callbacks::hk_memory_allocator_can_alloc_total(Ptr, u32) -> bool),
    )
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_9dc0, callbacks::bhk_mopp_bv_tree_shape_q_cinfo_size() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
            entry!(0x00cd_0730, callbacks::hk_free_list_memory_system_get_memory_snapshot(Ptr, u32) -> u32),
        ).with_leaf(2).run().assert_same();
    Diff::new(entry!(0x00cd_2930, callbacks::hkp_world_object_set_shape(Ptr, u32) -> u32))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cd_8050, callbacks::hkp_sphere_shape_get_num_collision_spheres_impl(Ptr) -> u32),
    )
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cd_87f0, callbacks::return_constant_6(Ptr, u32, u32) -> u32))
        .with_leaf(3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_f6b0, callbacks::hkp_malleable_constraint_data_get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_2460, callbacks::hkp_aabb_phantom_get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_43d0, callbacks::hk_job_queue_return_zero(u32, u32, u32, u32) -> u32))
        .with_leaf(4)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_43e0, callbacks::hk_job_queue_return_1(u32, u32, u32, u32) -> u32))
        .with_leaf(4)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_0ac0, callbacks::get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(
            entry!(0x00d1_f1d0, callbacks::hkp_shape_container_get_collision_filter_info(Ptr, u32) -> u32),
        ).with_leaf(2).run().assert_same();
}

#[test]
fn constant_from_00d1f220() {
    Diff::new(entry!(0x00d1_f220, callbacks::hkp_simple_shape_phantom_get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_2d60, callbacks::return_constant_7(Ptr, u32, u32) -> u32))
        .with_leaf(3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_6390, callbacks::return_zero_4(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_6440, callbacks::return_zero_5(Ptr, u32) -> u32))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_b8b0, callbacks::hk_socket_return_1(Ptr, u32, u32, u32) -> u32))
        .with_leaf(4)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_6c90, callbacks::hkarraystreamwriter_returns_true(Ptr, u32) -> u32))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_dec0, callbacks::hkp_breakable_constraint_data_get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_2fb0, callbacks::hkp_hinge_limits_data_get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_3c90, callbacks::hkp_ball_socket_chain_data_get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d5_4280, callbacks::hkp_ball_and_socket_constraint_data_get_type(Ptr) -> u32),
    )
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(
            entry!(0x00d5_71b0, callbacks::hkp_cylinder_shape_get_num_collision_spheres_impl(Ptr) -> u32),
        ).with_leaf(1).run().assert_same();
    Diff::new(entry!(0x00d5_84f0, callbacks::return_constant_8(Ptr, u32, u32) -> u32))
        .with_leaf(3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_e0d0, callbacks::return_zero_6(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_e0e0, callbacks::return_zero_7(Ptr, u32) -> u32))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_e880, callbacks::hk_solver_allocator_block_alloc(Ptr, u32) -> u32))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_47b0, callbacks::point_to_plane_get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(
            entry!(0x00d9_27f0, callbacks::hkp_simple_contact_constraint_data_get_solver_results(Ptr, u32) -> u32),
        ).with_leaf(2).run().assert_same();
    Diff::new(
        entry!(0x00d9_2810, callbacks::hkp_simple_contact_constraint_data_get_type(Ptr) -> u32),
    )
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d9_fb70, callbacks::hkp_default_toi_resource_mgr_resources_depleted(Ptr) -> u32),
    )
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d9_fb80, callbacks::hkp_default_toi_resource_mgr_cannot_solve(Ptr, u32) -> u32),
    )
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00da_2b20, callbacks::hk_stack_tracer_get_stack_trace(Ptr, u32, u32) -> u32),
    )
    .with_leaf(3)
    .run()
    .assert_same();
    Diff::new(
            entry!(0x00db_a5b0, callbacks::hk_serialize_deprecated_save_xml_packfile(u32, u32, u32, u32, u32, u32) -> u32),
        ).with_leaf(6).run().assert_same();
    Diff::new(entry!(0x00db_a5c0, callbacks::hk_serialize_deprecated_is_loadable(u32, u32) -> u32))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_b120, callbacks::hk_data_world_native_new_class(Ptr, u32) -> u32))
        .with_leaf(2)
        .run()
        .assert_same();
}

#[test]
fn constant_from_00dbb130() {
    Diff::new(entry!(0x00db_b130, callbacks::hk_data_world_native_new_array(Ptr, u32, u32) -> u32))
        .with_leaf(3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_ba40, callbacks::hkdataobjectnative_return_zero(Ptr, u32) -> u64))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_eb80, callbacks::hkp_physics_system_with_contacts_clone(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_efc0, callbacks::pulley_get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_4e50, callbacks::hk_object_resource_get_name() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(
            entry!(0x00e0_63d0, callbacks::hkp_constraint_chain_instance_action_clone(Ptr, u32, u32) -> Ptr),
        ).with_leaf(3).run().assert_same();
    Diff::new(entry!(0x00e0_9620, callbacks::hkpmoppdefaultassembler_return_constant(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_af30, callbacks::hkp_stiff_spring_chain_data_get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_b5b0, callbacks::hkp_rotational_constraint_data_get_type() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_b670, callbacks::powered_chain_get_type(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_c9d0, callbacks::return_constant_10(Ptr, u32, u32) -> u32))
        .with_leaf(3)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_ca00, callbacks::return_zero_8(Ptr, u32) -> u32))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_9030, callbacks::return_zero_9(Ptr) -> u32))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_0670, callbacks::return_zero_10() -> u32))
        .with_leaf(0)
        .run()
        .assert_same();
}

#[test]
fn empty_from_00c6c760() {
    Diff::new(entry!(
        0x00c6_c760,
        callbacks::empty_callback_1(Ptr, u32, u32, u32)
    ))
    .with_leaf(4)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_e390,
        callbacks::hkp_phantom_callback_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)
    ))
    .with_leaf(4)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_bff0,
        callbacks::hk_memory_system_garbage_collect(Ptr)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cd_3b00,
        callbacks::hkp_character_state_enter_state(Ptr, u32, u32, u32, u32)
    ))
    .with_leaf(5)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cd_3b10,
        callbacks::hkp_character_state_leave_state(Ptr, u32, u32, u32, u32)
    ))
    .with_leaf(5)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_2f90,
        callbacks::entity_added_callback(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_2fa0,
        callbacks::entity_deleted_callback(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_b060,
        callbacks::empty_callback_2(u32, u32, u32, u32, u32)
    ))
    .with_leaf(5)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_c580,
        callbacks::empty_callback_3(Ptr, u32, u32, u32, u32, u32)
    ))
    .with_leaf(6)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_2200,
        callbacks::assert_there_is_no_collision_information_for_agent(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_2210,
        callbacks::assert_there_is_no_collision_information_for_entities(Ptr, u32, u32, u32)
    ))
    .with_leaf(4)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_5db0, callbacks::empty_callback_4(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_5de0, callbacks::empty_callback_5(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_7120,
        callbacks::hkpsimulationisland_empty_callback(Ptr)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_8370, callbacks::empty_callback_6(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_8380, callbacks::empty_callback_7(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a2a0, callbacks::empty_callback_8(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_b520, callbacks::empty_callback_9(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_bc50,
        callbacks::hkp_continuous_simulation_assert_there_is_no_collision_information_for_entities(
            Ptr, u32, u32, u32
        )
    ))
    .with_leaf(4)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_bcf0,
        callbacks::hkp_continuous_simulation_assert_there_is_no_collision_information_for_agent(
            Ptr, u32
        )
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d1_0760, callbacks::empty_callback_10()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_0770, callbacks::empty_callback_11()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_0780, callbacks::empty_callback_12()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_0ff0, callbacks::check_determinism(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
}

#[test]
fn empty_from_00d1dec0() {
    Diff::new(entry!(
        0x00d1_dec0,
        callbacks::hkp_keyframed_rigid_motion_set_mass(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_ded0,
        callbacks::hkp_keyframed_rigid_motion_set_mass_inv(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_dee0,
        callbacks::hkp_keyframed_rigid_motion_set_inertia_local(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_def0,
        callbacks::hkp_keyframed_rigid_motion_set_inertia_inv_local(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_df00,
        callbacks::hkp_keyframed_rigid_motion_apply_linear_impulse(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_df10,
        callbacks::hkp_keyframed_rigid_motion_apply_point_impulse(Ptr, u32, u32)
    ))
    .with_leaf(3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_df20,
        callbacks::hkp_keyframed_rigid_motion_apply_angular_impulse(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_df30,
        callbacks::hkp_keyframed_rigid_motion_apply_force(Ptr, u32, u32)
    ))
    .with_leaf(3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_df40,
        callbacks::hkp_keyframed_rigid_motion_apply_force_ov2(Ptr, u32, u32, u32)
    ))
    .with_leaf(4)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_df50,
        callbacks::hkp_keyframed_rigid_motion_apply_torque(Ptr, u32, u32)
    ))
    .with_leaf(3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_df60,
        callbacks::hkp_keyframed_rigid_motion_set_step_position(Ptr, u32, u32)
    ))
    .with_leaf(3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_e130,
        callbacks::hkp_fixed_rigid_motion_set_step_position(Ptr, u32, u32)
    ))
    .with_leaf(3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_e140,
        callbacks::hkp_fixed_rigid_motion_set_linear_velocity(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_e150,
        callbacks::hkp_fixed_rigid_motion_set_angular_velocity(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d1_f100, callbacks::empty_callback_13(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_f120, callbacks::empty_callback_14(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_f170, callbacks::empty_callback_15(u32, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_fa10, callbacks::empty_callback_16(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_13f0,
        callbacks::hkpshapecollection_empty_callback_1(Ptr, u32, u32)
    ))
    .with_leaf(3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_1400,
        callbacks::hkpshapecollection_empty_callback_2(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_1d00,
        callbacks::hkpconstraintatom_empty_callback(Ptr, u32, u32, u32, u32, u32, u32)
    ))
    .with_leaf(7)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_2db0,
        callbacks::hk_display_capsule_get_wireframe_geometry(Ptr, u32, u32)
    ))
    .with_leaf(3)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d3_9090, callbacks::empty_callback_17()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d3_dd00,
        callbacks::hkpspheretriangleagent_empty_callback(Ptr, u32, u32, u32, u32)
    ))
    .with_leaf(5)
    .run()
    .assert_same();
}

#[test]
fn empty_from_00d3fde0() {
    Diff::new(entry!(0x00d3_fde0, callbacks::empty_callback_18()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_2700,
        callbacks::hkp_phantom_agent_process_collision(u32, u32, u32, u32, u32)
    ))
    .with_leaf(5)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_2750,
        callbacks::hkp_phantom_agent_get_closest_points(u32, u32, u32, u32, u32)
    ))
    .with_leaf(5)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_2760,
        callbacks::hkpphantomagent_empty_callback(u32, u32, u32, u32)
    ))
    .with_leaf(4)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_2770,
        callbacks::hkp_phantom_agent_linear_cast(Ptr, u32, u32, u32, u32, u32)
    ))
    .with_leaf(6)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_2780, callbacks::empty_callback_19()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_b150, callbacks::empty_callback_20()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_b290, callbacks::empty_callback_21()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_b2b0, callbacks::empty_callback_22()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_b360, callbacks::empty_callback_23()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_b370, callbacks::empty_callback_24()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_bef0, callbacks::empty_callback_25(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d5_8500,
        callbacks::hk_display_cylinder_get_wireframe_geometry(Ptr, u32, u32)
    ))
    .with_leaf(3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_e890,
        callbacks::hk_solver_allocator_block_free(Ptr, u32, u32)
    ))
    .with_leaf(3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_fab0,
        callbacks::hk_free_list_allocator_reserve_pages_from_system_memory(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_add0, callbacks::empty_callback_26(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_7bd0, callbacks::empty_callback_27(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_7be0, callbacks::empty_callback_28(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_8300, callbacks::shutdown_solver()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_92d0, callbacks::hk_solve_upload()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_0600, callbacks::empty_callback_29()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_0620, callbacks::empty_callback_30()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_0640, callbacks::empty_callback_31()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_0650, callbacks::empty_callback_32()))
        .with_leaf(0)
        .run()
        .assert_same();
}

#[test]
fn empty_from_00da0960() {
    Diff::new(entry!(
        0x00da_0960,
        callbacks::hkp_material_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_0980,
        callbacks::hkp_material_finish_loaded_object(u32, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_0990,
        callbacks::hk_range_real_attribute_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_09b0,
        callbacks::hk_range_int32_attribute_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_09d0,
        callbacks::hk_ui_attribute_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_09f0,
        callbacks::hk_gizmo_attribute_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_0a10,
        callbacks::hk_modeler_node_type_attribute_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_0a30,
        callbacks::hk_link_attribute_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_0a50,
        callbacks::hk_semantics_attribute_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_0a70,
        callbacks::hk_description_attribute_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_0a90,
        callbacks::hk_array_type_attribute_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_0ab0,
        callbacks::hk_data_object_type_attribute_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_0ad0,
        callbacks::hk_documentation_attribute_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(0x00da_2da0, callbacks::empty_callback_33()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00da_be80,
        callbacks::hkp_gsk_base_agent_process_collision(Ptr, u32, u32, u32, u32)
    ))
    .with_leaf(5)
    .run()
    .assert_same();
    Diff::new(entry!(0x00dc_cb20, callbacks::empty_callback_34(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_cb40, callbacks::empty_callback_35(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dc_ee70,
        callbacks::hk_load_velocity_accumulators(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    for words in [0, 1] {
        Diff::new(entry!(
            0x00dd_4b00,
            callbacks::empty_callback_36(engine_core::abi::Unread)
        ))
        .with_leaf(words)
        .run()
        .assert_same();
    }
    Diff::new(entry!(
        0x00dd_51e0,
        callbacks::hkp_mopp_shape_mediator_set_splitting_plane_directions(Ptr, u32, u32)
    ))
    .with_leaf(3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00de_1d10,
        callbacks::hk_display_convex_build_geometry(Ptr)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(0x00de_8140, callbacks::empty_callback_37(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8160, callbacks::empty_callback_38(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8180, callbacks::empty_callback_39(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
}

#[test]
fn empty_from_00de81c0() {
    Diff::new(entry!(0x00de_81c0, callbacks::empty_callback_40(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_81e0, callbacks::empty_callback_41(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8200, callbacks::empty_callback_42(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8220, callbacks::empty_callback_43(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8240, callbacks::empty_callback_44(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8260, callbacks::empty_callback_45(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8280, callbacks::empty_callback_46(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_82a0, callbacks::empty_callback_47(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_82c0, callbacks::empty_callback_48(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_82e0, callbacks::empty_callback_49(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8300, callbacks::empty_callback_50(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8320, callbacks::empty_callback_51(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8340, callbacks::empty_callback_52(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8360, callbacks::empty_callback_53(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8380, callbacks::empty_callback_54(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_83a0, callbacks::empty_callback_55(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_83c0, callbacks::empty_callback_56(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_83e0, callbacks::empty_callback_57(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8400, callbacks::empty_callback_58(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8420, callbacks::empty_callback_59(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8440, callbacks::empty_callback_60(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8460, callbacks::empty_callback_61(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8480, callbacks::empty_callback_62(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_84a0, callbacks::empty_callback_63(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
}

#[test]
fn empty_from_00de84c0() {
    Diff::new(entry!(0x00de_84c0, callbacks::empty_callback_64(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_84e0, callbacks::empty_callback_65(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8500, callbacks::empty_callback_66(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8520, callbacks::empty_callback_67(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8540, callbacks::empty_callback_68(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8590, callbacks::empty_callback_69(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_85a0, callbacks::empty_callback_70(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_85b0, callbacks::empty_callback_71(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_85c0, callbacks::empty_callback_72(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_85d0, callbacks::empty_callback_73(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_85e0, callbacks::empty_callback_74(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_85f0, callbacks::empty_callback_75(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8600, callbacks::empty_callback_76(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8610, callbacks::empty_callback_77(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8620, callbacks::empty_callback_78(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8630, callbacks::empty_callback_79(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8640, callbacks::empty_callback_80(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8650, callbacks::empty_callback_81(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8660, callbacks::empty_callback_82(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8670, callbacks::empty_callback_83(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8680, callbacks::empty_callback_84(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8690, callbacks::empty_callback_85(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_86a0, callbacks::empty_callback_86(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_86b0, callbacks::empty_callback_87(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
}

#[test]
fn empty_from_00de86c0() {
    Diff::new(entry!(0x00de_86c0, callbacks::empty_callback_88(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_86d0, callbacks::empty_callback_89(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_86e0, callbacks::empty_callback_90(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_86f0, callbacks::empty_callback_91(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8700, callbacks::empty_callback_92(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8710, callbacks::empty_callback_93(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8720, callbacks::empty_callback_94(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8730, callbacks::empty_callback_95(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8740, callbacks::empty_callback_96(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_8760, callbacks::empty_callback_97(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_3160,
        callbacks::hk_kd_tree_builder_sparse_writer_flush(Ptr)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_64a0, callbacks::empty_callback_98(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_6540, callbacks::empty_callback_99(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_b250,
        callbacks::hkp_vehicle_suspension_suspension_wheel_parameters_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b350,
        callbacks::hk_mesh_section_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b370,
        callbacks::hk_mesh_section_cinfo_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b4b0,
        callbacks::hka_key_frame_hierarchy_utility_control_data_finish_loaded_object(u32, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b4c0,
        callbacks::hka_key_frame_hierarchy_utility_control_data_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b4e0,
        callbacks::hka_key_frame_hierarchy_utility_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b500,
        callbacks::hka_wavelet_compressed_animation_compression_params_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b520,
        callbacks::hka_wavelet_compressed_animation_quantization_format_finish_loaded_object(
            u32, u32
        )
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b530,
        callbacks::hka_wavelet_compressed_animation_quantization_format_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_b850, callbacks::empty_callback_100(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_b870, callbacks::empty_callback_101(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
}

#[test]
fn empty_from_00dfb910() {
    Diff::new(entry!(0x00df_b910, callbacks::empty_callback_102()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_b930, callbacks::empty_callback_103()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_b9c0, callbacks::empty_callback_104()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_bab0, callbacks::empty_callback_105()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_bb00, callbacks::empty_callback_106()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_bb10, callbacks::empty_callback_107()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_bcb0, callbacks::empty_callback_108(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_bdb0, callbacks::empty_callback_109()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_be80,
        callbacks::hkp_vehicle_friction_description_axis_description_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_bea0,
        callbacks::hkp_vehicle_friction_description_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_bec0,
        callbacks::hkp_vehicle_friction_status_axis_status_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_bee0,
        callbacks::hkp_vehicle_friction_status_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_bf00,
        callbacks::hkp_vehicle_friction_status_finish_loaded_object(u32, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_bf10,
        callbacks::hkp_vehicle_default_suspension_wheel_spring_suspension_cleanup_loaded_object(
            u32
        )
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_c020, callbacks::empty_callback_110()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c0f0, callbacks::empty_callback_111()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c210, callbacks::empty_callback_112(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c270, callbacks::empty_callback_113(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c3c0, callbacks::empty_callback_114(u32, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c3d0, callbacks::empty_callback_115(u32, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c430, callbacks::empty_callback_116(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c4c0, callbacks::empty_callback_117(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c4e0, callbacks::empty_callback_118(u32)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c570, callbacks::empty_callback_119()))
        .with_leaf(0)
        .run()
        .assert_same();
}

#[test]
fn empty_from_00dfc580() {
    Diff::new(entry!(0x00df_c580, callbacks::empty_callback_120()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c5a0, callbacks::empty_callback_121()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c5c0, callbacks::empty_callback_122()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c5e0, callbacks::empty_callback_123()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c640, callbacks::empty_callback_124()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c650, callbacks::empty_callback_125()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c670, callbacks::empty_callback_126()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c6b0, callbacks::empty_callback_127()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c6e0, callbacks::empty_callback_128()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c720, callbacks::empty_callback_129()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c750, callbacks::empty_callback_130()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c7d0, callbacks::empty_callback_131()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c8b0, callbacks::empty_callback_132()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c8f0, callbacks::empty_callback_133()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c920, callbacks::empty_callback_134()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c960, callbacks::empty_callback_135()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c9b0, callbacks::empty_callback_136()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c9f0, callbacks::empty_callback_137()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ca40, callbacks::empty_callback_138()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ca80, callbacks::empty_callback_139()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cab0, callbacks::empty_callback_140()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_caf0, callbacks::empty_callback_141()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cb20, callbacks::empty_callback_142()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cba0, callbacks::empty_callback_143()))
        .with_leaf(0)
        .run()
        .assert_same();
}

#[test]
fn empty_from_00dfcbe0() {
    Diff::new(entry!(0x00df_cbe0, callbacks::empty_callback_144()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cc10, callbacks::empty_callback_145()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cc50, callbacks::empty_callback_146()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cc80, callbacks::empty_callback_147()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ccc0, callbacks::empty_callback_148()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ccf0, callbacks::empty_callback_149()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cd30, callbacks::empty_callback_150()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cd60, callbacks::empty_callback_151()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cdc0, callbacks::empty_callback_152()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ce40, callbacks::empty_callback_153()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ce80, callbacks::empty_callback_154()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ceb0, callbacks::empty_callback_155()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ced0, callbacks::empty_callback_156()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cee0, callbacks::empty_callback_157()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d0b0, callbacks::empty_callback_158()))
        .with_leaf(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d1a0, callbacks::empty_callback_159(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d220, callbacks::empty_callback_160(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d2b0, callbacks::empty_callback_161(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d340, callbacks::empty_callback_162(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d350, callbacks::empty_callback_163(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d4d0, callbacks::empty_callback_164(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d4f0, callbacks::empty_callback_165(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d510, callbacks::empty_callback_166(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d520, callbacks::empty_callback_167(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
}

#[test]
fn empty_from_00dfd530() {
    Diff::new(entry!(0x00df_d530, callbacks::empty_callback_168(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d550, callbacks::empty_callback_169(Ptr)))
        .with_leaf(1)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d660, callbacks::empty_callback_170(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d960, callbacks::empty_callback_171(u32, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_ddb0,
        callbacks::hk_packfile_section_header_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ddd0,
        callbacks::hk_packfile_header_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ddf0,
        callbacks::hk_trace_stream_title_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_de60,
        callbacks::hk_swept_transform_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_de80,
        callbacks::hk_sphere_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_dea0,
        callbacks::hk_motion_state_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_df20,
        callbacks::hk_monitor_stream_frame_info_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e080,
        callbacks::hk_geometry_triangle_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e0b0,
        callbacks::hk_geometry_finish_loaded_object(u32, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e0d0,
        callbacks::hk_custom_attributes_attribute_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e0f0,
        callbacks::hk_custom_attributes_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e110,
        callbacks::hk_contact_point_material_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e130,
        callbacks::hk_contact_point_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e150,
        callbacks::hk_color_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e170,
        callbacks::hk_class_member_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e190,
        callbacks::hk_class_enum_item_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e1b0,
        callbacks::hk_class_enum_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e1d0,
        callbacks::hk_class_cleanup_loaded_object(u32)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e200,
        callbacks::hk_bit_field_finish_loaded_object(u32, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_4e60,
        callbacks::hk_object_resource_get_imports_exports(Ptr, u32, u32)
    ))
    .with_leaf(3)
    .run()
    .assert_same();
}

#[test]
fn empty_from_00e063c0() {
    Diff::new(entry!(
        0x00e0_63c0,
        callbacks::hkp_constraint_chain_instance_action_apply_action(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_6480,
        callbacks::hkp_mopp_code_generator_validate_jump_commands(Ptr)
    ))
    .with_leaf(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_af40,
        callbacks::hk_display_sphere_get_wireframe_geometry(Ptr, u32, u32)
    ))
    .with_leaf(3)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e2_f270,
        callbacks::hka_animation_clear_all_cache_keys(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e3_60e0, callbacks::empty_callback_172(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e3_c600,
        callbacks::hkp_multi_ray_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)
    ))
    .with_leaf(4)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_67c0, callbacks::empty_callback_173(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_6e70, callbacks::empty_callback_174(Ptr, u32)))
        .with_leaf(2)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e4_a020,
        callbacks::hk_memory_mesh_shape_unlock_section(Ptr, u32)
    ))
    .with_leaf(2)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e5_2f10,
        callbacks::signedquaternion_empty_callback_1()
    ))
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e5_2f20,
        callbacks::signedquaternion_empty_callback_2()
    ))
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e5_2f30,
        callbacks::signedquaternion_empty_callback_3()
    ))
    .with_leaf(0)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e5_cee0, callbacks::empty_callback_175()))
        .with_leaf(0)
        .run()
        .assert_same();
}

#[test]
fn cleanup_from_00cf6980() {
    Diff::new(entry!(0x00cf_6980, callbacks::hk_referenced_object_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_f150, callbacks::hkp_entity_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_8330, callbacks::hkp_physics_data_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_9510, callbacks::hkp_rigid_body_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d4_9580, callbacks::hkp_storage_sampled_height_field_shape_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(
        entry!(0x00d4_b190, callbacks::hkp_storage_extended_mesh_shape_mesh_subpart_storage_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(
        entry!(0x00d4_b1f0, callbacks::hkp_storage_extended_mesh_shape_shape_subpart_storage_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(
        entry!(0x00d4_b250, callbacks::hkp_storage_extended_mesh_shape_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_b320, callbacks::hkp_extended_mesh_shape_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d4_be50, callbacks::hkp_storage_mesh_shape_subpart_storage_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(entry!(0x00d4_beb0, callbacks::hkp_storage_mesh_shape_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_bf30, callbacks::hkp_mesh_shape_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_adf0, callbacks::hkp_constraint_instance_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_aeb0, callbacks::hkp_world_cinfo_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_0720, callbacks::hk_local_frame_group_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_0740, callbacks::hk_simple_local_frame_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00da_08a0,
        callbacks::hkp_keyframed_rigid_motion_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_08c0,
        callbacks::hkp_max_size_motion_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_0af0,
        callbacks::hkp_single_shape_container_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_7c00, callbacks::hkp_physics_system_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00dc_ed30, callbacks::hkp_breakable_constraint_data_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_6460, callbacks::hkp_world_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_b270,
        callbacks::hkp_mopp_bv_tree_shape_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b3f0,
        callbacks::hk_memory_resource_handle_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
}

#[test]
fn cleanup_from_00dfb450() {
    Diff::new(entry!(
        0x00df_b450,
        callbacks::hk_memory_resource_container_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b550,
        callbacks::hka_wavelet_compressed_animation_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_b890, callbacks::hka_spline_compressed_animation_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_b9a0, callbacks::hka_skeleton_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ba70, callbacks::hka_mesh_binding_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_bb30, callbacks::hka_delta_compressed_animation_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_bcd0, callbacks::hkp_vehicle_linear_cast_wheel_collide_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(entry!(
        0x00df_bf30,
        callbacks::hkp_vehicle_default_suspension_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_c040, callbacks::hkp_vehicle_default_brake_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c110, callbacks::hkp_vehicle_data_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_c230,
        callbacks::hkp_tyremarks_wheel_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c250,
        callbacks::hkp_tyremarks_info_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_c380, callbacks::hkp_serialized_agent_nn_entry_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_c450, callbacks::hkp_serialized_display_rb_transforms_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(entry!(0x00df_c500, callbacks::hkp_powered_chain_mapper_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_c600,
        callbacks::hkp_mopp_code_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c690,
        callbacks::hkp_wheel_constraint_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c700,
        callbacks::hkp_stiff_spring_constraint_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c790,
        callbacks::hkp_stiff_spring_chain_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c7f0,
        callbacks::hkp_simple_shape_phantom_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c8d0,
        callbacks::hkp_rotational_constraint_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c940,
        callbacks::hkp_ragdoll_limits_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c9d0,
        callbacks::hkp_ragdoll_constraint_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ca60,
        callbacks::hkp_pulley_constraint_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
}

#[test]
fn cleanup_from_00dfcad0() {
    Diff::new(entry!(
        0x00df_cad0,
        callbacks::hkp_prismatic_constraint_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_cb60,
        callbacks::hkp_powered_chain_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_cbc0,
        callbacks::hkp_point_to_plane_constraint_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_cc30,
        callbacks::hkp_limited_hinge_constraint_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_cca0,
        callbacks::hkp_hinge_limits_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_cd10,
        callbacks::hkp_hinge_constraint_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ce00,
        callbacks::hkp_ball_socket_chain_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ce60,
        callbacks::hkp_ball_and_socket_constraint_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_cf00,
        callbacks::hkp_simple_mesh_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_d0d0,
        callbacks::hkp_multi_ray_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_d1c0,
        callbacks::hkp_list_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_d240,
        callbacks::hkp_convex_vertices_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_d2e0,
        callbacks::hkp_compressed_mesh_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_d620,
        callbacks::hkx_vertex_buffer_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_d7a0, callbacks::hkx_node_cleanup_loaded(Ptr)))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d940, callbacks::hkx_material_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_da70, callbacks::hkx_environment_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_db00, callbacks::hkx_enum_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_db20, callbacks::hkx_sparsely_animated_enum_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_de10,
        callbacks::hk_trace_stream_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_df50,
        callbacks::hk_monitor_stream_color_table_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e270,
        callbacks::hka_ragdoll_instance_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e2b0,
        callbacks::hka_skeleton_mapper_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e320,
        callbacks::hka_interleaved_uncompressed_animation_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
}

#[test]
fn cleanup_from_00dfe430() {
    Diff::new(
        entry!(0x00df_e430, callbacks::hka_footstep_analysis_info_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_e470, callbacks::hka_footstep_analysis_info_container_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(entry!(0x00df_e6e0, callbacks::hka_animation_container_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_e970, callbacks::hka_animation_binding_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_eaa0, callbacks::hkp_vehicle_ray_cast_wheel_collide_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(
        entry!(0x00df_eb40, callbacks::hkp_vehicle_ray_cast_batching_manager_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(entry!(0x00df_ebb0, callbacks::hkp_vehicle_manager_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_ebf0, callbacks::hkp_vehicle_linear_cast_batching_manager_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(
        entry!(0x00df_ec30, callbacks::hkp_vehicle_driver_input_analog_status_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(
        entry!(0x00df_ec50, callbacks::hkp_vehicle_default_analog_driver_input_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(
        entry!(0x00df_ecb0, callbacks::hkp_vehicle_default_velocity_damper_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(
        entry!(0x00df_ecf0, callbacks::hkp_vehicle_default_transmission_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_ede0, callbacks::hkp_vehicle_default_steering_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_ee80, callbacks::hkp_vehicle_default_engine_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_eec0, callbacks::hkp_vehicle_default_aerodynamics_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_ef00, callbacks::hkp_reject_chassis_listener_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_ef80, callbacks::hkp_spring_action_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_efd0, callbacks::hkp_serialized_display_marker_list_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(entry!(
        0x00df_f0b0,
        callbacks::hkp_serialized_display_marker_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f120,
        callbacks::hkp_reorient_action_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f190,
        callbacks::hkp_projectile_gun_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f1d0,
        callbacks::hkp_physics_system_with_contacts_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f250,
        callbacks::hkp_mouse_spring_action_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f300,
        callbacks::hkp_mounted_ball_gun_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
}

#[test]
fn cleanup_from_00dff370() {
    Diff::new(entry!(
        0x00df_f370,
        callbacks::hkp_motor_action_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f3c0,
        callbacks::hkp_group_collision_filter_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f4e0,
        callbacks::hkp_gravity_gun_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f540,
        callbacks::hkp_first_person_gun_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f580,
        callbacks::hkp_display_binding_data_rigid_body_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f5a0,
        callbacks::hkp_display_binding_data_physics_system_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f5c0,
        callbacks::hkp_display_binding_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_f9e0, callbacks::hkp_dashpot_action_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_fa30, callbacks::hkp_constrained_system_filter_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_fba0, callbacks::hkp_ball_gun_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_fc10, callbacks::hkp_angular_dashpot_action_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_fc60, callbacks::hkp_convex_piece_stream_data_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_fd80,
        callbacks::hkp_velocity_constraint_motor_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_fdc0,
        callbacks::hkp_thin_box_motion_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_fe20,
        callbacks::hkp_spring_damper_constraint_motor_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_fe60,
        callbacks::hkp_sphere_motion_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_fec0,
        callbacks::hkp_position_constraint_motor_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ff00,
        callbacks::hkp_point_to_path_constraint_data_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ff60,
        callbacks::hkp_malleable_constraint_data_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ffc0,
        callbacks::hkp_linear_parametric_curve_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_00a0,
        callbacks::hkp_generic_constraint_data_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0100,
        callbacks::hkp_fixed_rigid_motion_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0160,
        callbacks::hkp_default_world_memory_watch_dog_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_01a0,
        callbacks::hkp_constraint_chain_instance_action_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
}

#[test]
fn cleanup_from_00e00220() {
    Diff::new(entry!(
        0x00e0_0220,
        callbacks::hkp_constraint_chain_instance_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_02d0,
        callbacks::hkp_character_motion_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0330,
        callbacks::hkp_callback_constraint_motor_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0370,
        callbacks::hkp_caching_shape_phantom_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0430,
        callbacks::hkp_box_motion_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0490,
        callbacks::hkp_aabb_phantom_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0550,
        callbacks::hkp_triangle_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_05b0,
        callbacks::hkp_tri_sampled_height_field_collection_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0670,
        callbacks::hkp_tri_sampled_height_field_bv_tree_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0720,
        callbacks::hkp_transform_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0790,
        callbacks::hkp_sphere_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_07f0,
        callbacks::hkp_shape_info_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0930,
        callbacks::hkp_remove_terminals_mopp_modifier_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_09c0,
        callbacks::hkp_plane_shape_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0a20,
        callbacks::hkp_null_collision_filter_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0ae0,
        callbacks::hkp_multi_sphere_shape_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0b40,
        callbacks::hkp_group_filter_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0c70,
        callbacks::hkp_fast_mesh_shape_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0cf0,
        callbacks::hkp_default_convex_list_filter_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0d30,
        callbacks::hkp_cylinder_shape_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0d90,
        callbacks::hkp_convex_vertices_connectivity_cleanup_loaded_object(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e0_0e70, callbacks::hkp_convex_translate_shape_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e0_0ee0, callbacks::hkp_convex_transform_shape_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e0_0f50, callbacks::hkp_convex_piece_mesh_shape_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
}

#[test]
fn cleanup_from_00e01050() {
    Diff::new(entry!(0x00e0_1050, callbacks::hkp_convex_list_shape_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_10c0, callbacks::hkp_compressed_sampled_height_field_shape_cleanup_loaded(Ptr) -> u32),
    ).with_cleanup().run().assert_same();
    Diff::new(entry!(
        0x00e0_11f0,
        callbacks::hkp_collision_filter_list_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_1320,
        callbacks::hkp_capsule_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_1380,
        callbacks::hkp_bv_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_13f0,
        callbacks::hkp_box_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_1450,
        callbacks::hk_memory_mesh_shape_cleanup_loaded(Ptr)
    ))
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e0_1510, callbacks::hkx_vertex_vector_data_channel_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e0_1550, callbacks::hkx_vertex_selection_channel_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e0_1590, callbacks::hkx_vertex_int_data_channel_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e0_1640, callbacks::hkx_vertex_float_data_channel_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e0_1680, callbacks::hkx_triangle_selection_channel_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_16c0, callbacks::hkx_texture_inplace_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_18c0, callbacks::hkx_sparsely_animated_string_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_19d0, callbacks::hkx_sparsely_animated_int_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_1a10, callbacks::hkx_sparsely_animated_bool_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_1af0, callbacks::hkx_skin_binding_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1cd0, callbacks::hkx_node_selection_set_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_1e00, callbacks::hkx_mesh_user_channel_info_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_1e40, callbacks::hkx_mesh_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1f30, callbacks::hkx_mesh_section_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_20e0, callbacks::hkx_material_shader_set_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2120, callbacks::hkx_material_shader_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2260, callbacks::hkx_material_effect_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
}

#[test]
fn cleanup_from_00e02340() {
    Diff::new(entry!(0x00e0_2340, callbacks::hkx_light_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2380, callbacks::hkx_index_buffer_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_2460, callbacks::hkx_edge_selection_channel_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_24a0, callbacks::hkx_camera_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_24e0, callbacks::hkx_attribute_holder_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2520, callbacks::hkx_animated_vector_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2560, callbacks::hkx_animated_quaternion_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2610, callbacks::hkx_animated_matrix_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_26c0, callbacks::hkx_animated_float_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_2720, callbacks::hk_align_scene_to_node_options_cleanup_loaded(Ptr) -> u32),
    )
    .with_cleanup()
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_2760, callbacks::hk_ostream_cleanup_loaded(Ptr) -> u32))
        .with_cleanup()
        .run()
        .assert_same();
}
