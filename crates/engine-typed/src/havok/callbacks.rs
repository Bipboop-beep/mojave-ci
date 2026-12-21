//! Havok class metadata, empty interface methods and object cleanup callbacks.
//! A cleanup entry has a cdecl object argument. Some of the registered interfaces
//! expose the word returned in EAX, while the others have a void signature.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

const DELETING_DESTRUCTOR: u32 = 0;
const KEEP_STORAGE: u32 = 0;

fn cleanup(e: &mut Engine, object: Ptr) -> u32 {
    e.vcall(object.addr(), DELETING_DESTRUCTOR, &args![KEEP_STORAGE])
        .u32()
}

// Typed from 00c69220
pub fn bhk_world_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RECORD: u32 = 0x0126_7824;
    RECORD
}

// Typed from 00c6b940
pub fn bhk_ni_collision_object_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_7b70;
    RECORD
}

// Typed from 00c7fa60
pub fn bhk_stiff_spring_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_85f8;
    RECORD
}

// Typed from 00c87c80
pub fn bhk_ref_object_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8160;
    RECORD
}

// Typed from 00c88370
pub fn weapon_object_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_817c;
    RECORD
}

// Typed from 00c88400
pub fn bhk_limited_hinge_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_831c;
    RECORD
}

// Typed from 00c8a790
pub fn bhk_binary_action_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8198;
    RECORD
}

// Typed from 00c903d0
pub fn hkreferencedobject_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0102_e388;
    RECORD
}

// Typed from 00ca34b0
pub fn hk_packed_ni_tri_strips_data_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_82bc;
    RECORD
}

// Typed from 00ca5300
pub fn bhk_packed_ni_tri_strips_shape_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_82dc;
    RECORD
}

// Typed from 00ca6600
pub fn bhk_ni_tri_strips_shape_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_82e8;
    RECORD
}

// Typed from 00ca9910
pub fn bhk_malleable_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8310;
    RECORD
}

// Typed from 00cb8460
pub fn bhk_orient_hinged_body_action_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_83ec;
    RECORD
}

// Typed from 00cb9250
pub fn bhk_force_controller_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_83f4;
    RECORD
}

// Typed from 00cb9b50
pub fn bhk_ball_and_socket_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_864c;
    RECORD
}

// Typed from 00cb9c00
pub fn bhk_ragdoll_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8610;
    RECORD
}

// Typed from 00cba1c0
pub fn bhk_ragdoll_template_data_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8400;
    RECORD
}

// Typed from 00cbaf80
pub fn bhk_ragdoll_template_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8408;
    RECORD
}

// Typed from 00cbb8a0
pub fn hkp_unary_action_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8a14;
    RECORD
}

// Typed from 00cc04c0
pub fn hk_ostream_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8560;
    RECORD
}

// Typed from 00cc0770
pub fn hk_array_stream_writer_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8ad8;
    RECORD
}

// Typed from 00cc1e30
pub fn bhk_extra_data_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8598;
    RECORD
}

// Typed from 00cc2b30
pub fn bhk_spring_action_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_85b0;
    RECORD
}

// Typed from 00cc32e0
pub fn bhk_motor_action_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_85bc;
    RECORD
}

// Typed from 00cc3a20
pub fn bhk_dashpot_action_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_85c8;
    RECORD
}

// Typed from 00cc5ed0
pub fn bhk_ragdoll_limits_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8604;
    RECORD
}

// Typed from 00cc74c0
pub fn bhk_prismatic_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_861c;
    RECORD
}

// Typed from 00cc7d70
pub fn bhk_fixed_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8628;
    RECORD
}

// Typed from 00cc7d90
pub fn bhk_generic_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8f78;
    RECORD
}

// Typed from 00cc84f0
pub fn bhk_hinge_limits_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8634;
    RECORD
}

// Typed from 00cc9db0
pub fn bhk_mopp_bv_tree_shape_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8658;
    RECORD
}

// Typed from 00ccb130
pub fn bhk_plane_shape_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8670;
    RECORD
}

// Typed from 00ccb150
pub fn bhk_height_field_shape_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8f90;
    RECORD
}

// Typed from 00ccb990
pub fn bhk_extended_mesh_shape_data_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8684;
    RECORD
}

// Typed from 00ccbb30
pub fn bhk_extended_mesh_shape_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_867c;
    RECORD
}

// Typed from 00cd2890
pub fn get_metadata_1(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_b2c0;
    RECORD
}

// Typed from 00cd4b50
pub fn hk_matrix3_get_identity(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8370;
    RECORD
}

// Typed from 00cf41b0
pub fn bhk_position_constraint_motor_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8730;
    RECORD
}

// Typed from 00cf4ef0
pub fn hkp_binary_action_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_9168;
    RECORD
}

// Typed from 00cf69b0
pub fn hk_referenced_object_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0102_e378;
    RECORD
}

// Typed from 00cfdad0
pub fn hkp_simple_constraint_contact_mgr_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8798;
    RECORD
}

// Typed from 00d078d0
pub fn hkp_simulation_island_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_87cc;
    RECORD
}

// Typed from 00d10790
pub fn get_metadata_2(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_87fc;
    RECORD
}

// Typed from 00d107a0
pub fn hkp_null_agent_get_null_agent(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_87fc;
    RECORD
}

// Typed from 00d27560
pub fn hk_buffered_stream_writer_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_89e4;
    RECORD
}

// Typed from 00d47f90
pub fn get_metadata_3(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8b54;
    RECORD
}

// Typed from 00d48360
pub fn hkp_physics_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_f9a4;
    RECORD
}

// Typed from 00d495f0
pub fn hkp_storage_sampled_height_field_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_fb34;
    RECORD
}

// Typed from 00d9f6e0
pub fn hkp_simulation_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_c4f4;
    RECORD
}

// Typed from 00d9fc60
pub fn hkp_default_toi_resource_mgr_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_955c;
    RECORD
}

// Typed from 00da0910
pub fn hkp_keyframed_rigid_motion_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6bec;
    RECORD
}

// Typed from 00da0950
pub fn hkp_max_size_motion_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6c64;
    RECORD
}

// Typed from 00da0b20
pub fn hkp_single_shape_container_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6fd0;
    RECORD
}

// Typed from 00dc0eb0
pub fn hk_native_resource_get_name(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_6ab4;
    RECORD
}

// Typed from 00dc0fb0
pub fn hk_version_util_get_current_version(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_f830;
    RECORD
}

// Typed from 00dfb590
pub fn hka_wavelet_compressed_animation_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_dc5c;
    RECORD
}

// Typed from 00dfb8d0
pub fn hka_spline_compressed_animation_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_e0ec;
    RECORD
}

// Typed from 00dfbb70
pub fn hka_delta_compressed_animation_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_e90c;
    RECORD
}

// Typed from 00dfbd30
pub fn hkp_vehicle_linear_cast_wheel_collide_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_ec3c;
    RECORD
}

// Typed from 00dfbf60
pub fn hkp_vehicle_default_suspension_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_f89c;
    RECORD
}

// Typed from 00dfc070
pub fn hkp_vehicle_default_brake_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_f9f4;
    RECORD
}

// Typed from 00dfc140
pub fn hkp_vehicle_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_ff44;
    RECORD
}

// Typed from 00dfc290
pub fn hkp_tyremarks_wheel_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_00cc;
    RECORD
}

// Typed from 00dfc2b0
pub fn hkp_tyremarks_info_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_00dc;
    RECORD
}

// Typed from 00dfc480
pub fn hkp_serialized_display_rb_transforms_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_04ac;
    RECORD
}

// Typed from 00dfc530
pub fn hkp_powered_chain_mapper_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_0654;
    RECORD
}

// Typed from 00dfc630
pub fn hkp_mopp_code_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0102_e368;
    RECORD
}

// Typed from 00dfc6d0
pub fn hkp_wheel_constraint_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0a64;
    RECORD
}

// Typed from 00dfc740
pub fn hkp_stiff_spring_constraint_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0aac;
    RECORD
}

// Typed from 00dfc910
pub fn hkp_rotational_constraint_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_11ec;
    RECORD
}

// Typed from 00dfc9a0
pub fn hkp_ragdoll_limits_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0af4;
    RECORD
}

// Typed from 00dfca30
pub fn hkp_ragdoll_constraint_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_b71c;
    RECORD
}

// Typed from 00dfcaa0
pub fn hkp_pulley_constraint_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_a04c;
    RECORD
}

// Typed from 00dfcb10
pub fn hkp_prismatic_constraint_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0b3c;
    RECORD
}

// Typed from 00dfcc00
pub fn hkp_point_to_plane_constraint_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_37e4;
    RECORD
}

// Typed from 00dfcc70
pub fn hkp_limited_hinge_constraint_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_89e4;
    RECORD
}

// Typed from 00dfcce0
pub fn hkp_hinge_limits_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0be4;
    RECORD
}

// Typed from 00dfcd50
pub fn hkp_hinge_constraint_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_91ec;
    RECORD
}

// Typed from 00dfcea0
pub fn hkp_ball_and_socket_constraint_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0cd4;
    RECORD
}

// Typed from 00dfd120
pub fn hkp_multi_ray_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_222c;
    RECORD
}

// Typed from 00dfdb60
pub fn hkx_sparsely_animated_enum_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_351c;
    RECORD
}

// Typed from 00dfdb80
pub fn hkx_enum_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_352c;
    RECORD
}

// Typed from 00dfde50
pub fn hk_trace_stream_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_3cc0;
    RECORD
}

// Typed from 00dfdfc0
pub fn hk_monitor_stream_color_table_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_3e5c;
    RECORD
}

// Typed from 00dfe350
pub fn hka_interleaved_uncompressed_animation_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5474;
    RECORD
}

// Typed from 00dfe4a0
pub fn hka_footstep_analysis_info_container_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_56d4;
    RECORD
}

// Typed from 00dfe510
pub fn hka_default_animated_reference_frame_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_57a4;
    RECORD
}

// Typed from 00dfe6a0
pub fn hka_animation_preview_color_container_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_58c8;
    RECORD
}

// Typed from 00dfe710
pub fn hka_animation_container_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_59ac;
    RECORD
}

// Typed from 00dfeb00
pub fn hkp_vehicle_ray_cast_wheel_collide_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5ae4;
    RECORD
}

// Typed from 00dfeb70
pub fn hkp_vehicle_ray_cast_batching_manager_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5b68;
    RECORD
}

// Typed from 00dfebe0
pub fn hkp_vehicle_manager_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5b4c;
    RECORD
}

// Typed from 00dfec20
pub fn hkp_vehicle_linear_cast_batching_manager_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5bfc;
    RECORD
}

// Typed from 00dfec80
pub fn hkp_vehicle_driver_input_analog_status_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5d94;
    RECORD
}

// Typed from 00dfeca0
pub fn hkp_vehicle_default_analog_driver_input_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5da8;
    RECORD
}

// Typed from 00dfece0
pub fn hkp_vehicle_default_velocity_damper_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5e9c;
    RECORD
}

// Typed from 00dfed20
pub fn hkp_vehicle_default_transmission_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5ff4;
    RECORD
}

// Typed from 00dfee10
pub fn hkp_vehicle_default_steering_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_60c4;
    RECORD
}

// Typed from 00dfeeb0
pub fn hkp_vehicle_default_engine_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_62a4;
    RECORD
}

// Typed from 00dfeef0
pub fn hkp_vehicle_default_aerodynamics_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_6394;
    RECORD
}

// Typed from 00dfef40
pub fn hkp_reject_chassis_listener_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_ebf4;
    RECORD
}

// Typed from 00dff000
pub fn hkp_serialized_display_marker_list_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_66fc;
    RECORD
}

// Typed from 00dff0e0
pub fn hkp_serialized_display_marker_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_676c;
    RECORD
}

// Typed from 00dff430
pub fn hkp_group_collision_filter_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_6dec;
    RECORD
}

// Typed from 00dff5f0
pub fn hkp_display_binding_data_rigid_body_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_75cc;
    RECORD
}

// Typed from 00dff610
pub fn hkp_display_binding_data_physics_system_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_75dc;
    RECORD
}

// Typed from 00dff630
pub fn hkp_display_binding_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_75ec;
    RECORD
}

// Typed from 00dffaf0
pub fn get_metadata_4(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_d658;
    RECORD
}

// Typed from 00dffc90
pub fn hkp_convex_piece_stream_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_7c24;
    RECORD
}

// Typed from 00dffdb0
pub fn hkp_velocity_constraint_motor_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_c0d8;
    RECORD
}

// Typed from 00dffe10
pub fn hkp_thin_box_motion_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6e34;
    RECORD
}

// Typed from 00dffe50
pub fn hkp_spring_damper_constraint_motor_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_3838;
    RECORD
}

// Typed from 00dffeb0
pub fn hkp_sphere_motion_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6d54;
    RECORD
}

// Typed from 00dffef0
pub fn hkp_position_constraint_motor_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_b798;
    RECORD
}

// Typed from 00dfff50
pub fn hkp_point_to_path_constraint_data_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_a004;
    RECORD
}

// Typed from 00dffff0
pub fn hkp_linear_parametric_curve_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_80b4;
    RECORD
}

// Typed from 00e00150
pub fn hkp_fixed_rigid_motion_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6cdc;
    RECORD
}

// Typed from 00e00190
pub fn hkp_default_world_memory_watch_dog_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_81a4;
    RECORD
}

// Typed from 00e00320
pub fn hkp_character_motion_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6ea4;
    RECORD
}

// Typed from 00e00360
pub fn hkp_callback_constraint_motor_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_83b4;
    RECORD
}

// Typed from 00e00480
pub fn hkp_box_motion_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6dc4;
    RECORD
}

// Typed from 00e005a0
pub fn hkp_triangle_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_749c;
    RECORD
}

// Typed from 00e00780
pub fn hkp_transform_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_c41c;
    RECORD
}

// Typed from 00e007e0
pub fn hkp_sphere_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_b5ac;
    RECORD
}

// Typed from 00e00820
pub fn hkp_shape_info_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_8824;
    RECORD
}

// Typed from 00e00970
pub fn hkp_remove_terminals_mopp_modifier_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_88b4;
    RECORD
}

// Typed from 00e00a10
pub fn hkp_plane_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0e18;
    RECORD
}

// Typed from 00e00b30
pub fn hkp_multi_sphere_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_e4bc;
    RECORD
}

// Typed from 00e00d20
pub fn hkp_default_convex_list_filter_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_63cc;
    RECORD
}

// Typed from 00e00dc0
pub fn hkp_convex_vertices_connectivity_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_8d8c;
    RECORD
}

// Typed from 00e00ed0
pub fn hkp_convex_translate_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0e5c;
    RECORD
}

// Typed from 00e00f40
pub fn hkp_convex_transform_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_102c;
    RECORD
}

// Typed from 00e010b0
pub fn hkp_convex_list_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_10c4;
    RECORD
}

// Typed from 00e01130
pub fn hkp_compressed_sampled_height_field_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_901c;
    RECORD
}

// Typed from 00e01370
pub fn hkp_capsule_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_e25c;
    RECORD
}

// Typed from 00e013e0
pub fn hkp_bv_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6ff8;
    RECORD
}

// Typed from 00e01440
pub fn hkp_box_shape_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_70b4;
    RECORD
}

// Typed from 00e014c0
pub fn hk_memory_mesh_shape_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_e330;
    RECORD
}

// Typed from 00e01540
pub fn hkx_vertex_vector_data_channel_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9300;
    RECORD
}

// Typed from 00e01580
pub fn hkx_vertex_selection_channel_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9358;
    RECORD
}

// Typed from 00e015c0
pub fn hkx_vertex_int_data_channel_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_93ac;
    RECORD
}

// Typed from 00e01670
pub fn hkx_vertex_float_data_channel_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_943c;
    RECORD
}

// Typed from 00e016b0
pub fn hkx_triangle_selection_channel_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9494;
    RECORD
}

// Typed from 00e018f0
pub fn hkx_sparsely_animated_string_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9614;
    RECORD
}

// Typed from 00e01a00
pub fn hkx_sparsely_animated_int_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_350c;
    RECORD
}

// Typed from 00e01a40
pub fn hkx_sparsely_animated_bool_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_96c8;
    RECORD
}

// Typed from 00e01b20
pub fn hkx_skin_binding_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_977c;
    RECORD
}

// Typed from 00e01f60
pub fn hkx_mesh_section_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9b7c;
    RECORD
}

// Typed from 00e02370
pub fn hkx_light_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9e74;
    RECORD
}

// Typed from 00e023b0
pub fn hkx_index_buffer_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9f48;
    RECORD
}

// Typed from 00e02490
pub fn hkx_edge_selection_channel_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9fa4;
    RECORD
}

// Typed from 00e024d0
pub fn hkx_camera_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_a0a4;
    RECORD
}

// Typed from 00e02510
pub fn hkx_attribute_holder_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_310c;
    RECORD
}

// Typed from 00e02550
pub fn hkx_animated_vector_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_a10c;
    RECORD
}

// Typed from 00e02590
pub fn hkx_animated_quaternion_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_a154;
    RECORD
}

// Typed from 00e02640
pub fn hkx_animated_matrix_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_a188;
    RECORD
}

// Typed from 00e026f0
pub fn hkx_animated_float_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_a1ac;
    RECORD
}

// Typed from 00e027a0
pub fn hk_ostream_get_metadata(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_9314;
    RECORD
}

// Typed from 00c69230
pub fn bhk_world_q_cinfo_size(_e: &mut Engine, _this: Ptr) -> u32 {
    0xf0
}

// Typed from 00c90e30
#[allow(clippy::too_many_arguments)]
pub fn return_zero_3(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
    _unused_8: u32,
    _unused_9: u32,
) -> u32 {
    0
}

// Typed from 00c9a420
pub fn return_false(_e: &mut Engine, _this: u32, _unused_1: u32) -> bool {
    false
}

// Typed from 00c9e1a0
pub fn return_constant_5(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0x30
}

// Typed from 00ca3550
pub fn hk_packed_ni_tri_strips_shape_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x17
}

// Typed from 00ca98f0
pub fn bhkmalleableconstraint_return_constant(_e: &mut Engine) -> u8 {
    0xff
}

// Typed from 00cb1570
pub fn hk_stream_reader_set_mark(_e: &mut Engine, _this: Ptr, _unused_0: u32) -> u32 {
    1
}

// Typed from 00cb1580
pub fn hk_stream_reader_rewind_to_mark(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00cb1590
pub fn hk_stream_reader_seek(_e: &mut Engine, _this: Ptr, _unused_0: u32, _unused_1: u32) -> u32 {
    1
}

// Typed from 00cb15d0
pub fn hk_stream_writer_seek(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    1
}

// Typed from 00cbc440
pub fn hkmemorysystem_return_1(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    1
}

// Typed from 00cbe230
pub fn hkp_hinge_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00cbf270
pub fn hk_memory_allocator_can_alloc_total(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> bool {
    true
}

// Typed from 00cc9dc0
pub fn bhk_mopp_bv_tree_shape_q_cinfo_size(_e: &mut Engine) -> u32 {
    0x10
}

// Typed from 00cd0730
pub fn hk_free_list_memory_system_get_memory_snapshot(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) -> u32 {
    1
}

// Typed from 00cd2930
pub fn hkp_world_object_set_shape(_e: &mut Engine, _this: Ptr, _unused_0: u32) -> u32 {
    1
}

// Typed from 00cd8050
pub fn hkp_sphere_shape_get_num_collision_spheres_impl(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00cd87f0
pub fn return_constant_6(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0x20
}

// Typed from 00cdf6b0
pub fn hkp_malleable_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xd
}

// Typed from 00cf2460
pub fn hkp_aabb_phantom_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d043d0
pub fn hk_job_queue_return_zero(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    0
}

// Typed from 00d043e0
pub fn hk_job_queue_return_1(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    1
}

// Typed from 00d10ac0
pub fn get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d1f1d0
pub fn hkp_shape_container_get_collision_filter_info(
    _e: &mut Engine,
    _this: Ptr,
    _key: u32,
) -> u32 {
    0
}

// Typed from 00d1f220
pub fn hkp_simple_shape_phantom_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00d22d60
pub fn return_constant_7(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0x40
}

// Typed from 00d26390
pub fn return_zero_4(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d26440
pub fn return_zero_5(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00d2b8b0
pub fn hk_socket_return_1(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    1
}

// Typed from 00d46c90
pub fn hkarraystreamwriter_returns_true(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    1
}

// Typed from 00d4dec0
pub fn hkp_breakable_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xc
}

// Typed from 00d52fb0
pub fn hkp_hinge_limits_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x12
}

// Typed from 00d53c90
pub fn hkp_ball_socket_chain_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x65
}

// Typed from 00d54280
pub fn hkp_ball_and_socket_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d571b0
pub fn hkp_cylinder_shape_get_num_collision_spheres_impl(_e: &mut Engine, _this: Ptr) -> u32 {
    0x12
}

// Typed from 00d584f0
pub fn return_constant_8(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0x60
}

// Typed from 00d5e0d0
pub fn return_zero_6(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d5e0e0
pub fn return_zero_7(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00d5e880
pub fn hk_solver_allocator_block_alloc(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00d847b0
pub fn point_to_plane_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xe
}

// Typed from 00d927f0
pub fn hkp_simple_contact_constraint_data_get_solver_results(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) -> u32 {
    0
}

// Typed from 00d92810
pub fn hkp_simple_contact_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xb
}

// Typed from 00d9fb70
pub fn hkp_default_toi_resource_mgr_resources_depleted(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00d9fb80
pub fn hkp_default_toi_resource_mgr_cannot_solve(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) -> u32 {
    0
}

// Typed from 00da2b20
pub fn hk_stack_tracer_get_stack_trace(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    0
}

// Typed from 00dba5b0
pub fn hk_serialize_deprecated_save_xml_packfile(
    _e: &mut Engine,
    _this: u32,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> u32 {
    1
}

// Typed from 00dba5c0
pub fn hk_serialize_deprecated_is_loadable(_e: &mut Engine, _this: u32, _unused_0: u32) -> u32 {
    0
}

// Typed from 00dbb120
pub fn hk_data_world_native_new_class(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00dbb130
pub fn hk_data_world_native_new_array(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    0
}

// Typed from 00dbba40
pub fn hkdataobjectnative_return_zero(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u64 {
    0
}

// Typed from 00dceb80
pub fn hkp_physics_system_with_contacts_clone(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00deefc0
pub fn pulley_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xf
}

// Typed from 00e04e50
pub fn hk_object_resource_get_name(_e: &mut Engine) -> u32 {
    0
}

// Typed from 00e063d0
pub fn hkp_constraint_chain_instance_action_clone(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) -> Ptr {
    Ptr::NULL
}

// Typed from 00e09620
pub fn hkpmoppdefaultassembler_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0d
}

// Typed from 00e3af30
pub fn hkp_stiff_spring_chain_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x64
}

// Typed from 00e3b5b0
pub fn hkp_rotational_constraint_data_get_type(_e: &mut Engine) -> u32 {
    0x10
}

// Typed from 00e3b670
pub fn powered_chain_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x66
}

// Typed from 00e3c9d0
pub fn return_constant_10(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0xf0
}

// Typed from 00e3ca00
pub fn return_zero_8(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00e49030
pub fn return_zero_9(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00e60670
pub fn return_zero_10(_e: &mut Engine) -> u32 {
    0
}

// Typed from 00c6c760
pub fn empty_callback_1(
    _e: &mut Engine,
    _this: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00c9e390
pub fn hkp_phantom_callback_shape_cast_ray_with_collector_impl(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
}

// Typed from 00cbbff0
pub fn hk_memory_system_garbage_collect(_e: &mut Engine, _this: Ptr) {}

// Typed from 00cd3b00
pub fn hkp_character_state_enter_state(
    _e: &mut Engine,
    _this: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00cd3b10
pub fn hkp_character_state_leave_state(
    _e: &mut Engine,
    _this: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00cf2f90
pub fn entity_added_callback(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00cf2fa0
pub fn entity_deleted_callback(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00cfb060
pub fn empty_callback_2(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00cfc580
pub fn empty_callback_3(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00d02200
pub fn assert_there_is_no_collision_information_for_agent(
    _e: &mut Engine,
    _this: Ptr,
    _agent: u32,
) {
}

// Typed from 00d02210
pub fn assert_there_is_no_collision_information_for_entities(
    _e: &mut Engine,
    _this: Ptr,
    _first: u32,
    _second: u32,
    _third: u32,
) {
}

// Typed from 00d05db0
pub fn empty_callback_4(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d05de0
pub fn empty_callback_5(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d07120
pub fn hkpsimulationisland_empty_callback(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d08370
pub fn empty_callback_6(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d08380
pub fn empty_callback_7(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d0a2a0
pub fn empty_callback_8(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d0b520
pub fn empty_callback_9(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d0bc50
pub fn hkp_continuous_simulation_assert_there_is_no_collision_information_for_entities(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
}

// Typed from 00d0bcf0
pub fn hkp_continuous_simulation_assert_there_is_no_collision_information_for_agent(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00d10760
pub fn empty_callback_10(_e: &mut Engine) {}

// Typed from 00d10770
pub fn empty_callback_11(_e: &mut Engine) {}

// Typed from 00d10780
pub fn empty_callback_12(_e: &mut Engine) {}

// Typed from 00d10ff0
pub fn check_determinism(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d1dec0
pub fn hkp_keyframed_rigid_motion_set_mass(_e: &mut Engine, _this: Ptr, _unused_0: u32) {}

// Typed from 00d1ded0
pub fn hkp_keyframed_rigid_motion_set_mass_inv(_e: &mut Engine, _this: Ptr, _unused_0: u32) {}

// Typed from 00d1dee0
pub fn hkp_keyframed_rigid_motion_set_inertia_local(_e: &mut Engine, _this: Ptr, _unused_0: u32) {}

// Typed from 00d1def0
pub fn hkp_keyframed_rigid_motion_set_inertia_inv_local(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
) {
}

// Typed from 00d1df00
pub fn hkp_keyframed_rigid_motion_apply_linear_impulse(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
) {
}

// Typed from 00d1df10
pub fn hkp_keyframed_rigid_motion_apply_point_impulse(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00d1df20
pub fn hkp_keyframed_rigid_motion_apply_angular_impulse(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
) {
}

// Typed from 00d1df30
pub fn hkp_keyframed_rigid_motion_apply_force(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00d1df40
pub fn hkp_keyframed_rigid_motion_apply_force_ov2(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d1df50
pub fn hkp_keyframed_rigid_motion_apply_torque(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00d1df60
pub fn hkp_keyframed_rigid_motion_set_step_position(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00d1e130
pub fn hkp_fixed_rigid_motion_set_step_position(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d1e140
pub fn hkp_fixed_rigid_motion_set_linear_velocity(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d1e150
pub fn hkp_fixed_rigid_motion_set_angular_velocity(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d1f100
pub fn empty_callback_13(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00d1f120
pub fn empty_callback_14(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00d1f170
pub fn empty_callback_15(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00d1fa10
pub fn empty_callback_16(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d213f0
pub fn hkpshapecollection_empty_callback_1(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d21400
pub fn hkpshapecollection_empty_callback_2(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d21d00
#[allow(clippy::too_many_arguments)]
pub fn hkpconstraintatom_empty_callback(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00d22db0
pub fn hk_display_capsule_get_wireframe_geometry(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d39090
pub fn empty_callback_17(_e: &mut Engine) {}

// Typed from 00d3dd00
pub fn hkpspheretriangleagent_empty_callback(
    _e: &mut Engine,
    _this: Ptr,
    _a: u32,
    _b: u32,
    _c: u32,
    _d: u32,
) {
}

// Typed from 00d3fde0
pub fn empty_callback_18(_e: &mut Engine) {}

// Typed from 00d42700
pub fn hkp_phantom_agent_process_collision(
    _e: &mut Engine,
    _this: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00d42750
pub fn hkp_phantom_agent_get_closest_points(
    _e: &mut Engine,
    _this: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00d42760
pub fn hkpphantomagent_empty_callback(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
}

// Typed from 00d42770
pub fn hkp_phantom_agent_linear_cast(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00d42780
pub fn empty_callback_19(_e: &mut Engine) {}

// Typed from 00d4b150
pub fn empty_callback_20(_e: &mut Engine) {}

// Typed from 00d4b290
pub fn empty_callback_21(_e: &mut Engine) {}

// Typed from 00d4b2b0
pub fn empty_callback_22(_e: &mut Engine) {}

// Typed from 00d4b360
pub fn empty_callback_23(_e: &mut Engine) {}

// Typed from 00d4b370
pub fn empty_callback_24(_e: &mut Engine) {}

// Typed from 00d4bef0
pub fn empty_callback_25(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00d58500
pub fn hk_display_cylinder_get_wireframe_geometry(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d5e890
pub fn hk_solver_allocator_block_free(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) {
}

// Typed from 00d5fab0
pub fn hk_free_list_allocator_reserve_pages_from_system_memory(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00d6add0
pub fn empty_callback_26(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00d87bd0
pub fn empty_callback_27(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d87be0
pub fn empty_callback_28(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d88300
pub fn shutdown_solver(_e: &mut Engine) {}

// Typed from 00d892d0
pub fn hk_solve_upload(_e: &mut Engine) {}

// Typed from 00da0600
pub fn empty_callback_29(_e: &mut Engine) {}

// Typed from 00da0620
pub fn empty_callback_30(_e: &mut Engine) {}

// Typed from 00da0640
pub fn empty_callback_31(_e: &mut Engine) {}

// Typed from 00da0650
pub fn empty_callback_32(_e: &mut Engine) {}

// Typed from 00da0960
pub fn hkp_material_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0980
pub fn hkp_material_finish_loaded_object(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00da0990
pub fn hk_range_real_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da09b0
pub fn hk_range_int32_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da09d0
pub fn hk_ui_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da09f0
pub fn hk_gizmo_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a10
pub fn hk_modeler_node_type_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a30
pub fn hk_link_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a50
pub fn hk_semantics_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a70
pub fn hk_description_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a90
pub fn hk_array_type_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0ab0
pub fn hk_data_object_type_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0ad0
pub fn hk_documentation_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da2da0
pub fn empty_callback_33(_e: &mut Engine) {}

// Typed from 00dabe80
pub fn hkp_gsk_base_agent_process_collision(
    _e: &mut Engine,
    _unused_this: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00dccb20
pub fn empty_callback_34(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dccb40
pub fn empty_callback_35(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dcee70
pub fn hk_load_velocity_accumulators(_e: &mut Engine, _unused_1: u32) {}

// Typed from 00dd4b00
/// The MOPP compiler supplies its receiver. The empty body also accepts calls without it.
pub fn empty_callback_36(_e: &mut Engine, _compiler: engine_core::abi::Unread) {}

// Typed from 00dd51e0
pub fn hkp_mopp_shape_mediator_set_splitting_plane_directions(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00de1d10
pub fn hk_display_convex_build_geometry(_e: &mut Engine, _this: Ptr) {}

// Typed from 00de8140
pub fn empty_callback_37(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8160
pub fn empty_callback_38(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8180
pub fn empty_callback_39(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de81c0
pub fn empty_callback_40(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de81e0
pub fn empty_callback_41(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8200
pub fn empty_callback_42(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8220
pub fn empty_callback_43(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8240
pub fn empty_callback_44(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8260
pub fn empty_callback_45(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8280
pub fn empty_callback_46(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de82a0
pub fn empty_callback_47(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de82c0
pub fn empty_callback_48(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de82e0
pub fn empty_callback_49(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8300
pub fn empty_callback_50(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8320
pub fn empty_callback_51(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8340
pub fn empty_callback_52(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8360
pub fn empty_callback_53(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8380
pub fn empty_callback_54(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de83a0
pub fn empty_callback_55(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de83c0
pub fn empty_callback_56(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de83e0
pub fn empty_callback_57(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8400
pub fn empty_callback_58(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8420
pub fn empty_callback_59(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8440
pub fn empty_callback_60(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8460
pub fn empty_callback_61(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8480
pub fn empty_callback_62(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de84a0
pub fn empty_callback_63(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de84c0
pub fn empty_callback_64(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de84e0
pub fn empty_callback_65(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8500
pub fn empty_callback_66(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8520
pub fn empty_callback_67(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8540
pub fn empty_callback_68(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8590
pub fn empty_callback_69(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de85a0
pub fn empty_callback_70(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de85b0
pub fn empty_callback_71(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de85c0
pub fn empty_callback_72(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de85d0
pub fn empty_callback_73(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de85e0
pub fn empty_callback_74(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de85f0
pub fn empty_callback_75(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8600
pub fn empty_callback_76(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8610
pub fn empty_callback_77(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8620
pub fn empty_callback_78(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8630
pub fn empty_callback_79(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8640
pub fn empty_callback_80(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8650
pub fn empty_callback_81(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8660
pub fn empty_callback_82(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8670
pub fn empty_callback_83(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8680
pub fn empty_callback_84(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8690
pub fn empty_callback_85(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de86a0
pub fn empty_callback_86(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de86b0
pub fn empty_callback_87(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de86c0
pub fn empty_callback_88(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de86d0
pub fn empty_callback_89(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de86e0
pub fn empty_callback_90(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de86f0
pub fn empty_callback_91(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8700
pub fn empty_callback_92(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8710
pub fn empty_callback_93(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8720
pub fn empty_callback_94(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8730
pub fn empty_callback_95(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8740
pub fn empty_callback_96(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8760
pub fn empty_callback_97(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00df3160
pub fn hk_kd_tree_builder_sparse_writer_flush(_e: &mut Engine, _this: Ptr) {}

// Typed from 00df64a0
pub fn empty_callback_98(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00df6540
pub fn empty_callback_99(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb250
pub fn hkp_vehicle_suspension_suspension_wheel_parameters_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfb350
pub fn hk_mesh_section_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb370
pub fn hk_mesh_section_cinfo_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb4b0
pub fn hka_key_frame_hierarchy_utility_control_data_finish_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00dfb4c0
pub fn hka_key_frame_hierarchy_utility_control_data_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfb4e0
pub fn hka_key_frame_hierarchy_utility_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb500
pub fn hka_wavelet_compressed_animation_compression_params_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfb520
pub fn hka_wavelet_compressed_animation_quantization_format_finish_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00dfb530
pub fn hka_wavelet_compressed_animation_quantization_format_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfb850
pub fn empty_callback_100(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb870
pub fn empty_callback_101(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb910
pub fn empty_callback_102(_e: &mut Engine) {}

// Typed from 00dfb930
pub fn empty_callback_103(_e: &mut Engine) {}

// Typed from 00dfb9c0
pub fn empty_callback_104(_e: &mut Engine) {}

// Typed from 00dfbab0
pub fn empty_callback_105(_e: &mut Engine) {}

// Typed from 00dfbb00
pub fn empty_callback_106(_e: &mut Engine) {}

// Typed from 00dfbb10
pub fn empty_callback_107(_e: &mut Engine) {}

// Typed from 00dfbcb0
pub fn empty_callback_108(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfbdb0
pub fn empty_callback_109(_e: &mut Engine) {}

// Typed from 00dfbe80
pub fn hkp_vehicle_friction_description_axis_description_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfbea0
pub fn hkp_vehicle_friction_description_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfbec0
pub fn hkp_vehicle_friction_status_axis_status_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfbee0
pub fn hkp_vehicle_friction_status_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfbf00
pub fn hkp_vehicle_friction_status_finish_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00dfbf10
pub fn hkp_vehicle_default_suspension_wheel_spring_suspension_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfc020
pub fn empty_callback_110(_e: &mut Engine) {}

// Typed from 00dfc0f0
pub fn empty_callback_111(_e: &mut Engine) {}

// Typed from 00dfc210
pub fn empty_callback_112(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfc270
pub fn empty_callback_113(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfc3c0
pub fn empty_callback_114(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfc3d0
pub fn empty_callback_115(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfc430
pub fn empty_callback_116(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfc4c0
pub fn empty_callback_117(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfc4e0
pub fn empty_callback_118(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfc570
pub fn empty_callback_119(_e: &mut Engine) {}

// Typed from 00dfc580
pub fn empty_callback_120(_e: &mut Engine) {}

// Typed from 00dfc5a0
pub fn empty_callback_121(_e: &mut Engine) {}

// Typed from 00dfc5c0
pub fn empty_callback_122(_e: &mut Engine) {}

// Typed from 00dfc5e0
pub fn empty_callback_123(_e: &mut Engine) {}

// Typed from 00dfc640
pub fn empty_callback_124(_e: &mut Engine) {}

// Typed from 00dfc650
pub fn empty_callback_125(_e: &mut Engine) {}

// Typed from 00dfc670
pub fn empty_callback_126(_e: &mut Engine) {}

// Typed from 00dfc6b0
pub fn empty_callback_127(_e: &mut Engine) {}

// Typed from 00dfc6e0
pub fn empty_callback_128(_e: &mut Engine) {}

// Typed from 00dfc720
pub fn empty_callback_129(_e: &mut Engine) {}

// Typed from 00dfc750
pub fn empty_callback_130(_e: &mut Engine) {}

// Typed from 00dfc7d0
pub fn empty_callback_131(_e: &mut Engine) {}

// Typed from 00dfc8b0
pub fn empty_callback_132(_e: &mut Engine) {}

// Typed from 00dfc8f0
pub fn empty_callback_133(_e: &mut Engine) {}

// Typed from 00dfc920
pub fn empty_callback_134(_e: &mut Engine) {}

// Typed from 00dfc960
pub fn empty_callback_135(_e: &mut Engine) {}

// Typed from 00dfc9b0
pub fn empty_callback_136(_e: &mut Engine) {}

// Typed from 00dfc9f0
pub fn empty_callback_137(_e: &mut Engine) {}

// Typed from 00dfca40
pub fn empty_callback_138(_e: &mut Engine) {}

// Typed from 00dfca80
pub fn empty_callback_139(_e: &mut Engine) {}

// Typed from 00dfcab0
pub fn empty_callback_140(_e: &mut Engine) {}

// Typed from 00dfcaf0
pub fn empty_callback_141(_e: &mut Engine) {}

// Typed from 00dfcb20
pub fn empty_callback_142(_e: &mut Engine) {}

// Typed from 00dfcba0
pub fn empty_callback_143(_e: &mut Engine) {}

// Typed from 00dfcbe0
pub fn empty_callback_144(_e: &mut Engine) {}

// Typed from 00dfcc10
pub fn empty_callback_145(_e: &mut Engine) {}

// Typed from 00dfcc50
pub fn empty_callback_146(_e: &mut Engine) {}

// Typed from 00dfcc80
pub fn empty_callback_147(_e: &mut Engine) {}

// Typed from 00dfccc0
pub fn empty_callback_148(_e: &mut Engine) {}

// Typed from 00dfccf0
pub fn empty_callback_149(_e: &mut Engine) {}

// Typed from 00dfcd30
pub fn empty_callback_150(_e: &mut Engine) {}

// Typed from 00dfcd60
pub fn empty_callback_151(_e: &mut Engine) {}

// Typed from 00dfcdc0
pub fn empty_callback_152(_e: &mut Engine) {}

// Typed from 00dfce40
pub fn empty_callback_153(_e: &mut Engine) {}

// Typed from 00dfce80
pub fn empty_callback_154(_e: &mut Engine) {}

// Typed from 00dfceb0
pub fn empty_callback_155(_e: &mut Engine) {}

// Typed from 00dfced0
pub fn empty_callback_156(_e: &mut Engine) {}

// Typed from 00dfcee0
pub fn empty_callback_157(_e: &mut Engine) {}

// Typed from 00dfd0b0
pub fn empty_callback_158(_e: &mut Engine) {}

// Typed from 00dfd1a0
pub fn empty_callback_159(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd220
pub fn empty_callback_160(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd2b0
pub fn empty_callback_161(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd340
pub fn empty_callback_162(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfd350
pub fn empty_callback_163(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfd4d0
pub fn empty_callback_164(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd4f0
pub fn empty_callback_165(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd510
pub fn empty_callback_166(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfd520
pub fn empty_callback_167(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfd530
pub fn empty_callback_168(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd550
pub fn empty_callback_169(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd660
pub fn empty_callback_170(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfd960
pub fn empty_callback_171(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfddb0
pub fn hk_packfile_section_header_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfddd0
pub fn hk_packfile_header_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfddf0
pub fn hk_trace_stream_title_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfde60
pub fn hk_swept_transform_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfde80
pub fn hk_sphere_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfdea0
pub fn hk_motion_state_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfdf20
pub fn hk_monitor_stream_frame_info_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe080
pub fn hk_geometry_triangle_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe0b0
pub fn hk_geometry_finish_loaded_object(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfe0d0
pub fn hk_custom_attributes_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe0f0
pub fn hk_custom_attributes_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe110
pub fn hk_contact_point_material_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe130
pub fn hk_contact_point_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe150
pub fn hk_color_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe170
pub fn hk_class_member_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe190
pub fn hk_class_enum_item_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe1b0
pub fn hk_class_enum_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe1d0
pub fn hk_class_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe200
pub fn hk_bit_field_finish_loaded_object(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00e04e60
pub fn hk_object_resource_get_imports_exports(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00e063c0
pub fn hkp_constraint_chain_instance_action_apply_action(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
) {
}

// Typed from 00e06480
pub fn hkp_mopp_code_generator_validate_jump_commands(_e: &mut Engine, _this: Ptr) {}

// Typed from 00e0af40
pub fn hk_display_sphere_get_wireframe_geometry(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00e2f270
pub fn hka_animation_clear_all_cache_keys(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00e360e0
pub fn empty_callback_172(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00e3c600
pub fn hkp_multi_ray_shape_cast_ray_with_collector_impl(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
}

// Typed from 00e467c0
pub fn empty_callback_173(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00e46e70
pub fn empty_callback_174(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00e4a020
pub fn hk_memory_mesh_shape_unlock_section(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00e52f10
pub fn signedquaternion_empty_callback_1(_e: &mut Engine) {}

// Typed from 00e52f20
pub fn signedquaternion_empty_callback_2(_e: &mut Engine) {}

// Typed from 00e52f30
pub fn signedquaternion_empty_callback_3(_e: &mut Engine) {}

// Typed from 00e5cee0
pub fn empty_callback_175(_e: &mut Engine) {}

// Typed from 00cf6980
pub fn hk_referenced_object_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d1f150
pub fn hkp_entity_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d48330
pub fn hkp_physics_data_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d49510
pub fn hkp_rigid_body_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d49580
pub fn hkp_storage_sampled_height_field_shape_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4b190
pub fn hkp_storage_extended_mesh_shape_mesh_subpart_storage_cleanup_loaded(
    e: &mut Engine,
    object: Ptr,
) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4b1f0
pub fn hkp_storage_extended_mesh_shape_shape_subpart_storage_cleanup_loaded(
    e: &mut Engine,
    object: Ptr,
) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4b250
pub fn hkp_storage_extended_mesh_shape_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4b320
pub fn hkp_extended_mesh_shape_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4be50
pub fn hkp_storage_mesh_shape_subpart_storage_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4beb0
pub fn hkp_storage_mesh_shape_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4bf30
pub fn hkp_mesh_shape_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d6adf0
pub fn hkp_constraint_instance_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d6aeb0
pub fn hkp_world_cinfo_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00da0720
pub fn hk_local_frame_group_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00da0740
pub fn hk_simple_local_frame_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00da08a0
pub fn hkp_keyframed_rigid_motion_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00da08c0
pub fn hkp_max_size_motion_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00da0af0
pub fn hkp_single_shape_container_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00db7c00
pub fn hkp_physics_system_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dced30
pub fn hkp_breakable_constraint_data_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00df6460
pub fn hkp_world_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfb270
pub fn hkp_mopp_bv_tree_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfb3f0
pub fn hk_memory_resource_handle_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfb450
pub fn hk_memory_resource_container_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfb550
pub fn hka_wavelet_compressed_animation_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfb890
pub fn hka_spline_compressed_animation_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfb9a0
pub fn hka_skeleton_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfba70
pub fn hka_mesh_binding_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfbb30
pub fn hka_delta_compressed_animation_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfbcd0
pub fn hkp_vehicle_linear_cast_wheel_collide_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfbf30
pub fn hkp_vehicle_default_suspension_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc040
pub fn hkp_vehicle_default_brake_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfc110
pub fn hkp_vehicle_data_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfc230
pub fn hkp_tyremarks_wheel_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc250
pub fn hkp_tyremarks_info_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc380
pub fn hkp_serialized_agent_nn_entry_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfc450
pub fn hkp_serialized_display_rb_transforms_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfc500
pub fn hkp_powered_chain_mapper_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfc600
pub fn hkp_mopp_code_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc690
pub fn hkp_wheel_constraint_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc700
pub fn hkp_stiff_spring_constraint_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc790
pub fn hkp_stiff_spring_chain_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc7f0
pub fn hkp_simple_shape_phantom_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc8d0
pub fn hkp_rotational_constraint_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc940
pub fn hkp_ragdoll_limits_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc9d0
pub fn hkp_ragdoll_constraint_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfca60
pub fn hkp_pulley_constraint_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcad0
pub fn hkp_prismatic_constraint_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcb60
pub fn hkp_powered_chain_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcbc0
pub fn hkp_point_to_plane_constraint_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcc30
pub fn hkp_limited_hinge_constraint_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcca0
pub fn hkp_hinge_limits_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcd10
pub fn hkp_hinge_constraint_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfce00
pub fn hkp_ball_socket_chain_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfce60
pub fn hkp_ball_and_socket_constraint_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcf00
pub fn hkp_simple_mesh_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd0d0
pub fn hkp_multi_ray_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd1c0
pub fn hkp_list_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd240
pub fn hkp_convex_vertices_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd2e0
pub fn hkp_compressed_mesh_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd620
pub fn hkx_vertex_buffer_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd7a0
pub fn hkx_node_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd940
pub fn hkx_material_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfda70
pub fn hkx_environment_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfdb00
pub fn hkx_enum_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfdb20
pub fn hkx_sparsely_animated_enum_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfde10
pub fn hk_trace_stream_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfdf50
pub fn hk_monitor_stream_color_table_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfe270
pub fn hka_ragdoll_instance_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfe2b0
pub fn hka_skeleton_mapper_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfe320
pub fn hka_interleaved_uncompressed_animation_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfe430
pub fn hka_footstep_analysis_info_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfe470
pub fn hka_footstep_analysis_info_container_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfe6e0
pub fn hka_animation_container_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfe970
pub fn hka_animation_binding_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfeaa0
pub fn hkp_vehicle_ray_cast_wheel_collide_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfeb40
pub fn hkp_vehicle_ray_cast_batching_manager_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfebb0
pub fn hkp_vehicle_manager_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfebf0
pub fn hkp_vehicle_linear_cast_batching_manager_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfec30
pub fn hkp_vehicle_driver_input_analog_status_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfec50
pub fn hkp_vehicle_default_analog_driver_input_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfecb0
pub fn hkp_vehicle_default_velocity_damper_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfecf0
pub fn hkp_vehicle_default_transmission_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfede0
pub fn hkp_vehicle_default_steering_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfee80
pub fn hkp_vehicle_default_engine_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfeec0
pub fn hkp_vehicle_default_aerodynamics_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfef00
pub fn hkp_reject_chassis_listener_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfef80
pub fn hkp_spring_action_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfefd0
pub fn hkp_serialized_display_marker_list_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dff0b0
pub fn hkp_serialized_display_marker_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff120
pub fn hkp_reorient_action_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff190
pub fn hkp_projectile_gun_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff1d0
pub fn hkp_physics_system_with_contacts_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff250
pub fn hkp_mouse_spring_action_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff300
pub fn hkp_mounted_ball_gun_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff370
pub fn hkp_motor_action_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff3c0
pub fn hkp_group_collision_filter_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff4e0
pub fn hkp_gravity_gun_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff540
pub fn hkp_first_person_gun_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff580
pub fn hkp_display_binding_data_rigid_body_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff5a0
pub fn hkp_display_binding_data_physics_system_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff5c0
pub fn hkp_display_binding_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff9e0
pub fn hkp_dashpot_action_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dffa30
pub fn hkp_constrained_system_filter_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dffba0
pub fn hkp_ball_gun_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dffc10
pub fn hkp_angular_dashpot_action_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dffc60
pub fn hkp_convex_piece_stream_data_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dffd80
pub fn hkp_velocity_constraint_motor_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dffdc0
pub fn hkp_thin_box_motion_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dffe20
pub fn hkp_spring_damper_constraint_motor_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dffe60
pub fn hkp_sphere_motion_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dffec0
pub fn hkp_position_constraint_motor_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfff00
pub fn hkp_point_to_path_constraint_data_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfff60
pub fn hkp_malleable_constraint_data_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfffc0
pub fn hkp_linear_parametric_curve_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e000a0
pub fn hkp_generic_constraint_data_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00100
pub fn hkp_fixed_rigid_motion_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00160
pub fn hkp_default_world_memory_watch_dog_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e001a0
pub fn hkp_constraint_chain_instance_action_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00220
pub fn hkp_constraint_chain_instance_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e002d0
pub fn hkp_character_motion_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00330
pub fn hkp_callback_constraint_motor_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00370
pub fn hkp_caching_shape_phantom_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00430
pub fn hkp_box_motion_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00490
pub fn hkp_aabb_phantom_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00550
pub fn hkp_triangle_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e005b0
pub fn hkp_tri_sampled_height_field_collection_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00670
pub fn hkp_tri_sampled_height_field_bv_tree_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00720
pub fn hkp_transform_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00790
pub fn hkp_sphere_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e007f0
pub fn hkp_shape_info_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00930
pub fn hkp_remove_terminals_mopp_modifier_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e009c0
pub fn hkp_plane_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00a20
pub fn hkp_null_collision_filter_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00ae0
pub fn hkp_multi_sphere_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00b40
pub fn hkp_group_filter_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00c70
pub fn hkp_fast_mesh_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00cf0
pub fn hkp_default_convex_list_filter_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00d30
pub fn hkp_cylinder_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00d90
pub fn hkp_convex_vertices_connectivity_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00e70
pub fn hkp_convex_translate_shape_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e00ee0
pub fn hkp_convex_transform_shape_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e00f50
pub fn hkp_convex_piece_mesh_shape_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01050
pub fn hkp_convex_list_shape_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e010c0
pub fn hkp_compressed_sampled_height_field_shape_cleanup_loaded(
    e: &mut Engine,
    object: Ptr,
) -> u32 {
    cleanup(e, object)
}

// Typed from 00e011f0
pub fn hkp_collision_filter_list_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e01320
pub fn hkp_capsule_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e01380
pub fn hkp_bv_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e013f0
pub fn hkp_box_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e01450
pub fn hk_memory_mesh_shape_cleanup_loaded(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e01510
pub fn hkx_vertex_vector_data_channel_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01550
pub fn hkx_vertex_selection_channel_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01590
pub fn hkx_vertex_int_data_channel_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01640
pub fn hkx_vertex_float_data_channel_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01680
pub fn hkx_triangle_selection_channel_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e016c0
pub fn hkx_texture_inplace_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e018c0
pub fn hkx_sparsely_animated_string_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e019d0
pub fn hkx_sparsely_animated_int_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01a10
pub fn hkx_sparsely_animated_bool_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01af0
pub fn hkx_skin_binding_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01cd0
pub fn hkx_node_selection_set_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01e00
pub fn hkx_mesh_user_channel_info_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01e40
pub fn hkx_mesh_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01f30
pub fn hkx_mesh_section_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e020e0
pub fn hkx_material_shader_set_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02120
pub fn hkx_material_shader_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02260
pub fn hkx_material_effect_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02340
pub fn hkx_light_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02380
pub fn hkx_index_buffer_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02460
pub fn hkx_edge_selection_channel_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e024a0
pub fn hkx_camera_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e024e0
pub fn hkx_attribute_holder_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02520
pub fn hkx_animated_vector_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02560
pub fn hkx_animated_quaternion_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02610
pub fn hkx_animated_matrix_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e026c0
pub fn hkx_animated_float_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02720
pub fn hk_align_scene_to_node_options_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02760
pub fn hk_ostream_cleanup_loaded(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_9220, bhk_world_get_rtti(Ptr) -> u32),
        entry!(0x00c6_9230, bhk_world_q_cinfo_size(Ptr) -> u32),
        entry!(0x00c6_b940, bhk_ni_collision_object_get_rtti() -> u32),
        entry!(0x00c6_c760, empty_callback_1(Ptr, u32, u32, u32)),
        entry!(0x00c7_fa60, bhk_stiff_spring_constraint_get_rtti() -> u32),
        entry!(0x00c8_7c80, bhk_ref_object_get_rtti() -> u32),
        entry!(0x00c8_8370, weapon_object_get_rtti() -> u32),
        entry!(0x00c8_8400, bhk_limited_hinge_constraint_get_rtti() -> u32),
        entry!(0x00c8_a790, bhk_binary_action_get_rtti() -> u32),
        entry!(0x00c9_03d0, hkreferencedobject_get_metadata() -> u32),
        entry!(0x00c9_0e30, return_zero_3(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00c9_a420, return_false(u32, u32) -> bool),
        entry!(0x00c9_e1a0, return_constant_5(Ptr, u32, u32) -> u32),
        entry!(0x00c9_e390, hkp_phantom_callback_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)),
        entry!(0x00ca_34b0, hk_packed_ni_tri_strips_data_get_rtti() -> u32),
        entry!(0x00ca_3550, hk_packed_ni_tri_strips_shape_get_type(Ptr) -> u32),
        entry!(0x00ca_5300, bhk_packed_ni_tri_strips_shape_get_rtti() -> u32),
        entry!(0x00ca_6600, bhk_ni_tri_strips_shape_get_rtti() -> u32),
        entry!(0x00ca_98f0, bhkmalleableconstraint_return_constant() -> u8),
        entry!(0x00ca_9910, bhk_malleable_constraint_get_rtti() -> u32),
        entry!(0x00cb_1570, hk_stream_reader_set_mark(Ptr, u32) -> u32),
        entry!(0x00cb_1580, hk_stream_reader_rewind_to_mark(Ptr) -> u32),
        entry!(0x00cb_1590, hk_stream_reader_seek(Ptr, u32, u32) -> u32),
        entry!(0x00cb_15d0, hk_stream_writer_seek(Ptr, u32, u32) -> u32),
        entry!(0x00cb_8460, bhk_orient_hinged_body_action_get_rtti() -> u32),
        entry!(0x00cb_9250, bhk_force_controller_get_rtti() -> u32),
        entry!(0x00cb_9b50, bhk_ball_and_socket_constraint_get_rtti() -> u32),
        entry!(0x00cb_9c00, bhk_ragdoll_constraint_get_rtti() -> u32),
        entry!(0x00cb_a1c0, bhk_ragdoll_template_data_get_rtti() -> u32),
        entry!(0x00cb_af80, bhk_ragdoll_template_get_rtti() -> u32),
        entry!(0x00cb_b8a0, hkp_unary_action_get_class_type() -> u32),
        entry!(0x00cb_bff0, hk_memory_system_garbage_collect(Ptr)),
        entry!(0x00cb_c440, hkmemorysystem_return_1(Ptr, u32, u32) -> u32),
        entry!(0x00cb_e230, hkp_hinge_constraint_data_get_type(Ptr) -> u32),
        entry!(0x00cb_f270, hk_memory_allocator_can_alloc_total(Ptr, u32) -> bool),
        entry!(0x00cc_04c0, hk_ostream_get_class_type() -> u32),
        entry!(0x00cc_0770, hk_array_stream_writer_get_class_type() -> u32),
        entry!(0x00cc_1e30, bhk_extra_data_get_rtti() -> u32),
        entry!(0x00cc_2b30, bhk_spring_action_get_rtti() -> u32),
        entry!(0x00cc_32e0, bhk_motor_action_get_rtti() -> u32),
        entry!(0x00cc_3a20, bhk_dashpot_action_get_rtti() -> u32),
        entry!(0x00cc_5ed0, bhk_ragdoll_limits_constraint_get_rtti() -> u32),
        entry!(0x00cc_74c0, bhk_prismatic_constraint_get_rtti() -> u32),
        entry!(0x00cc_7d70, bhk_fixed_constraint_get_rtti() -> u32),
        entry!(0x00cc_7d90, bhk_generic_constraint_get_rtti() -> u32),
        entry!(0x00cc_84f0, bhk_hinge_limits_constraint_get_rtti() -> u32),
        entry!(0x00cc_9db0, bhk_mopp_bv_tree_shape_get_rtti() -> u32),
        entry!(0x00cc_9dc0, bhk_mopp_bv_tree_shape_q_cinfo_size() -> u32),
        entry!(0x00cc_b130, bhk_plane_shape_get_rtti() -> u32),
        entry!(0x00cc_b150, bhk_height_field_shape_get_rtti() -> u32),
        entry!(0x00cc_b990, bhk_extended_mesh_shape_data_get_rtti() -> u32),
        entry!(0x00cc_bb30, bhk_extended_mesh_shape_get_rtti() -> u32),
        entry!(0x00cd_0730, hk_free_list_memory_system_get_memory_snapshot(Ptr, u32) -> u32),
        entry!(0x00cd_2890, get_metadata_1() -> u32),
        entry!(0x00cd_2930, hkp_world_object_set_shape(Ptr, u32) -> u32),
        entry!(0x00cd_3b00, hkp_character_state_enter_state(Ptr, u32, u32, u32, u32)),
        entry!(0x00cd_3b10, hkp_character_state_leave_state(Ptr, u32, u32, u32, u32)),
        entry!(0x00cd_4b50, hk_matrix3_get_identity() -> u32),
        entry!(0x00cd_8050, hkp_sphere_shape_get_num_collision_spheres_impl(Ptr) -> u32),
        entry!(0x00cd_87f0, return_constant_6(Ptr, u32, u32) -> u32),
        entry!(0x00cd_f6b0, hkp_malleable_constraint_data_get_type(Ptr) -> u32),
        entry!(0x00cf_2460, hkp_aabb_phantom_get_type(Ptr) -> u32),
        entry!(0x00cf_2f90, entity_added_callback(Ptr, u32)),
        entry!(0x00cf_2fa0, entity_deleted_callback(Ptr, u32)),
        entry!(0x00cf_41b0, bhk_position_constraint_motor_get_rtti() -> u32),
        entry!(0x00cf_4ef0, hkp_binary_action_get_class_type() -> u32),
        entry!(0x00cf_6980, hk_referenced_object_cleanup_loaded(Ptr) -> u32),
        entry!(0x00cf_69b0, hk_referenced_object_get_metadata() -> u32),
        entry!(0x00cf_b060, empty_callback_2(u32, u32, u32, u32, u32)),
        entry!(0x00cf_c580, empty_callback_3(Ptr, u32, u32, u32, u32, u32)),
        entry!(0x00cf_dad0, hkp_simple_constraint_contact_mgr_get_class_type() -> u32),
        entry!(0x00d0_2200, assert_there_is_no_collision_information_for_agent(Ptr, u32)),
        entry!(0x00d0_2210, assert_there_is_no_collision_information_for_entities(Ptr, u32, u32, u32)),
        entry!(0x00d0_43d0, hk_job_queue_return_zero(u32, u32, u32, u32) -> u32),
        entry!(0x00d0_43e0, hk_job_queue_return_1(u32, u32, u32, u32) -> u32),
        entry!(0x00d0_5db0, empty_callback_4(Ptr)),
        entry!(0x00d0_5de0, empty_callback_5(Ptr)),
        entry!(0x00d0_7120, hkpsimulationisland_empty_callback(Ptr)),
        entry!(0x00d0_78d0, hkp_simulation_island_get_class_type() -> u32),
        entry!(0x00d0_8370, empty_callback_6(Ptr, u32)),
        entry!(0x00d0_8380, empty_callback_7(Ptr, u32)),
        entry!(0x00d0_a2a0, empty_callback_8(Ptr, u32)),
        entry!(0x00d0_b520, empty_callback_9(Ptr, u32)),
        entry!(0x00d0_bc50, hkp_continuous_simulation_assert_there_is_no_collision_information_for_entities(Ptr, u32, u32, u32)),
        entry!(0x00d0_bcf0, hkp_continuous_simulation_assert_there_is_no_collision_information_for_agent(Ptr, u32)),
        entry!(0x00d1_0760, empty_callback_10()),
        entry!(0x00d1_0770, empty_callback_11()),
        entry!(0x00d1_0780, empty_callback_12()),
        entry!(0x00d1_0790, get_metadata_2() -> u32),
        entry!(0x00d1_07a0, hkp_null_agent_get_null_agent() -> u32),
        entry!(0x00d1_0ac0, get_type(Ptr) -> u32),
        entry!(0x00d1_0ff0, check_determinism(Ptr)),
        entry!(0x00d1_dec0, hkp_keyframed_rigid_motion_set_mass(Ptr, u32)),
        entry!(0x00d1_ded0, hkp_keyframed_rigid_motion_set_mass_inv(Ptr, u32)),
        entry!(0x00d1_dee0, hkp_keyframed_rigid_motion_set_inertia_local(Ptr, u32)),
        entry!(0x00d1_def0, hkp_keyframed_rigid_motion_set_inertia_inv_local(Ptr, u32)),
        entry!(0x00d1_df00, hkp_keyframed_rigid_motion_apply_linear_impulse(Ptr, u32)),
        entry!(0x00d1_df10, hkp_keyframed_rigid_motion_apply_point_impulse(Ptr, u32, u32)),
        entry!(0x00d1_df20, hkp_keyframed_rigid_motion_apply_angular_impulse(Ptr, u32)),
        entry!(0x00d1_df30, hkp_keyframed_rigid_motion_apply_force(Ptr, u32, u32)),
        entry!(0x00d1_df40, hkp_keyframed_rigid_motion_apply_force_ov2(Ptr, u32, u32, u32)),
        entry!(0x00d1_df50, hkp_keyframed_rigid_motion_apply_torque(Ptr, u32, u32)),
        entry!(0x00d1_df60, hkp_keyframed_rigid_motion_set_step_position(Ptr, u32, u32)),
        entry!(0x00d1_e130, hkp_fixed_rigid_motion_set_step_position(Ptr, u32, u32)),
        entry!(0x00d1_e140, hkp_fixed_rigid_motion_set_linear_velocity(Ptr, u32)),
        entry!(0x00d1_e150, hkp_fixed_rigid_motion_set_angular_velocity(Ptr, u32)),
        entry!(0x00d1_f100, empty_callback_13(u32)),
        entry!(0x00d1_f120, empty_callback_14(u32)),
        entry!(0x00d1_f150, hkp_entity_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d1_f170, empty_callback_15(u32, u32)),
        entry!(0x00d1_f1d0, hkp_shape_container_get_collision_filter_info(Ptr, u32) -> u32),
        entry!(0x00d1_f220, hkp_simple_shape_phantom_get_type(Ptr) -> u32),
        entry!(0x00d1_fa10, empty_callback_16(Ptr)),
        entry!(0x00d2_13f0, hkpshapecollection_empty_callback_1(Ptr, u32, u32)),
        entry!(0x00d2_1400, hkpshapecollection_empty_callback_2(Ptr, u32)),
        entry!(0x00d2_1d00, hkpconstraintatom_empty_callback(Ptr, u32, u32, u32, u32, u32, u32)),
        entry!(0x00d2_2d60, return_constant_7(Ptr, u32, u32) -> u32),
        entry!(0x00d2_2db0, hk_display_capsule_get_wireframe_geometry(Ptr, u32, u32)),
        entry!(0x00d2_6390, return_zero_4(Ptr) -> u32),
        entry!(0x00d2_6440, return_zero_5(Ptr, u32) -> u32),
        entry!(0x00d2_7560, hk_buffered_stream_writer_get_class_type() -> u32),
        entry!(0x00d2_b8b0, hk_socket_return_1(Ptr, u32, u32, u32) -> u32),
        entry!(0x00d3_9090, empty_callback_17()),
        entry!(0x00d3_dd00, hkpspheretriangleagent_empty_callback(Ptr, u32, u32, u32, u32)),
        entry!(0x00d3_fde0, empty_callback_18()),
        entry!(0x00d4_2700, hkp_phantom_agent_process_collision(u32, u32, u32, u32, u32)),
        entry!(0x00d4_2750, hkp_phantom_agent_get_closest_points(u32, u32, u32, u32, u32)),
        entry!(0x00d4_2760, hkpphantomagent_empty_callback(u32, u32, u32, u32)),
        entry!(0x00d4_2770, hkp_phantom_agent_linear_cast(Ptr, u32, u32, u32, u32, u32)),
        entry!(0x00d4_2780, empty_callback_19()),
        entry!(0x00d4_6c90, hkarraystreamwriter_returns_true(Ptr, u32) -> u32),
        entry!(0x00d4_7f90, get_metadata_3() -> u32),
        entry!(0x00d4_8330, hkp_physics_data_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d4_8360, hkp_physics_data_get_metadata() -> u32),
        entry!(0x00d4_9510, hkp_rigid_body_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d4_9580, hkp_storage_sampled_height_field_shape_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d4_95f0, hkp_storage_sampled_height_field_shape_get_metadata() -> u32),
        entry!(0x00d4_b150, empty_callback_20()),
        entry!(0x00d4_b190, hkp_storage_extended_mesh_shape_mesh_subpart_storage_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d4_b1f0, hkp_storage_extended_mesh_shape_shape_subpart_storage_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d4_b250, hkp_storage_extended_mesh_shape_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d4_b290, empty_callback_21()),
        entry!(0x00d4_b2b0, empty_callback_22()),
        entry!(0x00d4_b320, hkp_extended_mesh_shape_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d4_b360, empty_callback_23()),
        entry!(0x00d4_b370, empty_callback_24()),
        entry!(0x00d4_be50, hkp_storage_mesh_shape_subpart_storage_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d4_beb0, hkp_storage_mesh_shape_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d4_bef0, empty_callback_25(u32)),
        entry!(0x00d4_bf30, hkp_mesh_shape_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d4_dec0, hkp_breakable_constraint_data_get_type(Ptr) -> u32),
        entry!(0x00d5_2fb0, hkp_hinge_limits_data_get_type(Ptr) -> u32),
        entry!(0x00d5_3c90, hkp_ball_socket_chain_data_get_type(Ptr) -> u32),
        entry!(0x00d5_4280, hkp_ball_and_socket_constraint_data_get_type(Ptr) -> u32),
        entry!(0x00d5_71b0, hkp_cylinder_shape_get_num_collision_spheres_impl(Ptr) -> u32),
        entry!(0x00d5_84f0, return_constant_8(Ptr, u32, u32) -> u32),
        entry!(0x00d5_8500, hk_display_cylinder_get_wireframe_geometry(Ptr, u32, u32)),
        entry!(0x00d5_e0d0, return_zero_6(Ptr) -> u32),
        entry!(0x00d5_e0e0, return_zero_7(Ptr, u32) -> u32),
        entry!(0x00d5_e880, hk_solver_allocator_block_alloc(Ptr, u32) -> u32),
        entry!(0x00d5_e890, hk_solver_allocator_block_free(Ptr, u32, u32)),
        entry!(0x00d5_fab0, hk_free_list_allocator_reserve_pages_from_system_memory(Ptr, u32)),
        entry!(0x00d6_add0, empty_callback_26(u32)),
        entry!(0x00d6_adf0, hkp_constraint_instance_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d6_aeb0, hkp_world_cinfo_cleanup_loaded(Ptr) -> u32),
        entry!(0x00d8_47b0, point_to_plane_get_type(Ptr) -> u32),
        entry!(0x00d8_7bd0, empty_callback_27(Ptr, u32)),
        entry!(0x00d8_7be0, empty_callback_28(Ptr, u32)),
        entry!(0x00d8_8300, shutdown_solver()),
        entry!(0x00d8_92d0, hk_solve_upload()),
        entry!(0x00d9_27f0, hkp_simple_contact_constraint_data_get_solver_results(Ptr, u32) -> u32),
        entry!(0x00d9_2810, hkp_simple_contact_constraint_data_get_type(Ptr) -> u32),
        entry!(0x00d9_f6e0, hkp_simulation_get_metadata() -> u32),
        entry!(0x00d9_fb70, hkp_default_toi_resource_mgr_resources_depleted(Ptr) -> u32),
        entry!(0x00d9_fb80, hkp_default_toi_resource_mgr_cannot_solve(Ptr, u32) -> u32),
        entry!(0x00d9_fc60, hkp_default_toi_resource_mgr_get_class_type() -> u32),
        entry!(0x00da_0600, empty_callback_29()),
        entry!(0x00da_0620, empty_callback_30()),
        entry!(0x00da_0640, empty_callback_31()),
        entry!(0x00da_0650, empty_callback_32()),
        entry!(0x00da_0720, hk_local_frame_group_cleanup_loaded(Ptr) -> u32),
        entry!(0x00da_0740, hk_simple_local_frame_cleanup_loaded(Ptr) -> u32),
        entry!(0x00da_08a0, hkp_keyframed_rigid_motion_cleanup_loaded_object(Ptr)),
        entry!(0x00da_08c0, hkp_max_size_motion_cleanup_loaded_object(Ptr)),
        entry!(0x00da_0910, hkp_keyframed_rigid_motion_get_metadata() -> u32),
        entry!(0x00da_0950, hkp_max_size_motion_get_metadata() -> u32),
        entry!(0x00da_0960, hkp_material_cleanup_loaded_object(u32)),
        entry!(0x00da_0980, hkp_material_finish_loaded_object(u32, u32)),
        entry!(0x00da_0990, hk_range_real_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_09b0, hk_range_int32_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_09d0, hk_ui_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_09f0, hk_gizmo_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0a10, hk_modeler_node_type_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0a30, hk_link_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0a50, hk_semantics_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0a70, hk_description_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0a90, hk_array_type_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0ab0, hk_data_object_type_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0ad0, hk_documentation_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0af0, hkp_single_shape_container_cleanup_loaded_object(Ptr)),
        entry!(0x00da_0b20, hkp_single_shape_container_get_metadata() -> u32),
        entry!(0x00da_2b20, hk_stack_tracer_get_stack_trace(Ptr, u32, u32) -> u32),
        entry!(0x00da_2da0, empty_callback_33()),
        entry!(0x00da_be80, hkp_gsk_base_agent_process_collision(Ptr, u32, u32, u32, u32)),
        entry!(0x00db_7c00, hkp_physics_system_cleanup_loaded(Ptr) -> u32),
        entry!(0x00db_a5b0, hk_serialize_deprecated_save_xml_packfile(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00db_a5c0, hk_serialize_deprecated_is_loadable(u32, u32) -> u32),
        entry!(0x00db_b120, hk_data_world_native_new_class(Ptr, u32) -> u32),
        entry!(0x00db_b130, hk_data_world_native_new_array(Ptr, u32, u32) -> u32),
        entry!(0x00db_ba40, hkdataobjectnative_return_zero(Ptr, u32) -> u64),
        entry!(0x00dc_0eb0, hk_native_resource_get_name() -> u32),
        entry!(0x00dc_0fb0, hk_version_util_get_current_version() -> u32),
        entry!(0x00dc_cb20, empty_callback_34(u32)),
        entry!(0x00dc_cb40, empty_callback_35(u32)),
        entry!(0x00dc_eb80, hkp_physics_system_with_contacts_clone(Ptr) -> u32),
        entry!(0x00dc_ed30, hkp_breakable_constraint_data_cleanup_loaded(Ptr) -> u32),
        entry!(0x00dc_ee70, hk_load_velocity_accumulators(u32)),
        entry!(0x00dd_4b00, empty_callback_36(engine_core::abi::Unread)),
        entry!(0x00dd_51e0, hkp_mopp_shape_mediator_set_splitting_plane_directions(Ptr, u32, u32)),
        entry!(0x00de_1d10, hk_display_convex_build_geometry(Ptr)),
        entry!(0x00de_8140, empty_callback_37(Ptr)),
        entry!(0x00de_8160, empty_callback_38(Ptr)),
        entry!(0x00de_8180, empty_callback_39(Ptr)),
        entry!(0x00de_81c0, empty_callback_40(Ptr)),
        entry!(0x00de_81e0, empty_callback_41(Ptr)),
        entry!(0x00de_8200, empty_callback_42(Ptr)),
        entry!(0x00de_8220, empty_callback_43(Ptr)),
        entry!(0x00de_8240, empty_callback_44(Ptr)),
        entry!(0x00de_8260, empty_callback_45(Ptr)),
        entry!(0x00de_8280, empty_callback_46(Ptr)),
        entry!(0x00de_82a0, empty_callback_47(Ptr)),
        entry!(0x00de_82c0, empty_callback_48(Ptr)),
        entry!(0x00de_82e0, empty_callback_49(Ptr)),
        entry!(0x00de_8300, empty_callback_50(Ptr)),
        entry!(0x00de_8320, empty_callback_51(Ptr)),
        entry!(0x00de_8340, empty_callback_52(Ptr)),
        entry!(0x00de_8360, empty_callback_53(Ptr)),
        entry!(0x00de_8380, empty_callback_54(Ptr)),
        entry!(0x00de_83a0, empty_callback_55(Ptr)),
        entry!(0x00de_83c0, empty_callback_56(Ptr)),
        entry!(0x00de_83e0, empty_callback_57(Ptr)),
        entry!(0x00de_8400, empty_callback_58(Ptr)),
        entry!(0x00de_8420, empty_callback_59(Ptr)),
        entry!(0x00de_8440, empty_callback_60(Ptr)),
        entry!(0x00de_8460, empty_callback_61(Ptr)),
        entry!(0x00de_8480, empty_callback_62(Ptr)),
        entry!(0x00de_84a0, empty_callback_63(Ptr)),
        entry!(0x00de_84c0, empty_callback_64(Ptr)),
        entry!(0x00de_84e0, empty_callback_65(Ptr)),
        entry!(0x00de_8500, empty_callback_66(Ptr)),
        entry!(0x00de_8520, empty_callback_67(Ptr)),
        entry!(0x00de_8540, empty_callback_68(Ptr, u32)),
        entry!(0x00de_8590, empty_callback_69(Ptr, u32)),
        entry!(0x00de_85a0, empty_callback_70(Ptr, u32)),
        entry!(0x00de_85b0, empty_callback_71(Ptr, u32)),
        entry!(0x00de_85c0, empty_callback_72(Ptr, u32)),
        entry!(0x00de_85d0, empty_callback_73(Ptr, u32)),
        entry!(0x00de_85e0, empty_callback_74(Ptr, u32)),
        entry!(0x00de_85f0, empty_callback_75(Ptr, u32)),
        entry!(0x00de_8600, empty_callback_76(Ptr, u32)),
        entry!(0x00de_8610, empty_callback_77(Ptr, u32)),
        entry!(0x00de_8620, empty_callback_78(Ptr, u32)),
        entry!(0x00de_8630, empty_callback_79(Ptr, u32)),
        entry!(0x00de_8640, empty_callback_80(Ptr, u32)),
        entry!(0x00de_8650, empty_callback_81(Ptr, u32)),
        entry!(0x00de_8660, empty_callback_82(Ptr, u32)),
        entry!(0x00de_8670, empty_callback_83(Ptr, u32)),
        entry!(0x00de_8680, empty_callback_84(Ptr, u32)),
        entry!(0x00de_8690, empty_callback_85(Ptr, u32)),
        entry!(0x00de_86a0, empty_callback_86(Ptr, u32)),
        entry!(0x00de_86b0, empty_callback_87(Ptr, u32)),
        entry!(0x00de_86c0, empty_callback_88(Ptr, u32)),
        entry!(0x00de_86d0, empty_callback_89(Ptr, u32)),
        entry!(0x00de_86e0, empty_callback_90(Ptr, u32)),
        entry!(0x00de_86f0, empty_callback_91(Ptr, u32)),
        entry!(0x00de_8700, empty_callback_92(Ptr, u32)),
        entry!(0x00de_8710, empty_callback_93(Ptr, u32)),
        entry!(0x00de_8720, empty_callback_94(Ptr, u32)),
        entry!(0x00de_8730, empty_callback_95(Ptr, u32)),
        entry!(0x00de_8740, empty_callback_96(Ptr)),
        entry!(0x00de_8760, empty_callback_97(Ptr)),
        entry!(0x00de_efc0, pulley_get_type(Ptr) -> u32),
        entry!(0x00df_3160, hk_kd_tree_builder_sparse_writer_flush(Ptr)),
        entry!(0x00df_6460, hkp_world_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_64a0, empty_callback_98(u32)),
        entry!(0x00df_6540, empty_callback_99(u32)),
        entry!(0x00df_b250, hkp_vehicle_suspension_suspension_wheel_parameters_cleanup_loaded_object(u32)),
        entry!(0x00df_b270, hkp_mopp_bv_tree_shape_cleanup_loaded_object(Ptr)),
        entry!(0x00df_b350, hk_mesh_section_cleanup_loaded_object(u32)),
        entry!(0x00df_b370, hk_mesh_section_cinfo_cleanup_loaded_object(u32)),
        entry!(0x00df_b3f0, hk_memory_resource_handle_cleanup_loaded_object(Ptr)),
        entry!(0x00df_b450, hk_memory_resource_container_cleanup_loaded_object(Ptr)),
        entry!(0x00df_b4b0, hka_key_frame_hierarchy_utility_control_data_finish_loaded_object(u32, u32)),
        entry!(0x00df_b4c0, hka_key_frame_hierarchy_utility_control_data_cleanup_loaded_object(u32)),
        entry!(0x00df_b4e0, hka_key_frame_hierarchy_utility_cleanup_loaded_object(u32)),
        entry!(0x00df_b500, hka_wavelet_compressed_animation_compression_params_cleanup_loaded_object(u32)),
        entry!(0x00df_b520, hka_wavelet_compressed_animation_quantization_format_finish_loaded_object(u32, u32)),
        entry!(0x00df_b530, hka_wavelet_compressed_animation_quantization_format_cleanup_loaded_object(u32)),
        entry!(0x00df_b550, hka_wavelet_compressed_animation_cleanup_loaded_object(Ptr)),
        entry!(0x00df_b590, hka_wavelet_compressed_animation_get_metadata() -> u32),
        entry!(0x00df_b850, empty_callback_100(u32)),
        entry!(0x00df_b870, empty_callback_101(u32)),
        entry!(0x00df_b890, hka_spline_compressed_animation_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_b8d0, hka_spline_compressed_animation_get_metadata() -> u32),
        entry!(0x00df_b910, empty_callback_102()),
        entry!(0x00df_b930, empty_callback_103()),
        entry!(0x00df_b9a0, hka_skeleton_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_b9c0, empty_callback_104()),
        entry!(0x00df_ba70, hka_mesh_binding_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_bab0, empty_callback_105()),
        entry!(0x00df_bb00, empty_callback_106()),
        entry!(0x00df_bb10, empty_callback_107()),
        entry!(0x00df_bb30, hka_delta_compressed_animation_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_bb70, hka_delta_compressed_animation_get_metadata() -> u32),
        entry!(0x00df_bcb0, empty_callback_108(u32)),
        entry!(0x00df_bcd0, hkp_vehicle_linear_cast_wheel_collide_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_bd30, hkp_vehicle_linear_cast_wheel_collide_get_metadata() -> u32),
        entry!(0x00df_bdb0, empty_callback_109()),
        entry!(0x00df_be80, hkp_vehicle_friction_description_axis_description_cleanup_loaded_object(u32)),
        entry!(0x00df_bea0, hkp_vehicle_friction_description_cleanup_loaded_object(u32)),
        entry!(0x00df_bec0, hkp_vehicle_friction_status_axis_status_cleanup_loaded_object(u32)),
        entry!(0x00df_bee0, hkp_vehicle_friction_status_cleanup_loaded_object(u32)),
        entry!(0x00df_bf00, hkp_vehicle_friction_status_finish_loaded_object(u32, u32)),
        entry!(0x00df_bf10, hkp_vehicle_default_suspension_wheel_spring_suspension_cleanup_loaded_object(u32)),
        entry!(0x00df_bf30, hkp_vehicle_default_suspension_cleanup_loaded_object(Ptr)),
        entry!(0x00df_bf60, hkp_vehicle_default_suspension_get_metadata() -> u32),
        entry!(0x00df_c020, empty_callback_110()),
        entry!(0x00df_c040, hkp_vehicle_default_brake_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_c070, hkp_vehicle_default_brake_get_metadata() -> u32),
        entry!(0x00df_c0f0, empty_callback_111()),
        entry!(0x00df_c110, hkp_vehicle_data_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_c140, hkp_vehicle_data_get_metadata() -> u32),
        entry!(0x00df_c210, empty_callback_112(Ptr)),
        entry!(0x00df_c230, hkp_tyremarks_wheel_cleanup_loaded(Ptr)),
        entry!(0x00df_c250, hkp_tyremarks_info_cleanup_loaded(Ptr)),
        entry!(0x00df_c270, empty_callback_113(Ptr, u32)),
        entry!(0x00df_c290, hkp_tyremarks_wheel_get_metadata() -> u32),
        entry!(0x00df_c2b0, hkp_tyremarks_info_get_metadata() -> u32),
        entry!(0x00df_c380, hkp_serialized_agent_nn_entry_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_c3c0, empty_callback_114(u32, u32)),
        entry!(0x00df_c3d0, empty_callback_115(u32, u32)),
        entry!(0x00df_c430, empty_callback_116(u32)),
        entry!(0x00df_c450, hkp_serialized_display_rb_transforms_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_c480, hkp_serialized_display_rb_transforms_get_metadata() -> u32),
        entry!(0x00df_c4c0, empty_callback_117(u32)),
        entry!(0x00df_c4e0, empty_callback_118(u32)),
        entry!(0x00df_c500, hkp_powered_chain_mapper_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_c530, hkp_powered_chain_mapper_get_metadata() -> u32),
        entry!(0x00df_c570, empty_callback_119()),
        entry!(0x00df_c580, empty_callback_120()),
        entry!(0x00df_c5a0, empty_callback_121()),
        entry!(0x00df_c5c0, empty_callback_122()),
        entry!(0x00df_c5e0, empty_callback_123()),
        entry!(0x00df_c600, hkp_mopp_code_cleanup_loaded(Ptr)),
        entry!(0x00df_c630, hkp_mopp_code_get_metadata() -> u32),
        entry!(0x00df_c640, empty_callback_124()),
        entry!(0x00df_c650, empty_callback_125()),
        entry!(0x00df_c670, empty_callback_126()),
        entry!(0x00df_c690, hkp_wheel_constraint_data_cleanup_loaded(Ptr)),
        entry!(0x00df_c6b0, empty_callback_127()),
        entry!(0x00df_c6d0, hkp_wheel_constraint_data_get_metadata() -> u32),
        entry!(0x00df_c6e0, empty_callback_128()),
        entry!(0x00df_c700, hkp_stiff_spring_constraint_data_cleanup_loaded(Ptr)),
        entry!(0x00df_c720, empty_callback_129()),
        entry!(0x00df_c740, hkp_stiff_spring_constraint_data_get_metadata() -> u32),
        entry!(0x00df_c750, empty_callback_130()),
        entry!(0x00df_c790, hkp_stiff_spring_chain_data_cleanup_loaded(Ptr)),
        entry!(0x00df_c7d0, empty_callback_131()),
        entry!(0x00df_c7f0, hkp_simple_shape_phantom_cleanup_loaded(Ptr)),
        entry!(0x00df_c8b0, empty_callback_132()),
        entry!(0x00df_c8d0, hkp_rotational_constraint_data_cleanup_loaded(Ptr)),
        entry!(0x00df_c8f0, empty_callback_133()),
        entry!(0x00df_c910, hkp_rotational_constraint_data_get_metadata() -> u32),
        entry!(0x00df_c920, empty_callback_134()),
        entry!(0x00df_c940, hkp_ragdoll_limits_data_cleanup_loaded(Ptr)),
        entry!(0x00df_c960, empty_callback_135()),
        entry!(0x00df_c9a0, hkp_ragdoll_limits_data_get_metadata() -> u32),
        entry!(0x00df_c9b0, empty_callback_136()),
        entry!(0x00df_c9d0, hkp_ragdoll_constraint_data_cleanup_loaded(Ptr)),
        entry!(0x00df_c9f0, empty_callback_137()),
        entry!(0x00df_ca30, hkp_ragdoll_constraint_data_get_metadata() -> u32),
        entry!(0x00df_ca40, empty_callback_138()),
        entry!(0x00df_ca60, hkp_pulley_constraint_data_cleanup_loaded(Ptr)),
        entry!(0x00df_ca80, empty_callback_139()),
        entry!(0x00df_caa0, hkp_pulley_constraint_data_get_metadata() -> u32),
        entry!(0x00df_cab0, empty_callback_140()),
        entry!(0x00df_cad0, hkp_prismatic_constraint_data_cleanup_loaded(Ptr)),
        entry!(0x00df_caf0, empty_callback_141()),
        entry!(0x00df_cb10, hkp_prismatic_constraint_data_get_metadata() -> u32),
        entry!(0x00df_cb20, empty_callback_142()),
        entry!(0x00df_cb60, hkp_powered_chain_data_cleanup_loaded(Ptr)),
        entry!(0x00df_cba0, empty_callback_143()),
        entry!(0x00df_cbc0, hkp_point_to_plane_constraint_data_cleanup_loaded(Ptr)),
        entry!(0x00df_cbe0, empty_callback_144()),
        entry!(0x00df_cc00, hkp_point_to_plane_constraint_data_get_metadata() -> u32),
        entry!(0x00df_cc10, empty_callback_145()),
        entry!(0x00df_cc30, hkp_limited_hinge_constraint_data_cleanup_loaded(Ptr)),
        entry!(0x00df_cc50, empty_callback_146()),
        entry!(0x00df_cc70, hkp_limited_hinge_constraint_data_get_metadata() -> u32),
        entry!(0x00df_cc80, empty_callback_147()),
        entry!(0x00df_cca0, hkp_hinge_limits_data_cleanup_loaded(Ptr)),
        entry!(0x00df_ccc0, empty_callback_148()),
        entry!(0x00df_cce0, hkp_hinge_limits_data_get_metadata() -> u32),
        entry!(0x00df_ccf0, empty_callback_149()),
        entry!(0x00df_cd10, hkp_hinge_constraint_data_cleanup_loaded(Ptr)),
        entry!(0x00df_cd30, empty_callback_150()),
        entry!(0x00df_cd50, hkp_hinge_constraint_data_get_metadata() -> u32),
        entry!(0x00df_cd60, empty_callback_151()),
        entry!(0x00df_cdc0, empty_callback_152()),
        entry!(0x00df_ce00, hkp_ball_socket_chain_data_cleanup_loaded(Ptr)),
        entry!(0x00df_ce40, empty_callback_153()),
        entry!(0x00df_ce60, hkp_ball_and_socket_constraint_data_cleanup_loaded(Ptr)),
        entry!(0x00df_ce80, empty_callback_154()),
        entry!(0x00df_cea0, hkp_ball_and_socket_constraint_data_get_metadata() -> u32),
        entry!(0x00df_ceb0, empty_callback_155()),
        entry!(0x00df_ced0, empty_callback_156()),
        entry!(0x00df_cee0, empty_callback_157()),
        entry!(0x00df_cf00, hkp_simple_mesh_shape_cleanup_loaded(Ptr)),
        entry!(0x00df_d0b0, empty_callback_158()),
        entry!(0x00df_d0d0, hkp_multi_ray_shape_cleanup_loaded(Ptr)),
        entry!(0x00df_d120, hkp_multi_ray_shape_get_metadata() -> u32),
        entry!(0x00df_d1a0, empty_callback_159(Ptr)),
        entry!(0x00df_d1c0, hkp_list_shape_cleanup_loaded(Ptr)),
        entry!(0x00df_d220, empty_callback_160(Ptr)),
        entry!(0x00df_d240, hkp_convex_vertices_shape_cleanup_loaded(Ptr)),
        entry!(0x00df_d2b0, empty_callback_161(Ptr)),
        entry!(0x00df_d2e0, hkp_compressed_mesh_shape_cleanup_loaded(Ptr)),
        entry!(0x00df_d340, empty_callback_162(Ptr, u32)),
        entry!(0x00df_d350, empty_callback_163(Ptr, u32)),
        entry!(0x00df_d4d0, empty_callback_164(Ptr)),
        entry!(0x00df_d4f0, empty_callback_165(Ptr)),
        entry!(0x00df_d510, empty_callback_166(Ptr, u32)),
        entry!(0x00df_d520, empty_callback_167(Ptr, u32)),
        entry!(0x00df_d530, empty_callback_168(Ptr)),
        entry!(0x00df_d550, empty_callback_169(Ptr)),
        entry!(0x00df_d620, hkx_vertex_buffer_cleanup_loaded(Ptr)),
        entry!(0x00df_d660, empty_callback_170(Ptr, u32)),
        entry!(0x00df_d7a0, hkx_node_cleanup_loaded(Ptr)),
        entry!(0x00df_d940, hkx_material_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_d960, empty_callback_171(u32, u32)),
        entry!(0x00df_da70, hkx_environment_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_db00, hkx_enum_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_db20, hkx_sparsely_animated_enum_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_db60, hkx_sparsely_animated_enum_get_metadata() -> u32),
        entry!(0x00df_db80, hkx_enum_get_metadata() -> u32),
        entry!(0x00df_ddb0, hk_packfile_section_header_cleanup_loaded_object(u32)),
        entry!(0x00df_ddd0, hk_packfile_header_cleanup_loaded_object(u32)),
        entry!(0x00df_ddf0, hk_trace_stream_title_cleanup_loaded_object(u32)),
        entry!(0x00df_de10, hk_trace_stream_cleanup_loaded_object(Ptr)),
        entry!(0x00df_de50, hk_trace_stream_get_metadata() -> u32),
        entry!(0x00df_de60, hk_swept_transform_cleanup_loaded_object(u32)),
        entry!(0x00df_de80, hk_sphere_cleanup_loaded_object(u32)),
        entry!(0x00df_dea0, hk_motion_state_cleanup_loaded_object(u32)),
        entry!(0x00df_df20, hk_monitor_stream_frame_info_cleanup_loaded_object(u32)),
        entry!(0x00df_df50, hk_monitor_stream_color_table_cleanup_loaded_object(Ptr)),
        entry!(0x00df_dfc0, hk_monitor_stream_color_table_get_metadata() -> u32),
        entry!(0x00df_e080, hk_geometry_triangle_cleanup_loaded_object(u32)),
        entry!(0x00df_e0b0, hk_geometry_finish_loaded_object(u32, u32)),
        entry!(0x00df_e0d0, hk_custom_attributes_attribute_cleanup_loaded_object(u32)),
        entry!(0x00df_e0f0, hk_custom_attributes_cleanup_loaded_object(u32)),
        entry!(0x00df_e110, hk_contact_point_material_cleanup_loaded_object(u32)),
        entry!(0x00df_e130, hk_contact_point_cleanup_loaded_object(u32)),
        entry!(0x00df_e150, hk_color_cleanup_loaded_object(u32)),
        entry!(0x00df_e170, hk_class_member_cleanup_loaded_object(u32)),
        entry!(0x00df_e190, hk_class_enum_item_cleanup_loaded_object(u32)),
        entry!(0x00df_e1b0, hk_class_enum_cleanup_loaded_object(u32)),
        entry!(0x00df_e1d0, hk_class_cleanup_loaded_object(u32)),
        entry!(0x00df_e200, hk_bit_field_finish_loaded_object(u32, u32)),
        entry!(0x00df_e270, hka_ragdoll_instance_cleanup_loaded_object(Ptr)),
        entry!(0x00df_e2b0, hka_skeleton_mapper_cleanup_loaded_object(Ptr)),
        entry!(0x00df_e320, hka_interleaved_uncompressed_animation_cleanup_loaded_object(Ptr)),
        entry!(0x00df_e350, hka_interleaved_uncompressed_animation_get_metadata() -> u32),
        entry!(0x00df_e430, hka_footstep_analysis_info_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_e470, hka_footstep_analysis_info_container_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_e4a0, hka_footstep_analysis_info_container_get_metadata() -> u32),
        entry!(0x00df_e510, hka_default_animated_reference_frame_get_metadata() -> u32),
        entry!(0x00df_e6a0, hka_animation_preview_color_container_get_metadata() -> u32),
        entry!(0x00df_e6e0, hka_animation_container_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_e710, hka_animation_container_get_metadata() -> u32),
        entry!(0x00df_e970, hka_animation_binding_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_eaa0, hkp_vehicle_ray_cast_wheel_collide_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_eb00, hkp_vehicle_ray_cast_wheel_collide_get_metadata() -> u32),
        entry!(0x00df_eb40, hkp_vehicle_ray_cast_batching_manager_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_eb70, hkp_vehicle_ray_cast_batching_manager_get_metadata() -> u32),
        entry!(0x00df_ebb0, hkp_vehicle_manager_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_ebe0, hkp_vehicle_manager_get_metadata() -> u32),
        entry!(0x00df_ebf0, hkp_vehicle_linear_cast_batching_manager_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_ec20, hkp_vehicle_linear_cast_batching_manager_get_metadata() -> u32),
        entry!(0x00df_ec30, hkp_vehicle_driver_input_analog_status_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_ec50, hkp_vehicle_default_analog_driver_input_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_ec80, hkp_vehicle_driver_input_analog_status_get_metadata() -> u32),
        entry!(0x00df_eca0, hkp_vehicle_default_analog_driver_input_get_metadata() -> u32),
        entry!(0x00df_ecb0, hkp_vehicle_default_velocity_damper_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_ece0, hkp_vehicle_default_velocity_damper_get_metadata() -> u32),
        entry!(0x00df_ecf0, hkp_vehicle_default_transmission_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_ed20, hkp_vehicle_default_transmission_get_metadata() -> u32),
        entry!(0x00df_ede0, hkp_vehicle_default_steering_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_ee10, hkp_vehicle_default_steering_get_metadata() -> u32),
        entry!(0x00df_ee80, hkp_vehicle_default_engine_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_eeb0, hkp_vehicle_default_engine_get_metadata() -> u32),
        entry!(0x00df_eec0, hkp_vehicle_default_aerodynamics_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_eef0, hkp_vehicle_default_aerodynamics_get_metadata() -> u32),
        entry!(0x00df_ef00, hkp_reject_chassis_listener_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_ef40, hkp_reject_chassis_listener_get_metadata() -> u32),
        entry!(0x00df_ef80, hkp_spring_action_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_efd0, hkp_serialized_display_marker_list_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_f000, hkp_serialized_display_marker_list_get_metadata() -> u32),
        entry!(0x00df_f0b0, hkp_serialized_display_marker_cleanup_loaded(Ptr)),
        entry!(0x00df_f0e0, hkp_serialized_display_marker_get_metadata() -> u32),
        entry!(0x00df_f120, hkp_reorient_action_cleanup_loaded(Ptr)),
        entry!(0x00df_f190, hkp_projectile_gun_cleanup_loaded(Ptr)),
        entry!(0x00df_f1d0, hkp_physics_system_with_contacts_cleanup_loaded(Ptr)),
        entry!(0x00df_f250, hkp_mouse_spring_action_cleanup_loaded(Ptr)),
        entry!(0x00df_f300, hkp_mounted_ball_gun_cleanup_loaded(Ptr)),
        entry!(0x00df_f370, hkp_motor_action_cleanup_loaded(Ptr)),
        entry!(0x00df_f3c0, hkp_group_collision_filter_cleanup_loaded(Ptr)),
        entry!(0x00df_f430, hkp_group_collision_filter_get_metadata() -> u32),
        entry!(0x00df_f4e0, hkp_gravity_gun_cleanup_loaded(Ptr)),
        entry!(0x00df_f540, hkp_first_person_gun_cleanup_loaded(Ptr)),
        entry!(0x00df_f580, hkp_display_binding_data_rigid_body_cleanup_loaded(Ptr)),
        entry!(0x00df_f5a0, hkp_display_binding_data_physics_system_cleanup_loaded(Ptr)),
        entry!(0x00df_f5c0, hkp_display_binding_data_cleanup_loaded(Ptr)),
        entry!(0x00df_f5f0, hkp_display_binding_data_rigid_body_get_metadata() -> u32),
        entry!(0x00df_f610, hkp_display_binding_data_physics_system_get_metadata() -> u32),
        entry!(0x00df_f630, hkp_display_binding_data_get_metadata() -> u32),
        entry!(0x00df_f9e0, hkp_dashpot_action_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_fa30, hkp_constrained_system_filter_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_faf0, get_metadata_4() -> u32),
        entry!(0x00df_fba0, hkp_ball_gun_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_fc10, hkp_angular_dashpot_action_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_fc60, hkp_convex_piece_stream_data_cleanup_loaded(Ptr) -> u32),
        entry!(0x00df_fc90, hkp_convex_piece_stream_data_get_metadata() -> u32),
        entry!(0x00df_fd80, hkp_velocity_constraint_motor_cleanup_loaded_object(Ptr)),
        entry!(0x00df_fdb0, hkp_velocity_constraint_motor_get_metadata() -> u32),
        entry!(0x00df_fdc0, hkp_thin_box_motion_cleanup_loaded_object(Ptr)),
        entry!(0x00df_fe10, hkp_thin_box_motion_get_metadata() -> u32),
        entry!(0x00df_fe20, hkp_spring_damper_constraint_motor_cleanup_loaded_object(Ptr)),
        entry!(0x00df_fe50, hkp_spring_damper_constraint_motor_get_metadata() -> u32),
        entry!(0x00df_fe60, hkp_sphere_motion_cleanup_loaded_object(Ptr)),
        entry!(0x00df_feb0, hkp_sphere_motion_get_metadata() -> u32),
        entry!(0x00df_fec0, hkp_position_constraint_motor_cleanup_loaded_object(Ptr)),
        entry!(0x00df_fef0, hkp_position_constraint_motor_get_metadata() -> u32),
        entry!(0x00df_ff00, hkp_point_to_path_constraint_data_cleanup_loaded_object(Ptr)),
        entry!(0x00df_ff50, hkp_point_to_path_constraint_data_get_metadata() -> u32),
        entry!(0x00df_ff60, hkp_malleable_constraint_data_cleanup_loaded_object(Ptr)),
        entry!(0x00df_ffc0, hkp_linear_parametric_curve_cleanup_loaded_object(Ptr)),
        entry!(0x00df_fff0, hkp_linear_parametric_curve_get_metadata() -> u32),
        entry!(0x00e0_00a0, hkp_generic_constraint_data_cleanup_loaded(Ptr)),
        entry!(0x00e0_0100, hkp_fixed_rigid_motion_cleanup_loaded(Ptr)),
        entry!(0x00e0_0150, hkp_fixed_rigid_motion_get_metadata() -> u32),
        entry!(0x00e0_0160, hkp_default_world_memory_watch_dog_cleanup_loaded(Ptr)),
        entry!(0x00e0_0190, hkp_default_world_memory_watch_dog_get_metadata() -> u32),
        entry!(0x00e0_01a0, hkp_constraint_chain_instance_action_cleanup_loaded(Ptr)),
        entry!(0x00e0_0220, hkp_constraint_chain_instance_cleanup_loaded(Ptr)),
        entry!(0x00e0_02d0, hkp_character_motion_cleanup_loaded(Ptr)),
        entry!(0x00e0_0320, hkp_character_motion_get_metadata() -> u32),
        entry!(0x00e0_0330, hkp_callback_constraint_motor_cleanup_loaded(Ptr)),
        entry!(0x00e0_0360, hkp_callback_constraint_motor_get_metadata() -> u32),
        entry!(0x00e0_0370, hkp_caching_shape_phantom_cleanup_loaded(Ptr)),
        entry!(0x00e0_0430, hkp_box_motion_cleanup_loaded(Ptr)),
        entry!(0x00e0_0480, hkp_box_motion_get_metadata() -> u32),
        entry!(0x00e0_0490, hkp_aabb_phantom_cleanup_loaded(Ptr)),
        entry!(0x00e0_0550, hkp_triangle_shape_cleanup_loaded(Ptr)),
        entry!(0x00e0_05a0, hkp_triangle_shape_get_metadata() -> u32),
        entry!(0x00e0_05b0, hkp_tri_sampled_height_field_collection_cleanup_loaded(Ptr)),
        entry!(0x00e0_0670, hkp_tri_sampled_height_field_bv_tree_shape_cleanup_loaded(Ptr)),
        entry!(0x00e0_0720, hkp_transform_shape_cleanup_loaded(Ptr)),
        entry!(0x00e0_0780, hkp_transform_shape_get_metadata() -> u32),
        entry!(0x00e0_0790, hkp_sphere_shape_cleanup_loaded(Ptr)),
        entry!(0x00e0_07e0, hkp_sphere_shape_get_metadata() -> u32),
        entry!(0x00e0_07f0, hkp_shape_info_cleanup_loaded(Ptr)),
        entry!(0x00e0_0820, hkp_shape_info_get_metadata() -> u32),
        entry!(0x00e0_0930, hkp_remove_terminals_mopp_modifier_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0970, hkp_remove_terminals_mopp_modifier_get_metadata() -> u32),
        entry!(0x00e0_09c0, hkp_plane_shape_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0a10, hkp_plane_shape_get_metadata() -> u32),
        entry!(0x00e0_0a20, hkp_null_collision_filter_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0ae0, hkp_multi_sphere_shape_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0b30, hkp_multi_sphere_shape_get_metadata() -> u32),
        entry!(0x00e0_0b40, hkp_group_filter_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0c70, hkp_fast_mesh_shape_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0cf0, hkp_default_convex_list_filter_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0d20, hkp_default_convex_list_filter_get_metadata() -> u32),
        entry!(0x00e0_0d30, hkp_cylinder_shape_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0d90, hkp_convex_vertices_connectivity_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0dc0, hkp_convex_vertices_connectivity_get_metadata() -> u32),
        entry!(0x00e0_0e70, hkp_convex_translate_shape_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_0ed0, hkp_convex_translate_shape_get_metadata() -> u32),
        entry!(0x00e0_0ee0, hkp_convex_transform_shape_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_0f40, hkp_convex_transform_shape_get_metadata() -> u32),
        entry!(0x00e0_0f50, hkp_convex_piece_mesh_shape_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_1050, hkp_convex_list_shape_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_10b0, hkp_convex_list_shape_get_metadata() -> u32),
        entry!(0x00e0_10c0, hkp_compressed_sampled_height_field_shape_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_1130, hkp_compressed_sampled_height_field_shape_get_metadata() -> u32),
        entry!(0x00e0_11f0, hkp_collision_filter_list_cleanup_loaded(Ptr)),
        entry!(0x00e0_1320, hkp_capsule_shape_cleanup_loaded(Ptr)),
        entry!(0x00e0_1370, hkp_capsule_shape_get_metadata() -> u32),
        entry!(0x00e0_1380, hkp_bv_shape_cleanup_loaded(Ptr)),
        entry!(0x00e0_13e0, hkp_bv_shape_get_metadata() -> u32),
        entry!(0x00e0_13f0, hkp_box_shape_cleanup_loaded(Ptr)),
        entry!(0x00e0_1440, hkp_box_shape_get_metadata() -> u32),
        entry!(0x00e0_1450, hk_memory_mesh_shape_cleanup_loaded(Ptr)),
        entry!(0x00e0_14c0, hk_memory_mesh_shape_get_class_type() -> u32),
        entry!(0x00e0_1510, hkx_vertex_vector_data_channel_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_1540, hkx_vertex_vector_data_channel_get_metadata() -> u32),
        entry!(0x00e0_1550, hkx_vertex_selection_channel_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_1580, hkx_vertex_selection_channel_get_metadata() -> u32),
        entry!(0x00e0_1590, hkx_vertex_int_data_channel_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_15c0, hkx_vertex_int_data_channel_get_metadata() -> u32),
        entry!(0x00e0_1640, hkx_vertex_float_data_channel_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_1670, hkx_vertex_float_data_channel_get_metadata() -> u32),
        entry!(0x00e0_1680, hkx_triangle_selection_channel_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_16b0, hkx_triangle_selection_channel_get_metadata() -> u32),
        entry!(0x00e0_16c0, hkx_texture_inplace_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_18c0, hkx_sparsely_animated_string_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_18f0, hkx_sparsely_animated_string_get_metadata() -> u32),
        entry!(0x00e0_19d0, hkx_sparsely_animated_int_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_1a00, hkx_sparsely_animated_int_get_metadata() -> u32),
        entry!(0x00e0_1a10, hkx_sparsely_animated_bool_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_1a40, hkx_sparsely_animated_bool_get_metadata() -> u32),
        entry!(0x00e0_1af0, hkx_skin_binding_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_1b20, hkx_skin_binding_get_metadata() -> u32),
        entry!(0x00e0_1cd0, hkx_node_selection_set_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_1e00, hkx_mesh_user_channel_info_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_1e40, hkx_mesh_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_1f30, hkx_mesh_section_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_1f60, hkx_mesh_section_get_metadata() -> u32),
        entry!(0x00e0_20e0, hkx_material_shader_set_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_2120, hkx_material_shader_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_2260, hkx_material_effect_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_2340, hkx_light_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_2370, hkx_light_get_metadata() -> u32),
        entry!(0x00e0_2380, hkx_index_buffer_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_23b0, hkx_index_buffer_get_metadata() -> u32),
        entry!(0x00e0_2460, hkx_edge_selection_channel_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_2490, hkx_edge_selection_channel_get_metadata() -> u32),
        entry!(0x00e0_24a0, hkx_camera_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_24d0, hkx_camera_get_metadata() -> u32),
        entry!(0x00e0_24e0, hkx_attribute_holder_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_2510, hkx_attribute_holder_get_metadata() -> u32),
        entry!(0x00e0_2520, hkx_animated_vector_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_2550, hkx_animated_vector_get_metadata() -> u32),
        entry!(0x00e0_2560, hkx_animated_quaternion_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_2590, hkx_animated_quaternion_get_metadata() -> u32),
        entry!(0x00e0_2610, hkx_animated_matrix_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_2640, hkx_animated_matrix_get_metadata() -> u32),
        entry!(0x00e0_26c0, hkx_animated_float_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_26f0, hkx_animated_float_get_metadata() -> u32),
        entry!(0x00e0_2720, hk_align_scene_to_node_options_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_2760, hk_ostream_cleanup_loaded(Ptr) -> u32),
        entry!(0x00e0_27a0, hk_ostream_get_metadata() -> u32),
        entry!(0x00e0_4e50, hk_object_resource_get_name() -> u32),
        entry!(0x00e0_4e60, hk_object_resource_get_imports_exports(Ptr, u32, u32)),
        entry!(0x00e0_63c0, hkp_constraint_chain_instance_action_apply_action(Ptr, u32)),
        entry!(0x00e0_63d0, hkp_constraint_chain_instance_action_clone(Ptr, u32, u32) -> Ptr),
        entry!(0x00e0_6480, hkp_mopp_code_generator_validate_jump_commands(Ptr)),
        entry!(0x00e0_9620, hkpmoppdefaultassembler_return_constant(Ptr) -> u32),
        entry!(0x00e0_af40, hk_display_sphere_get_wireframe_geometry(Ptr, u32, u32)),
        entry!(0x00e2_f270, hka_animation_clear_all_cache_keys(Ptr, u32)),
        entry!(0x00e3_60e0, empty_callback_172(Ptr, u32)),
        entry!(0x00e3_af30, hkp_stiff_spring_chain_data_get_type(Ptr) -> u32),
        entry!(0x00e3_b5b0, hkp_rotational_constraint_data_get_type() -> u32),
        entry!(0x00e3_b670, powered_chain_get_type(Ptr) -> u32),
        entry!(0x00e3_c600, hkp_multi_ray_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)),
        entry!(0x00e3_c9d0, return_constant_10(Ptr, u32, u32) -> u32),
        entry!(0x00e3_ca00, return_zero_8(Ptr, u32) -> u32),
        entry!(0x00e4_67c0, empty_callback_173(Ptr, u32)),
        entry!(0x00e4_6e70, empty_callback_174(Ptr, u32)),
        entry!(0x00e4_9030, return_zero_9(Ptr) -> u32),
        entry!(0x00e4_a020, hk_memory_mesh_shape_unlock_section(Ptr, u32)),
        entry!(0x00e5_2f10, signedquaternion_empty_callback_1()),
        entry!(0x00e5_2f20, signedquaternion_empty_callback_2()),
        entry!(0x00e5_2f30, signedquaternion_empty_callback_3()),
        entry!(0x00e5_cee0, empty_callback_175()),
        entry!(0x00e6_0670, return_zero_10() -> u32),
    ]
}
