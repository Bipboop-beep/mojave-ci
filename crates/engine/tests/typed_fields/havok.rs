use super::FieldDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::havok::{fields, HAVOK};

#[test]
fn values_from_00c661c0() {
    Diff::new(entry!(0x00c6_61c0, fields::bhk_world_return_second_argument(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_values(3, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00c9_db70, fields::hkp_box_shape_get_num_collision_spheres_impl(Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_values(1, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c9_e1e0, fields::weld_contact_point_impl(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&HAVOK).with_values(8, false).run().assert_same();
    Diff::new(entry!(0x00c9_e810, fields::hkp_shape_phantom_get_motion_state(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_0a70, fields::hkstringptr_return_self(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_values(2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_3060, fields::bhk_rigid_body_t_get_r_t_t_i() -> u32))
        .family(&HAVOK)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_8b30, fields::hkp_limited_hinge_constraint_data_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ce_5360, fields::return_self_1(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_values(2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_45f0, fields::bhk_spring_damper_constraint_motor_get_rtti(Ptr) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_58f0, fields::get_container(Ptr) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_b070, fields::return_self_2(u32, u32, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_values(5, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_cc60, fields::hkp_simple_constraint_contact_mgr_get_constraint_instance(Ptr) -> Ptr)).family(&HAVOK).with_values(1, false).run().assert_same();
    Diff::new(entry!(0x00d2_1a50, fields::hkp_constraint_data_get_solver_results(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_values(2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_2ac0, fields::get_agent_1n_track(u32, u32) -> u32))
        .family(&HAVOK)
        .with_values(2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_2ad0, fields::get_agent_1n_track_ov2(u32, u32) -> u32))
        .family(&HAVOK)
        .with_values(2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_7280, fields::hk_class_get_flags(Ptr) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_8320, fields::return_self_3(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_values(2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_e5b0, fields::hkp_wheel_constraint_data_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_f0e0, fields::hkp_stiff_spring_constraint_data_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_f8c0, fields::prismatic_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_04f0, fields::get_scheme(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_0510, fields::get_type(Ptr) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d5_8d50, fields::hkp_convex_vertices_shape_get_plane_equations(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_values(1, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_d760, fields::hkp_convex_transform_shape_get_container(Ptr) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
}

#[test]
fn values_from_00d61470() {
    Diff::new(entry!(0x00d6_1470, fields::return_self_4(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_87b0, fields::member_address_at_34(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_values(2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8880, fields::member_address_at_28(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_values(2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d7_4ed0, fields::hkgpconvexhull_member_address_at_10(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_7c70, fields::return_self_5(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_values(3, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_9e60, fields::return_constant_9() -> u32))
        .family(&HAVOK)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_13b0, fields::member_address_at_10_1(u32) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_13c0, fields::member_address_at_10_2(u32) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_13d0, fields::member_address_at_20(u32) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_5ea0, fields::hkp_convex_translate_shape_get_container(Ptr) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_1150, fields::member_address_at_60_1(u32) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_1160, fields::member_address_at_70_1(u32) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_4de0, fields::member_address_at_60_2(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_4df0, fields::member_address_at_70_2(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_4e00, fields::member_address_at_80(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_4e10, fields::member_address_at_90(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_e740, fields::point_to_path_get_type(Ptr) -> u32))
        .family(&HAVOK)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_f700, fields::hkmonitorstreamanalyzer_return_self(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_values(2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_2ed0, fields::hka_spline_compressed_animation_get_num_data_chunks(Ptr, u32, u32) -> u32)).family(&HAVOK).with_values(3, false).run().assert_same();
    Diff::new(entry!(0x00e3_df50, fields::hkx_vertex_description_return_self(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_values(2, false)
        .run()
        .assert_same();
}

#[test]
fn global_from_00c66230() {
    Diff::new(entry!(
        0x00c6_6230,
        fields::bhk_world_set_pick_count_override(u8)
    ))
    .family(&HAVOK)
    .with_global(1, 0x0126_77a3, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_bfb0,
        fields::hkmemorysystem_write_memory_system_instance(u32)
    ))
    .family(&HAVOK)
    .with_global(1, 0x0126_8418, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_bfc0, fields::hk_memory_system_get_instance() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_8418, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_7a00, fields::hk_default_builtin_type_registry_get_type_info_registry() -> u32)).family(&HAVOK).with_global(0, 0x0126_9b18, false).run().assert_same();
    Diff::new(entry!(0x00d4_7a10, fields::hk_default_builtin_type_registry_get_class_name_registry() -> u32)).family(&HAVOK).with_global(0, 0x0126_9b14, false).run().assert_same();
    Diff::new(entry!(0x00d4_7a20, fields::hk_default_builtin_type_registry_get_vtable_class_registry() -> u32)).family(&HAVOK).with_global(0, 0x0126_9b10, false).run().assert_same();
    Diff::new(entry!(0x00d6_1210, fields::read_viewer_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_8fb8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_2e80, fields::hkpweldingviewer_read_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_8fbc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3420, fields::read_memory_viewer_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_8fc8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3dc0, fields::read_vehicle_viewer_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_8fcc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_4970, fields::read_swept_viewer_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_8fd0, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d6_51e0, fields::hkpsimulationislandviewer_read_viewer_process_tag() -> u32),
    )
    .family(&HAVOK)
    .with_global(0, 0x0126_8fdc, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d6_61d0, fields::hkp_shape_display_viewer_read_shape_viewer_process_id() -> u32),
    )
    .family(&HAVOK)
    .with_global(0, 0x0126_8fe0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_6b10, fields::read_phantoms_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_8ff0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6ed0, fields::read_mouse_picking_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_8ff8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_78e0, fields::read_inertia_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_8ffc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_7960, fields::read_toi_count_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_9000, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8260, fields::hkp_toi_contact_point_viewer_get_process_tag() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_9004, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8820, fields::read_inactive_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_9008, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_88f0, fields::read_active_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_900c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_9180, fields::hk_process_read_global_u32() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_9010, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_9ab0, fields::viewer_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_901c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_a1a0, fields::read_centre_of_mass_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_9020, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_a870, fields::hkpmidphaseviewer_read_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_9024, false)
        .run()
        .assert_same();
}

#[test]
fn global_from_00d6ad60() {
    Diff::new(entry!(0x00d6_ad60, fields::hkpbroadphaseviewer_read_process_id() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_9028, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_8040, fields::hk_set_out_of_memory_state(u32)))
        .family(&HAVOK)
        .with_global(1, 0x0126_9200, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_beb0, fields::read_global_u32_2() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_9cd4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_c820, fields::hk_process_read_registered_process_tag() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_9cd8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_cbe0, fields::read_global_u32_3() -> u32))
        .family(&HAVOK)
        .with_global(0, 0x0126_9cdc, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_00c86420() {
    Diff::new(entry!(
        0x00c8_6420,
        fields::hkp_motion_set_deactivation_class(Ptr, u8)
    ))
    .family(&HAVOK)
    .with_object(2, 0, 0xbe, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_db80,
        fields::hkpboxshape_write_global_u32(Ptr)
    ))
    .family(&HAVOK)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c9_e3d0, fields::hkp_phantom_callback_shape_cast_ray_impl(Ptr, u32, u32, u32) -> u32)).family(&HAVOK).with_object(4, 1,0, false).run().assert_same();
    Diff::new(entry!(0x00cb_15b0, fields::hk_stream_reader_mark_supported(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_object(2, 1, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_15c0, fields::hk_stream_reader_seek_tell_supported(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_object(2, 1, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_15f0, fields::hk_stream_writer_seek_tell_supported(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_object(2, 1, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_8a70,
        fields::hkp_limited_hinge_constraint_data_set_max_linear_impulse(Ptr, f32)
    ))
    .family(&HAVOK)
    .with_object(2, 0, 0xd8, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_8a80, fields::hkp_limited_hinge_constraint_data_get_max_linear_impulse(Ptr) -> f32)).family(&HAVOK).with_object(1, 0,0xd8, true).run().assert_same();
    Diff::new(entry!(
        0x00cb_bfe0,
        fields::hk_memory_system_destructor(Ptr)
    ))
    .family(&HAVOK)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_e190,
        fields::hkp_hinge_constraint_data_set_max_linear_impulse(Ptr, f32)
    ))
    .family(&HAVOK)
    .with_object(2, 0, 0xa8, true)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00cb_e1a0, fields::hkp_hinge_constraint_data_get_max_linear_impulse(Ptr) -> f32),
    )
    .family(&HAVOK)
    .with_object(1, 0, 0xa8, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_f1a0, fields::install_vtable_2(Ptr)))
        .family(&HAVOK)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cd_29f0,
        fields::hkpworldobject_write_u32_at_88(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_object(2, 0, 0x88, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cd_2a00, fields::hkpworldobject_read_u32_at_88(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0x88, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_8800, fields::hka_raycast_interface_cast_ray(Ptr, Ptr, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).with_object(6, 1,0, false).run().assert_same();
    Diff::new(entry!(0x00cd_8810, fields::hka_raycast_interface_cast_ray_ov2(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).with_object(7, 1,0, false).run().assert_same();
    Diff::new(entry!(0x00cd_f6c0, fields::hkp_malleable_constraint_data_get_wrapped_constraint_data(Ptr) -> Ptr)).family(&HAVOK).with_object(1, 0,0xc, false).run().assert_same();
    Diff::new(entry!(0x00cd_f6d0, fields::hkpmalleableconstraintdata_read_u32_at_c(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_object(1, 0, 0xc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ce_25f0, fields::hkaragdollinstance_install_vtable(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_object(2, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_86d0, fields::install_vtable_3(Ptr)))
        .family(&HAVOK)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_b050, fields::write_u8_1(u32, Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_object(3, 1, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_b1e0, fields::write_u8_at_1e23(Ptr, u8)))
        .family(&HAVOK)
        .with_object(2, 0, 0x1e23, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_c590, fields::install_vtable_4(Ptr)))
        .family(&HAVOK)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a1e0, fields::read_u8_at_68(Ptr) -> u8))
        .family(&HAVOK)
        .with_object(1, 0, 0x68, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_00d0a1f0() {
    Diff::new(entry!(0x00d0_a1f0, fields::write_u8_at_68(Ptr, u8)))
        .family(&HAVOK)
        .with_object(2, 0, 0x68, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a290, fields::write_u8_at_c(Ptr, u32)))
        .family(&HAVOK)
        .with_object(2, 0, 0xc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_ad80, fields::read_u8_at_20(Ptr) -> bool))
        .family(&HAVOK)
        .with_object(1, 0, 0x20, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_f210, fields::hkp_single_shape_container_get_child_shape(Ptr, u32, Ptr) -> u32)).family(&HAVOK).with_object(3, 0,4, false).run().assert_same();
    Diff::new(entry!(0x00d2_4660, fields::install_vtable_5(Ptr)))
        .family(&HAVOK)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bd10, fields::hk_stdio_stream_reader_mark_supported(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_object(2, 1, 0, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d2_bd20, fields::hk_stdio_stream_reader_seek_tell_supported(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_object(2, 1, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_bee0, fields::hk_stdio_stream_writer_mark_supported(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_object(2, 1, 0, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d2_bef0, fields::hk_stdio_stream_writer_seek_tell_supported(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_object(2, 1, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_ce30, fields::hk_cpu_job_thread_pool_is_processing(Ptr) -> bool))
        .family(&HAVOK)
        .with_object(1, 0, 0x13c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_ce40, fields::hk_cpu_job_thread_pool_get_num_threads(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0x130, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_6d40, fields::hk_class_get_name(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_6d50, fields::hk_class_get_parent(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_6d60, fields::hk_class_get_parent_ov2(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_6e20, fields::hkclass_read_i32_at_c(Ptr) -> i32))
        .family(&HAVOK)
        .with_object(1, 0, 0xc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_6ef0, fields::hkclass_read_i32_at_14(Ptr) -> i32))
        .family(&HAVOK)
        .with_object(1, 0, 0x14, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_6f70, fields::hk_class_get_num_declared_members(Ptr) -> i32))
        .family(&HAVOK)
        .with_object(1, 0, 0x1c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_70d0, fields::hk_class_get_object_size(Ptr) -> i32))
        .family(&HAVOK)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_70e0,
        fields::hkclass_write_i32_at_8(Ptr, i32)
    ))
    .family(&HAVOK)
    .with_object(2, 0, 8, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_7120, fields::hk_class_get_described_version(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0x2c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_9c40, fields::install_vtable_6(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_object(2, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_a170, fields::hkpstorageextendedmeshshape_write_triangles_storage_vtable(Ptr, u32) -> Ptr)).family(&HAVOK).with_object(2,
        0,
        0,
        false).run().assert_same();
    Diff::new(entry!(0x00d4_b3b0, fields::install_vtable_7(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_object(2, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_0500, fields::is_valid(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_object(2, 1, 0, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_00d541d0() {
    Diff::new(entry!(
        0x00d5_41d0,
        fields::hkp_ball_and_socket_constraint_data_set_max_linear_impulse(Ptr, f32)
    ))
    .family(&HAVOK)
    .with_object(2, 0, 0x44, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_41e0, fields::hkp_ball_and_socket_constraint_data_get_max_linear_impulse(Ptr) -> f32)).family(&HAVOK).with_object(1, 0,0x44, true).run().assert_same();
    Diff::new(
        entry!(0x00d5_4270, fields::hkp_ball_and_socket_constraint_data_is_valid(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_object(2, 1, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_5520, fields::get_num_child_shapes_in_shapes_subpart(u32) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0x18, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_71a0, fields::hkp_cylinder_shape_get_cylinder_radius(Ptr) -> f32))
        .family(&HAVOK)
        .with_object(1, 0, 0x14, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_e0c0, fields::read_u8_at_40(Ptr) -> u8))
        .family(&HAVOK)
        .with_object(1, 0, 0x40, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_e2d0, fields::read_u32_at_34(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0x34, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d5_fba0, fields::hk_free_list_allocator_get_memory_soft_limit(Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_object(1, 0, 0xa94, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_0530,
        fields::write_u8_2(Ptr, Ptr, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .with_object(6, 1, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_0540, fields::hk_memory_block_server_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_object(2, 0,0, false).run().assert_same();
    Diff::new(entry!(0x00d6_0800, fields::hk_oarchive_get_stream_writer(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d7_5120, fields::hkgpconvexhull_read_u32_1(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d7_5200, fields::hkgpconvexhull_read_u32_2(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_6910, fields::hk_class_member_get_struct_class(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_6920, fields::hk_class_member_get_class(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_6930, fields::hkclassmember_read_u32_at_8(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_7200, fields::hk_class_member_accessor_get_address(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_7370, fields::hk_class_member_accessor_get_class_member(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 4, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d9_2800, fields::hkp_simple_contact_constraint_data_is_valid(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_object(2, 1, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d9_fb30, fields::install_vtable_8(Ptr)))
        .family(&HAVOK)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_fb40, fields::hkpdefaulttoiresourcemgr_write_u8(Ptr, Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_object(3, 1, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_0840, fields::hk_simple_localframe_get_parent_frame(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0x5c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00da_0850,
        fields::hk_simple_localframe_set_parent_frame(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_object(2, 0, 0x5c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00da_0890, fields::hk_simple_localframe_get_name(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0x64, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_00dafc80() {
    Diff::new(entry!(
        0x00da_fc80,
        fields::hkp_flag_cd_body_pair_collector_add_cd_body_pair(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_object(3, 0, 4, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_7890, fields::hk_crc32_stream_writer_is_ok(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_object(2, 1, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_7a70, fields::hk_static_class_name_registry_get_name(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_b610, fields::hk_data_world_native_get_type(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_object(2, 1, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_ba20, fields::hk_data_array_impl_as_half(Ptr, Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_object(3, 1, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_0ec0, fields::hk_native_resource_read_u32_at_14(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_object(3, 0, 0x14, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_5290, fields::hkp_mopp_shape_mediator_get_num_primitives(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0xc, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00dd_5660, fields::hkp_mopp_cached_shape_mediator_get_num_primitives(Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_object(1, 0, 0x18, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dd_fbb0,
        fields::hkpshapedisplaybuilder_write_u32_at_10(Ptr)
    ))
    .family(&HAVOK)
    .with_object(1, 0, 0x10, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00de_3090,
        fields::hkpconvexradiusbuilder_write_u32_at_c(Ptr)
    ))
    .family(&HAVOK)
    .with_object(1, 0, 0xc, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00de_48e0, fields::read_f32_at_90(Ptr) -> f32))
        .family(&HAVOK)
        .with_object(1, 0, 0x90, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_48f0, fields::read_f32_at_94(Ptr) -> f32))
        .family(&HAVOK)
        .with_object(1, 0, 0x94, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_4900, fields::read_f32_at_98(Ptr) -> f32))
        .family(&HAVOK)
        .with_object(1, 0, 0x98, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_4910, fields::read_i32_at_9c(Ptr) -> i32))
        .family(&HAVOK)
        .with_object(1, 0, 0x9c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_5340, fields::read_f32_at_88(Ptr) -> f32))
        .family(&HAVOK)
        .with_object(1, 0, 0x88, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_5350, fields::read_f32_at_84(Ptr) -> f32))
        .family(&HAVOK)
        .with_object(1, 0, 0x84, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_5360, fields::read_i32_at_80(Ptr) -> i32))
        .family(&HAVOK)
        .with_object(1, 0, 0x80, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_e6b0, fields::hk_geometry_processing_const_function_evaluate(Ptr, u32) -> f32)).family(&HAVOK).with_object(2, 0,4, true).run().assert_same();
    Diff::new(entry!(0x00df_3110, fields::hk_kd_tree_builder_sparse_writer_hk_kd_tree_builder_sparse_writer(Ptr) -> Ptr)).family(&HAVOK).with_object(1, 0,0x100, false).run().assert_same();
    Diff::new(entry!(0x00df_6680, fields::hk_simple_localframe_get_num_child_frames(Ptr) -> i32))
        .family(&HAVOK)
        .with_object(1, 0, 0x54, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_8920, fields::read_f32_at_10(Ptr) -> f32))
        .family(&HAVOK)
        .with_object(1, 0, 0x10, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1500, fields::hk_memory_mesh_shape_get_name(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0x2c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2ee0, fields::hk_offset_only_stream_writer_tell(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2f10, fields::hk_offset_only_stream_writer_is_ok(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_object(2, 1, 0, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_00e02f20() {
    Diff::new(entry!(0x00e0_2f20, fields::hk_offset_only_stream_writer_seek_tell_supported(Ptr, Ptr) -> Ptr)).family(&HAVOK).with_object(2, 1,0, false).run().assert_same();
    Diff::new(entry!(
        0x00e0_3160,
        fields::hk_object_copier_destructor(Ptr)
    ))
    .family(&HAVOK)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_5100, fields::write_u32_at_8(Ptr, u32, u32)))
        .family(&HAVOK)
        .with_object(3, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_5240, fields::hkpackfiledata_read_u32_at_20(Ptr) -> bool))
        .family(&HAVOK)
        .with_object(1, 0, 0x20, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_5a00, fields::hk_memory_stream_reader_seek_tell_supported(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_object(2, 1, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_5a70, fields::hk_memory_stream_reader_tell(Ptr) -> i32))
        .family(&HAVOK)
        .with_object(1, 0, 0xc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_9630, fields::hkpmoppdefaultassembler_read_u32_at_40(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0x40, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_9bd0,
        fields::hkpmoppdefaultsplitter_write_vtable_base(Ptr)
    ))
    .family(&HAVOK)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e1_0a00, fields::write_u32(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e1_0a10,
        fields::hkp_primitive_drawer_set_display_handler(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_object(2, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e1_14a0, fields::hkgpmesh_read_u32_at_e4(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0xe4, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e1_14f0,
        fields::hkgpmesh_write_u8_at_100_1(Ptr, u32, u32, u32)
    ))
    .family(&HAVOK)
    .with_object(4, 0, 0x100, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e1_1500,
        fields::hkgpmesh_write_u8_at_100_2(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_object(3, 0, 0x100, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e1_1510,
        fields::hkgpmesh_write_u8_at_100_3(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_object(3, 0, 0x100, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e1_1520,
        fields::hkgpmesh_write_u8_at_100_4(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_object(3, 0, 0x100, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e2_df50, fields::hk_memory_resource_handle_get_object(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_df60, fields::hk_memory_resource_container_get_name(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_object(2, 0, 8, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e2_df70, fields::hk_memory_resource_container_get_num_containers(Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_object(1, 0, 0x20, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e2_f8b0, fields::hka_wavelet_compressed_animation_get_num_original_frames(Ptr) -> u32)).family(&HAVOK).with_object(1, 0,0x28, false).run().assert_same();
    Diff::new(entry!(0x00e3_2ec0, fields::hka_spline_compressed_animation_get_num_original_frames(Ptr) -> u32)).family(&HAVOK).with_object(1, 0,0x28, false).run().assert_same();
    Diff::new(entry!(0x00e3_4990, fields::get_num_original_frames(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0x28, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_70a0, fields::hkp_vehicle_instance_calc_rpm(Ptr) -> f32))
        .family(&HAVOK)
        .with_object(1, 0, 0xb8, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_9e80, fields::hkptyremarksinfo_read_f32_at_1c(Ptr) -> f32))
        .family(&HAVOK)
        .with_object(1, 0, 0x1c, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_b490, fields::hkpstiffspringchaindata_write_u8(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_object(2, 1, 0, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_00e3c260() {
    Diff::new(entry!(0x00e3_c260, fields::write_u8_at_40(Ptr, u8)))
        .family(&HAVOK)
        .with_object(2, 0, 0x40, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e3_c610, fields::hkp_multi_ray_shape_cast_ray_impl(Ptr, Ptr, u32, u32) -> Ptr),
    )
    .family(&HAVOK)
    .with_object(4, 1, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e3_d0d0, fields::write_u8_at_2c(Ptr, u8)))
        .family(&HAVOK)
        .with_object(2, 0, 0x2c, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e3_f510, fields::hkxenvironment_write_environment_vtable(Ptr, u32) -> Ptr),
    )
    .family(&HAVOK)
    .with_object(2, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_0ca0, fields::hkafootstepanalysisinfo_constructor(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_object(2, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e4_1080, fields::hka_default_animated_reference_frame_get_duration(Ptr) -> f32),
    )
    .family(&HAVOK)
    .with_object(1, 0, 0x30, true)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_6780, fields::hkp_disable_entity_collision_filter_is_collision_enabled_ov3(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).with_object(7, 1,0, false).run().assert_same();
    Diff::new(
            entry!(0x00e4_6790, fields::hkpdisableentitycollisionfilter_write_u8(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        )
        .family(&HAVOK).with_object(6,
        1,
        0,
        false).run().assert_same();
    Diff::new(entry!(0x00e4_67a0, fields::hkp_disable_entity_collision_filter_is_collision_enabled_ov4(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr)).family(&HAVOK).with_object(9, 1,0, false).run().assert_same();
    Diff::new(entry!(0x00e4_67b0, fields::write_u8_3(Ptr, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_object(4, 1, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_8260, fields::hkp_default_world_memory_watch_dog_get_amount_of_free_heap_memory_requested(Ptr) -> u32)).family(&HAVOK).with_object(1, 0,8, false).run().assert_same();
    Diff::new(entry!(0x00e4_a030, fields::hk_memory_mesh_shape_get_num_sections(Ptr) -> i32))
        .family(&HAVOK)
        .with_object(1, 0, 0xc, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_0650, fields::read_u32_at_1c(Ptr) -> u32))
        .family(&HAVOK)
        .with_object(1, 0, 0x1c, false)
        .run()
        .assert_same();
}
