use super::{check_global, check_object, check_values};
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::havok::{fields, HAVOK};

#[test]
fn values_from_00c661c0() {
    check_values(
        Diff::new(
            entry!(0x00c6_61c0, fields::bhk_world_return_second_argument(Ptr, u32, u32) -> u32),
        )
        .family(&HAVOK),
        3,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x00c9_db70, fields::hkp_box_shape_get_num_collision_spheres_impl(Ptr) -> u32),
        )
        .family(&HAVOK),
        1,
        false,
    );
    check_values(Diff::new(entry!(0x00c9_e1e0, fields::weld_contact_point_impl(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK), 8, false);
    check_values(
        Diff::new(entry!(0x00c9_e810, fields::hkp_shape_phantom_get_motion_state(Ptr) -> Ptr))
            .family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00cb_0a70, fields::identity_00cb0a70(Ptr, u32) -> Ptr)).family(&HAVOK),
        2,
        false,
    );
    check_values(
        Diff::new(entry!(0x00cb_3060, fields::bhk_rigid_body_t_get_r_t_t_i() -> u32))
            .family(&HAVOK),
        0,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x00cb_8b30, fields::hkp_limited_hinge_constraint_data_get_type(Ptr) -> u32),
        )
        .family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00ce_5360, fields::identity_00ce5360(Ptr, u32) -> Ptr)).family(&HAVOK),
        2,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x00cf_45f0, fields::bhk_spring_damper_constraint_motor_get_rtti(Ptr) -> u32),
        )
        .family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00cf_58f0, fields::get_container(Ptr) -> u32)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00cf_b070, fields::identity_00cfb070(u32, u32, u32, u32, u32) -> u32))
            .family(&HAVOK),
        5,
        false,
    );
    check_values(Diff::new(entry!(0x00cf_cc60, fields::hkp_simple_constraint_contact_mgr_get_constraint_instance(Ptr) -> Ptr)).family(&HAVOK), 1, false);
    check_values(
        Diff::new(
            entry!(0x00d2_1a50, fields::hkp_constraint_data_get_solver_results(Ptr, Ptr) -> Ptr),
        )
        .family(&HAVOK),
        2,
        false,
    );
    check_values(
        Diff::new(entry!(0x00d3_2ac0, fields::get_agent_1n_track(u32, u32) -> u32)).family(&HAVOK),
        2,
        false,
    );
    check_values(
        Diff::new(entry!(0x00d3_2ad0, fields::get_agent_1n_track_ov2(u32, u32) -> u32))
            .family(&HAVOK),
        2,
        false,
    );
    check_values(
        Diff::new(entry!(0x00d4_7280, fields::hk_class_get_flags(Ptr) -> u32)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00d4_8320, fields::identity_00d48320(Ptr, u32) -> Ptr)).family(&HAVOK),
        2,
        false,
    );
    check_values(
        Diff::new(entry!(0x00d4_e5b0, fields::hkp_wheel_constraint_data_get_type(Ptr) -> u32))
            .family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x00d4_f0e0, fields::hkp_stiff_spring_constraint_data_get_type(Ptr) -> u32),
        )
        .family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00d4_f8c0, fields::prismatic_get_type(Ptr) -> u32)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00d5_04f0, fields::get_scheme(Ptr) -> Ptr)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00d5_0510, fields::get_type(Ptr) -> u32)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x00d5_8d50, fields::hkp_convex_vertices_shape_get_plane_equations(Ptr) -> Ptr),
        )
        .family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x00d5_d760, fields::hkp_convex_transform_shape_get_container(Ptr) -> u32),
        )
        .family(&HAVOK),
        1,
        false,
    );
}

#[test]
fn values_from_00d61470() {
    check_values(
        Diff::new(entry!(0x00d6_1470, fields::identity_00d61470(Ptr) -> Ptr)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00d6_87b0, fields::member_address_00d687b0(Ptr, u32) -> u32))
            .family(&HAVOK),
        2,
        false,
    );
    check_values(
        Diff::new(entry!(0x00d6_8880, fields::member_address_00d68880(Ptr, u32) -> u32))
            .family(&HAVOK),
        2,
        false,
    );
    check_values(
        Diff::new(entry!(0x00d7_4ed0, fields::member_address_00d74ed0(Ptr) -> Ptr)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00db_7c70, fields::identity_00db7c70(Ptr, u32, u32) -> u32))
            .family(&HAVOK),
        3,
        false,
    );
    check_values(
        Diff::new(entry!(0x00dc_9e60, fields::constant_00dc9e60() -> u32)).family(&HAVOK),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x00dd_13b0, fields::member_address_00dd13b0(u32) -> u32)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00dd_13c0, fields::member_address_00dd13c0(u32) -> u32)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00dd_13d0, fields::member_address_00dd13d0(u32) -> u32)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x00dd_5ea0, fields::hkp_convex_translate_shape_get_container(Ptr) -> u32),
        )
        .family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00de_1150, fields::member_address_00de1150(u32) -> u32)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00de_1160, fields::member_address_00de1160(u32) -> u32)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00de_4de0, fields::member_address_00de4de0(Ptr) -> Ptr)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00de_4df0, fields::member_address_00de4df0(Ptr) -> Ptr)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00de_4e00, fields::member_address_00de4e00(Ptr) -> Ptr)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00de_4e10, fields::member_address_00de4e10(Ptr) -> Ptr)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00de_e740, fields::point_to_path_get_type(Ptr) -> u32)).family(&HAVOK),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x00e0_f700, fields::identity_00e0f700(Ptr, u32) -> Ptr)).family(&HAVOK),
        2,
        false,
    );
    check_values(Diff::new(entry!(0x00e3_2ed0, fields::hka_spline_compressed_animation_get_num_data_chunks(Ptr, u32, u32) -> u32)).family(&HAVOK), 3, false);
    check_values(
        Diff::new(entry!(0x00e3_df50, fields::identity_00e3df50(Ptr, u32) -> Ptr)).family(&HAVOK),
        2,
        false,
    );
}

#[test]
fn global_from_00c66230() {
    check_global(
        Diff::new(entry!(
            0x00c6_6230,
            fields::bhk_world_set_pick_count_override(u8)
        ))
        .family(&HAVOK),
        1,
        0x0126_77a3,
        false,
    );
    check_global(
        Diff::new(entry!(0x00cb_bfb0, fields::write_u32_00cbbfb0(u32))).family(&HAVOK),
        1,
        0x0126_8418,
        false,
    );
    check_global(
        Diff::new(entry!(0x00cb_bfc0, fields::hk_memory_system_get_instance() -> u32))
            .family(&HAVOK),
        0,
        0x0126_8418,
        false,
    );
    check_global(Diff::new(entry!(0x00d4_7a00, fields::hk_default_builtin_type_registry_get_type_info_registry() -> u32)).family(&HAVOK), 0, 0x0126_9b18, false);
    check_global(Diff::new(entry!(0x00d4_7a10, fields::hk_default_builtin_type_registry_get_class_name_registry() -> u32)).family(&HAVOK), 0, 0x0126_9b14, false);
    check_global(Diff::new(entry!(0x00d4_7a20, fields::hk_default_builtin_type_registry_get_vtable_class_registry() -> u32)).family(&HAVOK), 0, 0x0126_9b10, false);
    check_global(
        Diff::new(entry!(0x00d6_1210, fields::read_u32_00d61210() -> u32)).family(&HAVOK),
        0,
        0x0126_8fb8,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_2e80, fields::read_u32_00d62e80() -> u32)).family(&HAVOK),
        0,
        0x0126_8fbc,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_3420, fields::read_u32_00d63420() -> u32)).family(&HAVOK),
        0,
        0x0126_8fc8,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_3dc0, fields::read_u32_00d63dc0() -> u32)).family(&HAVOK),
        0,
        0x0126_8fcc,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_4970, fields::read_u32_00d64970() -> u32)).family(&HAVOK),
        0,
        0x0126_8fd0,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_51e0, fields::read_u32_00d651e0() -> u32)).family(&HAVOK),
        0,
        0x0126_8fdc,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_61d0, fields::read_u32_00d661d0() -> u32)).family(&HAVOK),
        0,
        0x0126_8fe0,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_6b10, fields::read_u32_00d66b10() -> u32)).family(&HAVOK),
        0,
        0x0126_8ff0,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_6ed0, fields::read_u32_00d66ed0() -> u32)).family(&HAVOK),
        0,
        0x0126_8ff8,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_78e0, fields::read_u32_00d678e0() -> u32)).family(&HAVOK),
        0,
        0x0126_8ffc,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_7960, fields::read_u32_00d67960() -> u32)).family(&HAVOK),
        0,
        0x0126_9000,
        false,
    );
    check_global(
        Diff::new(
            entry!(0x00d6_8260, fields::hkp_toi_contact_point_viewer_get_process_tag() -> u32),
        )
        .family(&HAVOK),
        0,
        0x0126_9004,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_8820, fields::read_u32_00d68820() -> u32)).family(&HAVOK),
        0,
        0x0126_9008,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_88f0, fields::read_u32_00d688f0() -> u32)).family(&HAVOK),
        0,
        0x0126_900c,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_9180, fields::read_u32_00d69180() -> u32)).family(&HAVOK),
        0,
        0x0126_9010,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_9ab0, fields::viewer_process_id() -> u32)).family(&HAVOK),
        0,
        0x0126_901c,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_a1a0, fields::read_u32_00d6a1a0() -> u32)).family(&HAVOK),
        0,
        0x0126_9020,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d6_a870, fields::read_u32_00d6a870() -> u32)).family(&HAVOK),
        0,
        0x0126_9024,
        false,
    );
}

#[test]
fn global_from_00d6ad60() {
    check_global(
        Diff::new(entry!(0x00d6_ad60, fields::read_u32_00d6ad60() -> u32)).family(&HAVOK),
        0,
        0x0126_9028,
        false,
    );
    check_global(
        Diff::new(entry!(0x00d8_8040, fields::hk_set_out_of_memory_state(u32))).family(&HAVOK),
        1,
        0x0126_9200,
        false,
    );
    check_global(
        Diff::new(entry!(0x00dd_beb0, fields::read_u32_00ddbeb0() -> u32)).family(&HAVOK),
        0,
        0x0126_9cd4,
        false,
    );
    check_global(
        Diff::new(entry!(0x00dd_c820, fields::read_u32_00ddc820() -> u32)).family(&HAVOK),
        0,
        0x0126_9cd8,
        false,
    );
    check_global(
        Diff::new(entry!(0x00dd_cbe0, fields::read_u32_00ddcbe0() -> u32)).family(&HAVOK),
        0,
        0x0126_9cdc,
        false,
    );
}

#[test]
fn object_from_00c86420() {
    check_object(
        Diff::new(entry!(
            0x00c8_6420,
            fields::hkp_motion_set_deactivation_class(Ptr, u8)
        ))
        .family(&HAVOK),
        2,
        0,
        0xbe,
        false,
    );
    check_object(
        Diff::new(entry!(0x00c9_db80, fields::write_u32_00c9db80(Ptr))).family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(Diff::new(entry!(0x00c9_e3d0, fields::hkp_phantom_callback_shape_cast_ray_impl(Ptr, u32, u32, u32) -> u32)).family(&HAVOK), 4, 1,0, false);
    check_object(
        Diff::new(entry!(0x00cb_15b0, fields::hk_stream_reader_mark_supported(Ptr, Ptr) -> Ptr))
            .family(&HAVOK),
        2,
        1,
        0,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x00cb_15c0, fields::hk_stream_reader_seek_tell_supported(Ptr, Ptr) -> Ptr),
        )
        .family(&HAVOK),
        2,
        1,
        0,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x00cb_15f0, fields::hk_stream_writer_seek_tell_supported(Ptr, u32) -> u32),
        )
        .family(&HAVOK),
        2,
        1,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x00cb_8a70,
            fields::hkp_limited_hinge_constraint_data_set_max_linear_impulse(Ptr, f32)
        ))
        .family(&HAVOK),
        2,
        0,
        0xd8,
        true,
    );
    check_object(Diff::new(entry!(0x00cb_8a80, fields::hkp_limited_hinge_constraint_data_get_max_linear_impulse(Ptr) -> f32)).family(&HAVOK), 1, 0,0xd8, true);
    check_object(
        Diff::new(entry!(
            0x00cb_bfe0,
            fields::hk_memory_system_destructor(Ptr)
        ))
        .family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x00cb_e190,
            fields::hkp_hinge_constraint_data_set_max_linear_impulse(Ptr, f32)
        ))
        .family(&HAVOK),
        2,
        0,
        0xa8,
        true,
    );
    check_object(Diff::new(entry!(0x00cb_e1a0, fields::hkp_hinge_constraint_data_get_max_linear_impulse(Ptr) -> f32)).family(&HAVOK), 1, 0,0xa8, true);
    check_object(
        Diff::new(entry!(0x00cb_f1a0, fields::write_u32_00cbf1a0(Ptr))).family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00cd_29f0, fields::write_u32_00cd29f0(Ptr, u32))).family(&HAVOK),
        2,
        0,
        0x88,
        false,
    );
    check_object(
        Diff::new(entry!(0x00cd_2a00, fields::read_u32_00cd2a00(Ptr) -> u32)).family(&HAVOK),
        1,
        0,
        0x88,
        false,
    );
    check_object(Diff::new(entry!(0x00cd_8800, fields::hka_raycast_interface_cast_ray(Ptr, Ptr, u32, u32, u32, u32) -> Ptr)).family(&HAVOK), 6, 1,0, false);
    check_object(Diff::new(entry!(0x00cd_8810, fields::hka_raycast_interface_cast_ray_ov2(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK), 7, 1,0, false);
    check_object(Diff::new(entry!(0x00cd_f6c0, fields::hkp_malleable_constraint_data_get_wrapped_constraint_data(Ptr) -> Ptr)).family(&HAVOK), 1, 0,0xc, false);
    check_object(
        Diff::new(entry!(0x00cd_f6d0, fields::read_u32_00cdf6d0(Ptr) -> Ptr)).family(&HAVOK),
        1,
        0,
        0xc,
        false,
    );
    check_object(
        Diff::new(entry!(0x00ce_25f0, fields::write_u32_00ce25f0(Ptr, u32) -> Ptr)).family(&HAVOK),
        2,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00cf_86d0, fields::write_u32_00cf86d0(Ptr))).family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00cf_b050, fields::write_u8_00cfb050(u32, Ptr, u32) -> u32))
            .family(&HAVOK),
        3,
        1,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00cf_b1e0, fields::write_u8_00cfb1e0(Ptr, u8))).family(&HAVOK),
        2,
        0,
        0x1e23,
        false,
    );
    check_object(
        Diff::new(entry!(0x00cf_c590, fields::write_u32_00cfc590(Ptr))).family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d0_a1e0, fields::read_u8_00d0a1e0(Ptr) -> u8)).family(&HAVOK),
        1,
        0,
        0x68,
        false,
    );
}

#[test]
fn object_from_00d0a1f0() {
    check_object(
        Diff::new(entry!(0x00d0_a1f0, fields::write_u8_00d0a1f0(Ptr, u8))).family(&HAVOK),
        2,
        0,
        0x68,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d0_a290, fields::write_u8_00d0a290(Ptr, u32))).family(&HAVOK),
        2,
        0,
        0xc,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d0_ad80, fields::read_u8_00d0ad80(Ptr) -> bool)).family(&HAVOK),
        1,
        0,
        0x20,
        false,
    );
    check_object(Diff::new(entry!(0x00d1_f210, fields::hkp_single_shape_container_get_child_shape(Ptr, u32, Ptr) -> u32)).family(&HAVOK), 3, 0,4, false);
    check_object(
        Diff::new(entry!(0x00d2_4660, fields::write_u32_00d24660(Ptr))).family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x00d2_bd10, fields::hk_stdio_stream_reader_mark_supported(Ptr, u32) -> u32),
        )
        .family(&HAVOK),
        2,
        1,
        0,
        false,
    );
    check_object(Diff::new(entry!(0x00d2_bd20, fields::hk_stdio_stream_reader_seek_tell_supported(Ptr, u32) -> u32)).family(&HAVOK), 2, 1,0, false);
    check_object(
        Diff::new(
            entry!(0x00d2_bee0, fields::hk_stdio_stream_writer_mark_supported(Ptr, Ptr) -> Ptr),
        )
        .family(&HAVOK),
        2,
        1,
        0,
        false,
    );
    check_object(Diff::new(entry!(0x00d2_bef0, fields::hk_stdio_stream_writer_seek_tell_supported(Ptr, Ptr) -> Ptr)).family(&HAVOK), 2, 1,0, false);
    check_object(
        Diff::new(entry!(0x00d2_ce30, fields::hk_cpu_job_thread_pool_is_processing(Ptr) -> bool))
            .family(&HAVOK),
        1,
        0,
        0x13c,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d2_ce40, fields::hk_cpu_job_thread_pool_get_num_threads(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        0x130,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d4_6d40, fields::hk_class_get_name(Ptr) -> u32)).family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d4_6d50, fields::hk_class_get_parent(Ptr) -> u32)).family(&HAVOK),
        1,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d4_6d60, fields::hk_class_get_parent_ov2(Ptr) -> u32)).family(&HAVOK),
        1,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d4_6e20, fields::read_i32_00d46e20(Ptr) -> i32)).family(&HAVOK),
        1,
        0,
        0xc,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d4_6ef0, fields::read_i32_00d46ef0(Ptr) -> i32)).family(&HAVOK),
        1,
        0,
        0x14,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d4_6f70, fields::hk_class_get_num_declared_members(Ptr) -> i32))
            .family(&HAVOK),
        1,
        0,
        0x1c,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d4_70d0, fields::hk_class_get_object_size(Ptr) -> i32)).family(&HAVOK),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d4_70e0, fields::write_i32_00d470e0(Ptr, i32))).family(&HAVOK),
        2,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d4_7120, fields::hk_class_get_described_version(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        0x2c,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d4_9c40, fields::write_u32_00d49c40(Ptr, u32) -> Ptr)).family(&HAVOK),
        2,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d4_a170, fields::write_u32_00d4a170(Ptr, u32) -> Ptr)).family(&HAVOK),
        2,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d4_b3b0, fields::write_u32_00d4b3b0(Ptr, u32) -> Ptr)).family(&HAVOK),
        2,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d5_0500, fields::is_valid(Ptr, Ptr) -> Ptr)).family(&HAVOK),
        2,
        1,
        0,
        false,
    );
}

#[test]
fn object_from_00d541d0() {
    check_object(
        Diff::new(entry!(
            0x00d5_41d0,
            fields::hkp_ball_and_socket_constraint_data_set_max_linear_impulse(Ptr, f32)
        ))
        .family(&HAVOK),
        2,
        0,
        0x44,
        true,
    );
    check_object(Diff::new(entry!(0x00d5_41e0, fields::hkp_ball_and_socket_constraint_data_get_max_linear_impulse(Ptr) -> f32)).family(&HAVOK), 1, 0,0x44, true);
    check_object(Diff::new(entry!(0x00d5_4270, fields::hkp_ball_and_socket_constraint_data_is_valid(Ptr, Ptr) -> Ptr)).family(&HAVOK), 2, 1,0, false);
    check_object(
        Diff::new(entry!(0x00d5_5520, fields::get_num_child_shapes_in_shapes_subpart(u32) -> u32))
            .family(&HAVOK),
        1,
        0,
        0x18,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d5_71a0, fields::hkp_cylinder_shape_get_cylinder_radius(Ptr) -> f32))
            .family(&HAVOK),
        1,
        0,
        0x14,
        true,
    );
    check_object(
        Diff::new(entry!(0x00d5_e0c0, fields::read_u8_00d5e0c0(Ptr) -> u8)).family(&HAVOK),
        1,
        0,
        0x40,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d5_e2d0, fields::read_u32_00d5e2d0(Ptr) -> u32)).family(&HAVOK),
        1,
        0,
        0x34,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x00d5_fba0, fields::hk_free_list_allocator_get_memory_soft_limit(Ptr) -> u32),
        )
        .family(&HAVOK),
        1,
        0,
        0xa94,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x00d6_0530,
            fields::write_u8_00d60530(Ptr, Ptr, u32, u32, u32, u32)
        ))
        .family(&HAVOK),
        6,
        1,
        0,
        false,
    );
    check_object(Diff::new(entry!(0x00d6_0540, fields::hk_memory_block_server_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK), 2, 0,0, false);
    check_object(
        Diff::new(entry!(0x00d6_0800, fields::hk_oarchive_get_stream_writer(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d7_5120, fields::read_u32_00d75120(Ptr) -> u32)).family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d7_5200, fields::read_u32_00d75200(Ptr) -> u32)).family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d8_6910, fields::hk_class_member_get_struct_class(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d8_6920, fields::hk_class_member_get_class(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d8_6930, fields::read_u32_00d86930(Ptr) -> u32)).family(&HAVOK),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d8_7200, fields::hk_class_member_accessor_get_address(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x00d8_7370, fields::hk_class_member_accessor_get_class_member(Ptr) -> u32),
        )
        .family(&HAVOK),
        1,
        0,
        4,
        false,
    );
    check_object(Diff::new(entry!(0x00d9_2800, fields::hkp_simple_contact_constraint_data_is_valid(Ptr, Ptr) -> Ptr)).family(&HAVOK), 2, 1,0, false);
    check_object(
        Diff::new(entry!(0x00d9_fb30, fields::write_u32_00d9fb30(Ptr))).family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00d9_fb40, fields::write_u8_00d9fb40(Ptr, Ptr, u32) -> Ptr))
            .family(&HAVOK),
        3,
        1,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00da_0840, fields::hk_simple_localframe_get_parent_frame(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        0x5c,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x00da_0850,
            fields::hk_simple_localframe_set_parent_frame(Ptr, u32)
        ))
        .family(&HAVOK),
        2,
        0,
        0x5c,
        false,
    );
    check_object(
        Diff::new(entry!(0x00da_0890, fields::hk_simple_localframe_get_name(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        0x64,
        false,
    );
}

#[test]
fn object_from_00dafc80() {
    check_object(
        Diff::new(entry!(
            0x00da_fc80,
            fields::hkp_flag_cd_body_pair_collector_add_cd_body_pair(Ptr, u32, u32)
        ))
        .family(&HAVOK),
        3,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(entry!(0x00db_7890, fields::hk_crc32_stream_writer_is_ok(Ptr, Ptr) -> Ptr))
            .family(&HAVOK),
        2,
        1,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00db_7a70, fields::hk_static_class_name_registry_get_name(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x00db_b610, fields::hk_data_world_native_get_type(Ptr, Ptr) -> Ptr))
            .family(&HAVOK),
        2,
        1,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00db_ba20, fields::hk_data_array_impl_as_half(Ptr, Ptr, u32) -> Ptr))
            .family(&HAVOK),
        3,
        1,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00dc_0ec0, fields::read_u32_00dc0ec0(Ptr, u32, u32) -> u32))
            .family(&HAVOK),
        3,
        0,
        0x14,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x00dd_5290, fields::hkp_mopp_shape_mediator_get_num_primitives(Ptr) -> u32),
        )
        .family(&HAVOK),
        1,
        0,
        0xc,
        false,
    );
    check_object(Diff::new(entry!(0x00dd_5660, fields::hkp_mopp_cached_shape_mediator_get_num_primitives(Ptr) -> u32)).family(&HAVOK), 1, 0,0x18, false);
    check_object(
        Diff::new(entry!(0x00dd_fbb0, fields::write_u32_00ddfbb0(Ptr))).family(&HAVOK),
        1,
        0,
        0x10,
        false,
    );
    check_object(
        Diff::new(entry!(0x00de_3090, fields::write_u32_00de3090(Ptr))).family(&HAVOK),
        1,
        0,
        0xc,
        false,
    );
    check_object(
        Diff::new(entry!(0x00de_48e0, fields::read_f32_00de48e0(Ptr) -> f32)).family(&HAVOK),
        1,
        0,
        0x90,
        true,
    );
    check_object(
        Diff::new(entry!(0x00de_48f0, fields::read_f32_00de48f0(Ptr) -> f32)).family(&HAVOK),
        1,
        0,
        0x94,
        true,
    );
    check_object(
        Diff::new(entry!(0x00de_4900, fields::read_f32_00de4900(Ptr) -> f32)).family(&HAVOK),
        1,
        0,
        0x98,
        true,
    );
    check_object(
        Diff::new(entry!(0x00de_4910, fields::read_i32_00de4910(Ptr) -> i32)).family(&HAVOK),
        1,
        0,
        0x9c,
        false,
    );
    check_object(
        Diff::new(entry!(0x00de_5340, fields::read_f32_00de5340(Ptr) -> f32)).family(&HAVOK),
        1,
        0,
        0x88,
        true,
    );
    check_object(
        Diff::new(entry!(0x00de_5350, fields::read_f32_00de5350(Ptr) -> f32)).family(&HAVOK),
        1,
        0,
        0x84,
        true,
    );
    check_object(
        Diff::new(entry!(0x00de_5360, fields::read_i32_00de5360(Ptr) -> i32)).family(&HAVOK),
        1,
        0,
        0x80,
        false,
    );
    check_object(Diff::new(entry!(0x00de_e6b0, fields::hk_geometry_processing_const_function_evaluate(Ptr, u32) -> f32)).family(&HAVOK), 2, 0,4, true);
    check_object(Diff::new(entry!(0x00df_3110, fields::hk_kd_tree_builder_sparse_writer_hk_kd_tree_builder_sparse_writer(Ptr) -> Ptr)).family(&HAVOK), 1, 0,0x100, false);
    check_object(
        Diff::new(
            entry!(0x00df_6680, fields::hk_simple_localframe_get_num_child_frames(Ptr) -> i32),
        )
        .family(&HAVOK),
        1,
        0,
        0x54,
        false,
    );
    check_object(
        Diff::new(entry!(0x00df_8920, fields::read_f32_00df8920(Ptr) -> f32)).family(&HAVOK),
        1,
        0,
        0x10,
        true,
    );
    check_object(
        Diff::new(entry!(0x00e0_1500, fields::hk_memory_mesh_shape_get_name(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        0x2c,
        false,
    );
    check_object(
        Diff::new(entry!(0x00e0_2ee0, fields::hk_offset_only_stream_writer_tell(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x00e0_2f10, fields::hk_offset_only_stream_writer_is_ok(Ptr, Ptr) -> Ptr))
            .family(&HAVOK),
        2,
        1,
        0,
        false,
    );
}

#[test]
fn object_from_00e02f20() {
    check_object(Diff::new(entry!(0x00e0_2f20, fields::hk_offset_only_stream_writer_seek_tell_supported(Ptr, Ptr) -> Ptr)).family(&HAVOK), 2, 1,0, false);
    check_object(
        Diff::new(entry!(
            0x00e0_3160,
            fields::hk_object_copier_destructor(Ptr)
        ))
        .family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x00e0_5100,
            fields::write_u32_00e05100(Ptr, u32, u32)
        ))
        .family(&HAVOK),
        3,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x00e0_5240, fields::read_u32_00e05240(Ptr) -> bool)).family(&HAVOK),
        1,
        0,
        0x20,
        false,
    );
    check_object(Diff::new(entry!(0x00e0_5a00, fields::hk_memory_stream_reader_seek_tell_supported(Ptr, Ptr) -> Ptr)).family(&HAVOK), 2, 1,0, false);
    check_object(
        Diff::new(entry!(0x00e0_5a70, fields::hk_memory_stream_reader_tell(Ptr) -> i32))
            .family(&HAVOK),
        1,
        0,
        0xc,
        false,
    );
    check_object(
        Diff::new(entry!(0x00e0_9630, fields::read_u32_00e09630(Ptr) -> u32)).family(&HAVOK),
        1,
        0,
        0x40,
        false,
    );
    check_object(
        Diff::new(entry!(0x00e0_9bd0, fields::write_u32_00e09bd0(Ptr))).family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00e1_0a00, fields::write_u32_00e10a00(Ptr) -> Ptr)).family(&HAVOK),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x00e1_0a10,
            fields::hkp_primitive_drawer_set_display_handler(Ptr, Ptr)
        ))
        .family(&HAVOK),
        2,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00e1_14a0, fields::read_u32_00e114a0(Ptr) -> u32)).family(&HAVOK),
        1,
        0,
        0xe4,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x00e1_14f0,
            fields::write_u8_00e114f0(Ptr, u32, u32, u32)
        ))
        .family(&HAVOK),
        4,
        0,
        0x100,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x00e1_1500,
            fields::write_u8_00e11500(Ptr, u32, u32)
        ))
        .family(&HAVOK),
        3,
        0,
        0x100,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x00e1_1510,
            fields::write_u8_00e11510(Ptr, u32, u32)
        ))
        .family(&HAVOK),
        3,
        0,
        0x100,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x00e1_1520,
            fields::write_u8_00e11520(Ptr, u32, u32)
        ))
        .family(&HAVOK),
        3,
        0,
        0x100,
        false,
    );
    check_object(
        Diff::new(entry!(0x00e2_df50, fields::hk_memory_resource_handle_get_object(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x00e2_df60, fields::hk_memory_resource_container_get_name(Ptr, u32) -> u32),
        )
        .family(&HAVOK),
        2,
        0,
        8,
        false,
    );
    check_object(Diff::new(entry!(0x00e2_df70, fields::hk_memory_resource_container_get_num_containers(Ptr) -> u32)).family(&HAVOK), 1, 0,0x20, false);
    check_object(Diff::new(entry!(0x00e2_f8b0, fields::hka_wavelet_compressed_animation_get_num_original_frames(Ptr) -> u32)).family(&HAVOK), 1, 0,0x28, false);
    check_object(Diff::new(entry!(0x00e3_2ec0, fields::hka_spline_compressed_animation_get_num_original_frames(Ptr) -> u32)).family(&HAVOK), 1, 0,0x28, false);
    check_object(
        Diff::new(entry!(0x00e3_4990, fields::get_num_original_frames(Ptr) -> u32)).family(&HAVOK),
        1,
        0,
        0x28,
        false,
    );
    check_object(
        Diff::new(entry!(0x00e3_70a0, fields::hkp_vehicle_instance_calc_rpm(Ptr) -> f32))
            .family(&HAVOK),
        1,
        0,
        0xb8,
        true,
    );
    check_object(
        Diff::new(entry!(0x00e3_9e80, fields::read_f32_00e39e80(Ptr) -> f32)).family(&HAVOK),
        1,
        0,
        0x1c,
        true,
    );
    check_object(
        Diff::new(entry!(0x00e3_b490, fields::write_u8_00e3b490(Ptr, Ptr) -> Ptr)).family(&HAVOK),
        2,
        1,
        0,
        false,
    );
}

#[test]
fn object_from_00e3c260() {
    check_object(
        Diff::new(entry!(0x00e3_c260, fields::write_u8_00e3c260(Ptr, u8))).family(&HAVOK),
        2,
        0,
        0x40,
        false,
    );
    check_object(Diff::new(entry!(0x00e3_c610, fields::hkp_multi_ray_shape_cast_ray_impl(Ptr, Ptr, u32, u32) -> Ptr)).family(&HAVOK), 4, 1,0, false);
    check_object(
        Diff::new(entry!(0x00e3_d0d0, fields::write_u8_00e3d0d0(Ptr, u8))).family(&HAVOK),
        2,
        0,
        0x2c,
        false,
    );
    check_object(
        Diff::new(entry!(0x00e3_f510, fields::write_u32_00e3f510(Ptr, u32) -> Ptr)).family(&HAVOK),
        2,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x00e4_0ca0, fields::constructor_00e40ca0(Ptr, u32) -> Ptr))
            .family(&HAVOK),
        2,
        0,
        0,
        false,
    );
    check_object(Diff::new(entry!(0x00e4_1080, fields::hka_default_animated_reference_frame_get_duration(Ptr) -> f32)).family(&HAVOK), 1, 0,0x30, true);
    check_object(Diff::new(entry!(0x00e4_6780, fields::hkp_disable_entity_collision_filter_is_collision_enabled_ov3(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK), 7, 1,0, false);
    check_object(
        Diff::new(
            entry!(0x00e4_6790, fields::write_u8_00e46790(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        )
        .family(&HAVOK),
        6,
        1,
        0,
        false,
    );
    check_object(Diff::new(entry!(0x00e4_67a0, fields::hkp_disable_entity_collision_filter_is_collision_enabled_ov4(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK), 9, 1,0, false);
    check_object(
        Diff::new(entry!(0x00e4_67b0, fields::write_u8_00e467b0(Ptr, u32, u32, u32) -> u32))
            .family(&HAVOK),
        4,
        1,
        0,
        false,
    );
    check_object(Diff::new(entry!(0x00e4_8260, fields::hkp_default_world_memory_watch_dog_get_amount_of_free_heap_memory_requested(Ptr) -> u32)).family(&HAVOK), 1, 0,8, false);
    check_object(
        Diff::new(entry!(0x00e4_a030, fields::hk_memory_mesh_shape_get_num_sections(Ptr) -> i32))
            .family(&HAVOK),
        1,
        0,
        0xc,
        false,
    );
    check_object(
        Diff::new(entry!(0x00e6_0650, fields::read_u32_00e60650(Ptr) -> u32)).family(&HAVOK),
        1,
        0,
        0x1c,
        false,
    );
}
