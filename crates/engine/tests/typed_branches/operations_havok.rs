use super::*;
use engine_typed::havok::{operations, HAVOK};

#[test]
fn queries_from_00c681b0() {
    Diff::new(entry!(
        0x00c6_81b0,
        operations::bhk_on_startup_callback_operator()
    ))
    .with_paths(
        &[&[Arguments(&[]), Answer(0x00c6_8050, &[Sample(0)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c7_f4e0, operations::hk_vector4_is_ok3(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00c7_f4a0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c7_f500, operations::hkvector4_query_argument_2(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00c7_f4a0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ca_fbd0,
        operations::hkp_character_proxy_integrate_with_collectors(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00ca_de20, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_0c00, operations::hk_string_ptr_dtor(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00cb_0b10, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_0c10, operations::hk_string_ptr_operator_assign(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00cb_0b10, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_0c30, operations::hk_string_ptr_operator_assign_ov2(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x00cb_0b10, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_0c50,
        operations::hk_string_ptr_set(Ptr, Ptr, i32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00cb_0b10, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_1160, operations::hkstring_query_easy_alloc(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00cb_10d0, &[Sample(2)]),
                Answer(0x00c8_5690, &[Sample(3)]),
                Answer(0x00cb_1090, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_13c0, operations::hk_string_str_free(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 0x14),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00cb_1190, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_26e0, operations::hk_quaternion_set(Ptr, Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00cb_2550, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_2830,
        operations::hk_quaternion_set_and_normalize(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00cb_2550, &[Sample(2)]),
            Answer(0x0056_11c0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_f430, operations::setting_t_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x00cb_f2f0, &[Sample(1)]),
                Answer(0x0044_f4f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_01c0, operations::hkostream_query_offset(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Answer(0x00cc_0080, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_0d30, operations::hkphavoksnapshot_query_physics_data_class(Ptr, u32, u32, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Answer(0x00cc_0bc0, &[Sample(5)])]], false).run().assert_same();
    Diff::new(entry!(0x00cc_a4e0, operations::bhk_mopp_bv_tree_shape_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Answer(0x00c8_7c30, &[At(0)]),
                Set32(Global(0x0126_80f8), Bits(u32::MAX)),
                Set32(Global(0x0126_82cc), Sample(4)),
                Set32(Global(0x0126_8654), Sample(5)),
                Answer(0x00cc_a360, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00cd0c70() {
    Diff::new(entry!(0x00cd_0c70, operations::hk_free_list_memory_system_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00cd_09d0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00cd_1e20,
        operations::hkvisualdebugger_invoke(Ptr, u32, i32, u32, i32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00cd_1d80, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cd_5530,
        operations::hk_matrix3_set_mul_mat3_mat3(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00cd_55b0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cd_55a0, operations::hkmatrix3_invoke(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00cd_5050, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cd_e920,
        operations::invoke(Ptr, u32, i32, u32, i32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00cd_e880, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00ce_5300, operations::invoke_2(Ptr, Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ce_51f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cf_2160,
        operations::hk_swept_transform_util_warp_to_rotation(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00cf_1f80, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_5880, operations::query(Ptr) -> i32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00cf_5840, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cf_d660,
        operations::hkp_simple_constraint_contact_mgr_get_all_contact_point_ids(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00cf_d9f0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_4b50,
        operations::hk_job_queue_add_job(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00d0_4400, &[Sample(3)]),
            Answer(0x00d0_4b00, &[Sample(4)]),
            Answer(0x00d0_4420, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_5190, operations::hkjobqueue_query(Ptr, Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00d0_4e80, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_89c0,
        operations::hkpaabbtreeworldmanager_invoke_step(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00d0_8570, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_89d0,
        operations::hkpaabbtreeworldmanager_invoke_step_2(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00d0_8570, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_89e0,
        operations::hkpaabbtreeworldmanager_invoke_step_3(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00d0_8570, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d1_19c0, operations::get_aabb(Ptr, u32, u32)))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xa4),
                Region(1, 4),
                Answer(0x00d1_1650, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d1_d490,
        operations::hkaabbtreequeryutils_invoke(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[
                Sample(0),
                Sample(1),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
            ]),
            Answer(0x00d1_bfa0, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_00d1d530() {
    Diff::new(entry!(
        0x00d1_d530,
        operations::hkaabbtreequeryutils_invoke_2(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[
                Sample(0),
                Sample(1),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
            ]),
            Answer(0x00d1_ca00, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_ec30, operations::hkp_symmetric_agent_linear_cast_bv_tree_stream_agent_update_shape_collection_filter(Ptr, Ptr, Ptr, u32, u32))).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Answer(0x00d2_de20, &[Sample(5)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00d3_2030,
        operations::hkp_height_field_agent_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[
                Sample(0),
                Sample(1),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
            ]),
            Answer(0x00d3_1d30, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_2150,
        operations::hkp_height_field_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_17d0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_2170,
        operations::hkp_height_field_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_19e0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_3b70,
        operations::hkp_convex_list_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_39d0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_3c80,
        operations::hkp_convex_list_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_3b90, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_3da0,
        operations::hkp_convex_list_agent_linear_cast(u32, Ptr, Ptr, Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[
                Sample(0),
                Sample(1),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
            ]),
            Answer(0x00d3_3ca0, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_4aa0,
        operations::hkp_symmetric_agent_linear_cast_convex_list_update_shape_collection_filter(
            Ptr, Ptr, Ptr, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_38e0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_6960,
        operations::hkp_list_agent_linear_cast(Ptr, u32, u32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[
                Sample(0),
                Sample(1),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
            ]),
            Answer(0x00d3_6930, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_6cc0,
        operations::hkp_symmetric_agent_linear_cast_hkp_list_agent_update_shape_collection_filter(
            Ptr, u32, u32, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_68c0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_7690,
        operations::hkp_multi_ray_convex_agent_get_penetrations(u32, Ptr, Ptr, u32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_74f0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d3_9130, operations::query_2(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x00d3_90e0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d3_c590,
        operations::hkp_sphere_box_agent_get_penetrations(u32, u32, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_c440, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_e510,
        operations::hkp_sphere_capsule_agent_get_penetrations(Ptr, Ptr, Ptr, u32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_e330, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_fcc0,
        operations::hkp_sphere_sphere_agent_get_penetrations(Ptr, Ptr, Ptr, u32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d3_f6a0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_00d3fe70() {
    Diff::new(entry!(0x00d3_fe70, operations::query_3(u32, Ptr, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x00d3_fe10, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_06a0,
        operations::hkp_box_box_agent_get_closest_points(u32, u32, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d4_0470, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_08c0,
        operations::hkp_box_box_agent_get_penetrations(u32, u32, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d4_06c0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_3600,
        operations::hkp_symmetric_agent_linear_cast_transform_agent_update_shape_collection_filter(
            Ptr, Ptr, Ptr, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d4_2fc0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_6180,
        operations::hkp_symmetric_agent_linear_cast_bv_agent_update_shape_collection_filter(
            Ptr, Ptr, Ptr, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d4_5350, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d4_68a0, operations::memory_track_stream_writer_write(Ptr, u32, i32) -> i32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0xc),
            Answer(0x00d4_67c0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_6b20,
        operations::memory_track_stream_writer_clear(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x00d4_69e0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_6f60, operations::hk_class_get_member_ov2(Ptr, i32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d4_6f20, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_7fd0, operations::hk_type_info_release(Ptr) -> Ptr))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00d4_7fe0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d5_0bd0,
        operations::build_jacobian(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), Sample(2)]),
            Region(1, 0x68),
            Answer(0x00d6_f2b0, &[Sample(4)]),
            Answer(0x00d5_0640, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_ed70, operations::hk_solver_allocator_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00d5_e940, &[Sample(2)])]], false).run().assert_same();
    Diff::new(
        entry!(0x00d5_f260, operations::hk_leak_detect_allocator_block_alloc(Ptr, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00d5_f0a0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_f270,
        operations::hk_leak_detect_allocator_block_free(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00d5_f150, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_f290, operations::hk_leak_detect_allocator_buf_alloc(Ptr, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x00d5_f0a0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d5_f2b0,
        operations::hk_leak_detect_allocator_buf_free(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00d5_f150, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_03e0, operations::hk_free_list_allocator_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00d5_ffd0, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn queries_from_00d60aa0() {
    Diff::new(entry!(
        0x00d6_0aa0,
        operations::hk_oarchive_write_array32u(Ptr, Ptr, i32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00d6_0600, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_0b00,
        operations::hk_oarchive_write_array_float32(Ptr, Ptr, i32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00d6_0600, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_47f0, operations::invoke_step(Ptr, Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d6_4650, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6370, operations::invoke_step_2(Ptr, Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d6_6250, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6380, operations::invoke_step_3(Ptr, Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d6_62c0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_7150, operations::invoke_step_4(Ptr, Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d6_6f30, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_7160, operations::invoke_step_5(Ptr, Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d6_7020, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_9000,
        operations::hkp_convex_radius_viewer_invoke_step(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00d6_8e60, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d7_52d0, operations::hkgpconvexhull_query_implementation(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Answer(0x00d7_a180, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d7_5850,
        operations::hkgpconvexhull_invoke_implementation(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x00d7_ac40, &[Sample(2)]),
            Answer(0x00d7_4dd0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d7_6100, operations::hkgpconvexhull_test_implementation(Ptr, Ptr, u32, f32) -> bool)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0xc), Answer(0x00d7_b330, &[Sample(5)])]], true).run().assert_same();
    Diff::new(entry!(0x00d7_62f0, operations::hkgp_convex_hull_build_mass_properties(Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Answer(0x00d7_b600, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d7_6d80,
        operations::hkgp_convex_hull_impl_get_oriented_bounding_box(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0xc),
            Answer(0x00d8_1340, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d7_7bd0, operations::hkgpconvexhull_test_implementation_2(Ptr, i32, u32) -> bool)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0xc), Answer(0x00d8_2ad0, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x00d7_90a0, operations::hkgpconvexhull_query_implementation_2(Ptr, u32, u32, u32, f32) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Region(0,0xc), Answer(0x00d8_3430, &[Sample(6)])]], true).run().assert_same();
    Diff::new(entry!(
        0x00d7_c950,
        operations::hkgp_abstract_mesh_reset(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00d7_c200, &[Sample(1)]),
            Answer(0x00d7_c250, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_00d87180() {
    Diff::new(
        entry!(0x00d8_7180, operations::hk_class_member_accessor_construct(Ptr, u32, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00d8_7130, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d8_71a0, operations::hk_class_member_accessor_construct_ov2(Ptr, Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2)]), Region(1,8), Answer(0x00d8_7150, &[Sample(5)])]], false).run().assert_same();
    Diff::new(
        entry!(0x00d8_7210, operations::hk_class_member_accessor_as_pointer(Ptr, i32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d8_7220, operations::hk_class_member_accessor_as_cstring(Ptr, i32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d8_7230, operations::hk_class_member_accessor_as_string_ptr(Ptr, i32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d8_7250, operations::hkclassmemberaccessor_get_u32(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_7260, operations::hkclassmemberaccessor_get_u32_2(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_7270, operations::hkclassmemberaccessor_get_u32_3(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_7280, operations::hkclassmemberaccessor_get_u32_4(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_7290, operations::hkclassmemberaccessor_get_u32_5(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_72a0, operations::hkclassmemberaccessor_get_u32_6(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_72b0, operations::hkclassmemberaccessor_get_u32_7(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_72c0, operations::hkclassmemberaccessor_get_u32_8(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_72d0, operations::hkclassmemberaccessor_get_u32_9(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_72e0, operations::hkclassmemberaccessor_get(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_72f0, operations::hkclassmemberaccessor_get_2(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
}

#[test]
fn queries_from_00d87340() {
    Diff::new(
        entry!(0x00d8_7340, operations::hk_class_member_accessor_as_simple_array(Ptr, i32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d8_7350, operations::hk_class_member_accessor_as_homogeneous_array(Ptr, i32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4)]], false).run().assert_same();
    Diff::new(
        entry!(0x00d8_7360, operations::hk_class_member_accessor_as_variant(Ptr, i32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d9_a220, operations::query_offset(Ptr, u32) -> f32))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x24),
                Region(0, 0x20),
                Answer(0x00d9_a070, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_a240, operations::query_offset_2(Ptr, u32) -> f32))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x10),
                Region(0, 0x1c),
                Answer(0x00d9_a070, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_a480, operations::query_offset_3(Ptr, u32) -> f32))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x10),
                Region(0, 0x10),
                Region(4, 8),
                Set32(Member(0, 0xc), At(4)),
                Answer(0x00d9_a410, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_a4a0, operations::query_offset_4(Ptr, u32) -> f32))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x24),
                Region(0, 0x14),
                Region(4, 8),
                Set32(Member(0, 0x10), At(4)),
                Answer(0x00d9_a410, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_c2d0, operations::hkaabbtree_invoke(Ptr, u16)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d9_bef0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_2bc0, operations::hk_stack_tracer_create() -> Ptr))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00da_2b90, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00da_48e0,
        operations::hk_agent1n_machine_update_shape_collection_filter(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00da_44d0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00db_a320,
        operations::hkversionpatchmanager_invoke(Ptr, u32, i32, u32, i32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00db_a270, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00db_a340,
        operations::hkversionpatchmanager_invoke_2(Ptr, u32, i32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x00db_a320, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_bfa0, operations::hk_data_class_native_get_declared_member_info(Ptr, u32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x10), Answer(0x00d4_6f80, &[Sample(4)]), Answer(0x00db_be80, &[Sample(5)])]], false).run().assert_same();
    Diff::new(
        entry!(0x00db_bfd0, operations::hk_data_class_native_get_member_info(Ptr, u32, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x10),
            Answer(0x00d4_6f20, &[Sample(4)]),
            Answer(0x00db_be80, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_def0, operations::hkp_packfile_writer_add_section(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00db_dd40, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00db_df30,
        operations::hkp_packfile_writer_set_section_for_class(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00db_dd40, &[Sample(3)]),
            Answer(0x00d4_6d40, &[Sample(4)]),
            Answer(0x00d8_74d0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_00dc0ed0() {
    Diff::new(entry!(
        0x00dc_0ed0,
        operations::hk_native_resource_get_imports_exports(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0xc),
            Answer(0x00dc_08f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00dd_7510, operations::hkfreelist_construct(Ptr, u32, u32, u32, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00dd_7200, &[Sample(5)]),
            Answer(0x00dd_74b0, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00dd_7650, operations::hkfreelist_construct_2(Ptr, u32, u32, u32, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00dd_74b0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_8df0, operations::hk_large_block_allocator_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00dd_7ec0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00dd_ecb0,
        operations::invoke_3(Ptr, u32, i32, u32, i32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00dd_eab0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dd_ecd0,
        operations::invoke_4(Ptr, u32, i32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x00dd_ecb0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_71b0, operations::deleting_destructor_00df71b0(Ptr, u8) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00df_71d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_72c0, operations::query_offset_5(Ptr, Ptr) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x24),
                Answer(0x00df_7230, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_72e0, operations::query_offset_6(Ptr, Ptr) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Answer(0x00df_7230, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_7320, operations::query_offset_7(Ptr, Ptr, u32) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 6),
                Answer(0x00df_7230, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_8d90, operations::hkpcpuworldraycastjob_query_step(Ptr, Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00df_8aa0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_d360,
        operations::hk_type_info_registry_release(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x00df_d380, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_d370,
        operations::hk_type_info_registry_release_2(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x00df_d440, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_d670,
        operations::hk_type_info_registry_release_3(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x00df_d680, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_f460, operations::deleting_destructor_00dff460(Ptr, u8) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00df_f470, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_6c20, operations::hkpmoppdefaultassembler_query(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Answer(0x00e0_69a0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00e0d280() {
    Diff::new(entry!(
        0x00e0_d280,
        operations::hkmonitorstreamanalyzer_invoke_in_order(Ptr, u32, i32, u32, f32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00e0_c700, &[Sample(5)]),
            Answer(0x00e0_d180, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e1_18e0, operations::hkgpmesh_query_triangle_vertex_0(Ptr, Ptr, Ptr, u8) -> u8),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
            Region(1, 0x14),
            Answer(0x00e1_1710, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e2_38e0,
        operations::hkgp_abstract_mesh_reset_00e238e0(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00e2_34e0, &[Sample(1), Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e2_4a80,
        operations::hkgp_abstract_mesh_reset_00e24a80(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x00e2_39c0, &[Sample(1)]),
            Answer(0x00e2_3a10, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e2_98f0, operations::invoke_12(Ptr, Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00e2_9620, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e3_cd20,
        operations::invoke_step_6(Ptr, f32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x00e3_cc20, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e3_e020, operations::hkxvertexbuffer_query(Ptr, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00e3_dfb0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_2ac0, operations::hkp_vehicle_ray_cast_batching_manager_get_buffer_size(Ptr, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x16)]], false).run().assert_same();
    Diff::new(entry!(0x00e4_3010, operations::get_buffer_size(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x16),
                Answer(0x00e4_2fe0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e4_4ea0,
        operations::hkpprojectilegun_invoke(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x00e4_4cf0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e4_4f50,
        operations::hkp_projectile_gun_reset(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00e4_4eb0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_5890, operations::query_step(Ptr, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), At(2), At(3)]),
                Region(2, 0x20),
                Region(3, 0x20),
                Answer(0x00e4_55f0, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_5990, operations::query_step_2(Ptr, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), At(2), At(3)]),
                Region(2, 0x28),
                Region(3, 0x20),
                Answer(0x00e4_55f0, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_8ab0, operations::query_step_3(Ptr, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), At(2), At(3)]),
                Region(2, 0x20),
                Region(3, 0x20),
                Answer(0x00e4_8830, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_8b60, operations::query_step_4(Ptr, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), At(2), At(3)]),
                Region(2, 0x28),
                Region(3, 0x20),
                Answer(0x00e4_8830, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e5_33a0, operations::query_4(Ptr, f32, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00e5_3300, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00e54ad0() {
    Diff::new(entry!(0x00e5_4ad0, operations::query_5(Ptr) -> f32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00e5_35a0, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e5_4b00, operations::query_in_order(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00e5_4ae0, &[Sample(2)]),
                Answer(0x00e5_3350, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e5_c420,
        operations::invoke_13(Ptr, u32, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00e5_c370, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e5_c440,
        operations::invoke_14(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x00e5_c420, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e5_cec0,
        operations::hkxattributegroup_invoke(Ptr, u32, i32, u32, i32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00e5_cdb0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00c68a00() {
    Diff::new(entry!(
        0x00c6_8a00,
        operations::bhkworld_invoke_in_order(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00c6_7df0, &[Sample(2)]),
                Answer(0x00c6_7cd0, &[Sample(3)]),
                Answer(0x00c6_7bc0, &[Sample(4)]),
                Answer(0x00c6_7aa0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00c6_7df0, &[Sample(2)]),
                Answer(0x00c6_7cd0, &[Sample(3)]),
                Answer(0x00c6_7bc0, &[Sample(4)]),
                Answer(0x00c6_79a0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c6_8ec0, operations::bhkworld_test_offset(Ptr, Ptr, u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1), Sample(2)])],
                &[
                    Arguments(&[Bits(0x8000_0000), Sample(1), Sample(2)]),
                    Region(3, 0x10),
                    Set32(Member(3, 0xc), Zero),
                    Answer(0x00c4_3490, &[At(3)]),
                ],
                &[
                    Arguments(&[Bits(0x8000_0000), Sample(1), Sample(2)]),
                    Answer(0x00c4_3490, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x8000_0000), Sample(1), Sample(2)]),
                    Region(3, 0x10),
                    Set32(Member(3, 0xc), Bits(2)),
                    Answer(0x00c4_3490, &[At(3)]),
                    Answer(0x00c6_8900, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c6_bb70,
        operations::bhk_ni_collision_object_link_object(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(3, 0x34),
                Set32(Member(0, 8), At(3)),
                Answer(0x00a8_0ff0, &[Sample(2)]),
                Answer(0x00a6_3430, &[Sample(5)]),
                Answer(0x00c6_b980, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x00a8_0ff0, &[Sample(2)]),
                Answer(0x00a6_3430, &[Sample(5)]),
                Answer(0x00c6_b980, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_ba10,
        operations::bhk_ragdoll_controller_enable_ragdoll_feedback(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x28f),
                Set8(Member(0, 0x28c), Bits(1)),
                Set8(Member(0, 0x28e), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x28f),
                Set8(Member(0, 0x28c), Zero),
                Set8(Member(0, 0x28e), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x28e),
                Set8(Member(0, 0x28c), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x28f),
                Set8(Member(0, 0x28c), Zero),
                Set8(Member(0, 0x28e), Bits(1)),
                Answer(0x00c7_b6a0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_b410,
        operations::bhk_list_shape_link(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00c8_b2b0, &[Sample(2)]),
                Answer(0x00c8_4e50, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00c8_b310, &[Sample(3)]),
                Answer(0x00c8_4e50, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00ca_53b0, operations::bhkpackednitristripsshape_construct() -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Region(0, 0x14),
                    Answer(0x00c8_7c30, &[At(0)]),
                    Set32(Global(0x0126_80f8), Bits(u32::MAX)),
                    Set32(Global(0x0126_86d0), Sample(4)),
                    Set32(Global(0x0126_82d8), Sample(5)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_6670, operations::bhknitristripsshape_construct() -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Region(0, 0x14),
                    Answer(0x00c8_7c30, &[At(0)]),
                    Set32(Global(0x0126_80f8), Bits(u32::MAX)),
                    Set32(Global(0x0126_86d0), Sample(4)),
                    Set32(Global(0x0126_82e4), Sample(5)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_1fb0, operations::hkmap_query_m_hash_mod(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00cb_18f0, &[Bits(0x8000_0002)]),
                    Answer(0x00cb_19b0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00cb_18f0, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_2000, operations::hkmap_query_m_hash_mod_2(Ptr, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(0x7000_0000)),
                    Answer(0x00cb_1c60, &[Bits(0x6000_0002)]),
                    Answer(0x00cb_1d20, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00cb_1c60, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_84f0, operations::bhkorienthingedbodyaction_construct() -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Region(0, 0x10),
                    Answer(0x00c8_7c30, &[At(0)]),
                    Set32(Global(0x0126_8154), Bits(u32::MAX)),
                    Set32(Global(0x0126_8118), Sample(4)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_a2d0, operations::bhkragdolltemplate_query_operator_new() -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x00cb_a110, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_3b30, operations::bhkdashpotaction_query_operator_new() -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Region(0, 0x10),
                    Answer(0x00c8_7c30, &[At(0)]),
                    Set32(Global(0x0126_8154), Bits(u32::MAX)),
                    Set32(Global(0x0126_8194), Sample(4)),
                    Set32(Global(0x0126_85c4), Sample(5)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_7500, operations::bhkprismaticconstraint_construct() -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Region(0, 0x10),
                    Answer(0x00c8_7c30, &[At(0)]),
                    Set32(Global(0x0126_8188), Bits(u32::MAX)),
                    Set32(Global(0x0126_8618), Sample(4)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_b200, operations::bhkplaneshape_construct() -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Region(0, 0x14),
                    Answer(0x00c8_7c30, &[At(0)]),
                    Set32(Global(0x0126_80f8), Bits(u32::MAX)),
                    Set32(Global(0x0126_8f8c), Sample(4)),
                    Set32(Global(0x0126_866c), Sample(5)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cf_4d80, operations::hkp_binary_action_construct(Ptr, u32, u32, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Sample(3)]),
                Region(0, 0x20),
                Answer(0x00cb_0a60, &[Sample(9)]),
                Answer(0x00cf_4ca0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero, Sample(3)]),
                Region(0, 0x20),
                Answer(0x00cb_0a60, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_6b50, operations::clear(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 6),
                    Set16(Member(0, 4), Bits(0x8000)),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 8),
                    Set16(Member(0, 4), Zero),
                    Set32(Member(0, 0), Zero),
                    Set32(Global(0x0126_8794), Sample(4)),
                    Answer(0x00fd_f05c, &[Sample(5)]),
                    Answer(0x00fd_f100, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 8),
                    Set16(Member(0, 4), Zero),
                    Set32(Member(0, 0), Bits(0xffff_ffc1)),
                    Set32(Global(0x0126_8794), Sample(4)),
                    Answer(0x00fd_f05c, &[Sample(5)]),
                    Answer(0x00fd_f100, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Set16(Member(0, 4), Zero),
                    Set32(Member(0, 0), Bits(0xffff_fff1)),
                    Set32(Global(0x0126_8794), Sample(4)),
                    Answer(0x00fd_f05c, &[Sample(5)]),
                    Answer(0x00fd_f100, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00cf6bc0() {
    Diff::new(entry!(
        0x00cf_6bc0,
        operations::update_enter_critical_section(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 6),
                Set16(Member(0, 4), Bits(0x8000)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set16(Member(0, 4), Zero),
                Set32(Global(0x0126_8794), Sample(2)),
                Set32(Member(0, 0), Zero),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00d8_7a40, &[Sample(4)]),
                Answer(0x00fd_f100, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set16(Member(0, 4), Zero),
                Set32(Global(0x0126_8794), Sample(2)),
                Set32(Member(0, 0), Bits(0xffff_fff1)),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00d8_7a40, &[Sample(4)]),
                Answer(0x00fd_f100, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_6c10, operations::test_enter_critical_section(Ptr) -> bool))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 6),
                    Set16(Member(0, 4), Bits(0x8000)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 6),
                    Set16(Member(0, 4), Zero),
                    Set32(Global(0x0126_8794), Sample(2)),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Answer(0x00d8_7a40, &[Sample(4)]),
                    Answer(0x00fd_f100, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_6d30, operations::initialize_offset(Ptr)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 6),
                    Set16(Member(0, 4), Bits(0x8000)),
                ],
                &[Arguments(&[At(0)]), Region(0, 6), Set16(Member(0, 4), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cf_d720,
        operations::hkp_simple_constraint_contact_mgr_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x60),
                Region(1, 6),
                Set32(Member(0, 0x3c), At(1)),
                Set16(Member(1, 4), Bits(1)),
                Answer(0x00cb_3dd0, &[Sample(5)]),
                Answer(0x00cf_40b0, &[Sample(9)]),
                Answer(0x00cf_da50, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x60),
                Region(1, 6),
                Set32(Member(0, 0x3c), At(1)),
                Set16(Member(1, 4), Zero),
                Answer(0x00cf_40b0, &[Sample(9)]),
                Answer(0x00cf_da50, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_49d0,
        operations::hkjobqueue_update_offset(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c),
                Region(3, 0x20),
                Set32(Member(0, 0x18), At(3)),
                Answer(0x00d0_4400, &[Sample(2)]),
                Answer(0x00d0_44f0, &[Sample(5)]),
                Answer(0x00d0_4420, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1c),
                Region(3, 0x20),
                Set32(Member(0, 0x18), At(3)),
                Answer(0x00d0_4400, &[Sample(2)]),
                Answer(0x00d0_4420, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_8a90,
        operations::hkpaabbtreeworldmanager_update_offset(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 5),
                Set8(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x4a),
                Set8(Member(0, 4), Bits(1)),
                Answer(0x00d0_8940, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_99a0,
        operations::hkpaabbtreeworldmanager_invoke_offset(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Bits(1)),
                Answer(0x00d0_94a0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_ac40,
        operations::hkpkdtreeworldmanager_invoke_in_order(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Bits(1), Zero]),
                Answer(0x00d0_a560, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Sample(4)]),
                Answer(0x00d0_a560, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Bits(1), Bits(1)]),
                Answer(0x00d0_a810, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_c970,
        operations::hkp_continuous_simulation_reset_collision_information_for_entities(
            Ptr, u32, i32, u32, u32
        )
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, Zero, Sample(3), Bits(1)]),
                Answer(0x00cf_a430, &[Sample(5)]),
                Answer(0x00d0_c290, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Zero, Sample(3), Zero]),
                Answer(0x00cf_a430, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Bits(1), Sample(3), Bits(1)]),
                Region(1, 4),
                Answer(0x00cf_a430, &[Sample(5)]),
                Answer(0x00d0_c3e0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d1_d4a0, operations::hkaabbtreequeryutils_query(Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1), Sample(2)])],
                &[
                    Arguments(&[Bits(1), Sample(1), Sample(2)]),
                    Answer(0x00d1_c560, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d1_d4d0, operations::hkaabbtreequeryutils_query_2(Ptr, Ptr, Ptr, i32) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1), Sample(2), Sample(3)])],
            &[
                Arguments(&[Bits(1), Sample(1), Sample(2), Sample(3)]),
                Answer(0x00d1_c560, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d1_d500, operations::hkaabbtreequeryutils_query_3(Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1), Sample(2)])],
                &[
                    Arguments(&[Bits(1), Sample(1), Sample(2)]),
                    Answer(0x00d1_c560, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d1_d540, operations::hkaabbtreequeryutils_query_4(Ptr, Ptr, Ptr, i32) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1), Sample(2), Sample(3)])],
            &[
                Arguments(&[Bits(1), Sample(1), Sample(2), Sample(3)]),
                Answer(0x00d1_ce50, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d1_d570, operations::hk_aabb_tree_query_utils_query_aabb_uint(Ptr, Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[Zero, Sample(1), Sample(2)])], &[Arguments(&[Bits(1), Sample(1), Sample(2)]), Answer(0x00d1_d240, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00d2_7520,
        operations::hk_buffered_stream_writer_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x19),
                Region(7, 0x14),
                Set32(Member(0, 8), Bits(1)),
                Set8(Member(0, 0x18), Bits(1)),
                Answer(0x00d2_72e0, &[Sample(2)]),
                Answer(0x00c9_05b0, &[Sample(4)]),
                Answer(0x00c8_5750, &[At(7)]),
                Answer(0x00c8_5660, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x19),
                Region(7, 0x14),
                Set32(Member(0, 8), Zero),
                Set8(Member(0, 0x18), Bits(1)),
                Answer(0x00d2_72e0, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(7)]),
                Answer(0x00c8_5660, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x19),
                Set32(Member(0, 8), Zero),
                Set8(Member(0, 0x18), Zero),
                Answer(0x00d2_72e0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_be80, operations::hk_stdio_stream_writer_write(Ptr, Ptr, u32) -> i32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00ec_b086, &[Zero]),
                    Answer(0x00d2_be50, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00ec_b086, &[Bits(0x4000_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00d33740() {
    Diff::new(entry!(
        0x00d3_3740,
        operations::hkp_convex_list_agent_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x85),
                Region(1, 0xc),
                Set8(Member(0, 0x84), Zero),
                Answer(0x00d9_7250, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000), Sample(2)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Bits(0x80)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_3770,
        operations::hkp_convex_list_agent_invalidate_tim(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Bits(1)),
                Answer(0x00da_beb0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Zero),
                Answer(0x00da_3510, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_37a0,
        operations::hkp_convex_list_agent_warp_time(Ptr, f32, f32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Bits(1)),
                Answer(0x00da_bed0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Zero),
                Answer(0x00da_35f0, &[Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_37f0,
        operations::hkp_convex_list_agent_remove_point(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Bits(1)),
                Answer(0x00da_cb20, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_3810,
        operations::hkp_convex_list_agent_commit_potential(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Bits(1)),
                Answer(0x00da_cb60, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_3830,
        operations::hkp_convex_list_agent_create_zombie(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Bits(1)),
                Answer(0x00da_cba0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_7260, operations::hk_class_get_attribute(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x28),
                    Set32(Member(0, 0x24), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x28),
                    Set32(Member(0, 0x24), Bits(1)),
                    Answer(0x00d4_6cf0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_4950,
        operations::invoke_find_world_record(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d6_3ff0, &[Zero]),
                Answer(0x00d6_4800, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d6_3ff0, &[Bits(0x8000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_6160,
        operations::invoke_find_world_record_2(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d6_55e0, &[Zero]),
                Answer(0x00d6_5fc0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d6_55e0, &[Bits(0x8000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_6cb0,
        operations::hkpmousepickingviewer_invoke_offset(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x00d6_6c10, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_9160,
        operations::hkp_convex_radius_viewer_invoke_find_world(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d6_8a70, &[Zero]),
                Answer(0x00d6_9010, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00d6_8a70, &[Bits(0x8000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d9_db30,
        operations::hk_kd_tree_building_utils_build_tree_ov2(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x20),
                Set32(Member(1, 0x10), Bits(1)),
                Answer(0x00d9_d880, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x14),
                Set32(Member(1, 0x10), Bits(0x8000_0001)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00da_30a0, operations::construct_00da30a0(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(u32::MAX)]),
                    Region(0, 0x24),
                    Answer(0x00d2_b850, &[Sample(2)]),
                    Answer(0x00da_2de0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x24),
                    Answer(0x00d2_b850, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00db_7a80,
        operations::hk_version_util_recompute_class_member_offsets(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00dc_1230, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_a1a0, operations::hk_version_patch_manager_apply_patches_debug(Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x20), Set32(Member(0,0x1c),Zero), Set32(Member(0,0x10),Zero), Answer(0x00db_8000, &[Sample(5)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x20), Set32(Member(0,0x1c),Bits(1)), Answer(0x00db_8000, &[Sample(5)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x20), Set32(Member(0,0x1c),Zero), Set32(Member(0,0x10),Bits(1)), Answer(0x00db_8670, &[Zero]), Answer(0x00db_8000, &[Sample(5)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x20), Set32(Member(0,0x1c),Zero), Set32(Member(0,0x10),Bits(1)), Answer(0x00db_8670, &[Bits(1)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00db_ed30,
        operations::writer_write_string(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero]), Answer(0x00db_e790, &[Sample(2)])],
            &[
                Arguments(&[Zero, Bits(0x8000_0000)]),
                Answer(0x00d8_7800, &[Zero]),
                Answer(0x00db_e790, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x18),
                Answer(0x00d8_7800, &[Bits(u32::MAX)]),
                Answer(0x00cb_10d0, &[Sample(4)]),
                Answer(0x00db_e790, &[Sample(5)]),
                Answer(0x00d6_07b0, &[Sample(6)]),
                Answer(0x00d8_74d0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00dc0ef0() {
    Diff::new(entry!(
        0x00dc_0ef0,
        operations::hk_native_resource_call_destructors(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x14), Bits(1)),
                Answer(0x00dc_0de0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00dd_8480, operations::hk_large_block_allocator_underscore_alloc(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x18),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00dd_8180, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x18),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0x14), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00dd_8180, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xffff_fd00)]),
                Region(0, 0x18),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0x14), Bits(0xffff_fe01)),
                Answer(0x00dd_8180, &[Zero]),
                Answer(0x00dd_83c0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dd_8b20,
        operations::hklargeblockallocator_initialize_offset(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xac),
                Region(2, 8),
                Region(1, 4),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(0, 0xa8), Bits(0x3430_00a4)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xac),
                Region(2, 8),
                Region(5, 0x18),
                Region(1, 0xc),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(0, 0xa8), At(5)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_9330, operations::query_enter_critical_section(u32, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x1c),
                    Answer(0x00fd_f05c, &[Sample(4)]),
                    Answer(0x00dd_9270, &[Bits(0x8000_0000)]),
                    Answer(0x00fd_f100, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x1c),
                    Answer(0x00fd_f05c, &[Sample(4)]),
                    Answer(0x00dd_9270, &[Zero]),
                    Answer(0x00dd_92f0, &[Sample(7)]),
                    Answer(0x00fd_f100, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_caf0, operations::hk_debug_display_process_ctor(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Global(0x0126_9cdc), Zero),
                    Set32(Global(0x0126_81e0), Sample(8)),
                    Answer(0x00dd_cbc0, &[Sample(7)]),
                    Answer(0x00c9_9ce0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Global(0x0126_9cdc), Bits(1)),
                    Set32(Global(0x0126_81e0), Sample(8)),
                    Answer(0x00c9_9ce0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_b290,
        operations::hkp_mopp_bv_tree_shape_finish_loaded_object(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1), Sample(1)]),
                Answer(0x00df_b2d0, &[Sample(2)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_c810, operations::invoke_5(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Answer(0x00df_c850, &[Sample(2)]),
                ],
                &[Arguments(&[Zero, Sample(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cf20, operations::invoke_6(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Answer(0x00df_cf60, &[Sample(2)]),
                ],
                &[Arguments(&[Zero, Sample(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0390, operations::invoke_7(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Answer(0x00e0_03d0, &[Sample(2)]),
                ],
                &[Arguments(&[Zero, Sample(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_04b0, operations::invoke_8(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Answer(0x00e0_04f0, &[Sample(2)]),
                ],
                &[Arguments(&[Zero, Sample(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_05d0, operations::invoke_9(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Answer(0x00e0_0610, &[Sample(2)]),
                ],
                &[Arguments(&[Zero, Sample(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0690, operations::invoke_10(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Answer(0x00e0_06d0, &[Sample(2)]),
                ],
                &[Arguments(&[Zero, Sample(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_0a40,
        operations::hkp_null_collision_filter_finish_loaded_object(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1), Sample(1)]),
                Answer(0x00e0_0a80, &[Sample(2)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0b60,
        operations::hkp_group_filter_finish_loaded_object(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1), Sample(1)]),
                Answer(0x00e0_0ba0, &[Sample(2)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_1210, operations::invoke_11(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Answer(0x00e0_1250, &[Sample(2)]),
                ],
                &[Arguments(&[Zero, Sample(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_4d30,
        operations::hk_class_update_metadata_inplace(u32, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1)]),
                Answer(0x00e0_4bb0, &[Sample(3)]),
                Answer(0x00e0_4cc0, &[Sample(4)]),
                Answer(0x00e0_4af0, &[Sample(5), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Answer(0x00e0_4af0, &[Sample(5), Sample(6)]),
            ],
            &[Arguments(&[Sample(0), Sample(1), Bits(0x4000_0000)])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00e07510() {
    Diff::new(entry!(
        0x00e0_7510,
        operations::hkp_mopp_default_assembler_init_top_down(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4)]),
                Region(1, 0x3b),
                Set8(Member(1, 0x3a), Bits(1)),
                Answer(0x00e0_7070, &[Sample(6)]),
                Answer(0x00e0_6b50, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4)]),
                Region(1, 0x3b),
                Set8(Member(1, 0x3a), Zero),
                Answer(0x00e0_6b50, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e3_cad0, operations::get_step(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x64),
                    Set32(Member(0, 0x60), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x7c),
                    Set32(Member(0, 0x60), Zero),
                    Set32(Member(0, 0x6c), Zero),
                    Set32(Member(0, 0x78), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x70),
                    Set32(Member(0, 0x60), Zero),
                    Set32(Member(0, 0x6c), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x7c),
                    Set32(Member(0, 0x60), Zero),
                    Set32(Member(0, 0x6c), Zero),
                    Set32(Member(0, 0x78), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e4_4cf0,
        operations::hkpprojectilegun_update_remove_reference(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 0xc),
                Set32(Member(0, 0x10), At(1)),
                Set32(Member(1, 8), Zero),
                Answer(0x00c9_05b0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 0xc),
                Set32(Member(0, 0x10), At(1)),
                Set32(Member(1, 8), Bits(1)),
                Answer(0x00e4_4cc0, &[Sample(3)]),
                Answer(0x00c9_05b0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e4_5fb0,
        operations::hkpgravitygun_invoke_offset(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x28),
                Set32(Member(0, 0x24), Bits(1)),
                Answer(0x00e4_5e60, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x28),
                Set32(Member(0, 0x24), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00c68ae0() {
    Diff::new(entry!(0x00c6_8ae0, operations::bhkworld_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x00c6_7f20, &[Sample(1)]),
                    Answer(0x00fd_f1c4, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x00c6_7f20, &[Sample(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Set32(Member(0, 0), At(2)),
                    Answer(0x00c6_7f20, &[Sample(1)]),
                    Answer(0x00fd_f1c4, &[Zero]),
                    Slot(2, 4, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c6_8de0,
        operations::bhk_world_update_debugger(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 4),
                Region(6, 0x1c),
                Set32(Member(0, 0x10), At(1)),
                Set32(Global(0x0126_835c), Sample(3)),
                Set32(Global(0x0126_77d0), At(6)),
                Set32(Member(6, 0x18), Zero),
                Slot(1, 0xc, &[Sample(2)]),
                Answer(0x00fd_f044, &[Sample(4)]),
                Answer(0x00cb_0da0, &[Sample(5)]),
                Answer(0x00c6_88b0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c6_88b0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 4),
                Region(6, 0x1c),
                Region(7, 4),
                Set32(Member(0, 0x10), At(1)),
                Set32(Global(0x0126_835c), Sample(3)),
                Set32(Global(0x0126_77d0), At(6)),
                Set32(Member(6, 0x18), At(7)),
                Slot(1, 0xc, &[Sample(2)]),
                Answer(0x00fd_f044, &[Sample(4)]),
                Answer(0x00cb_0da0, &[Sample(5)]),
                Slot(7, 0x24, &[Sample(8)]),
                Answer(0x00c6_88b0, &[Sample(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c7_a730, operations::bhkragdollcontroller_update(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0xc), Zero),
                    Slot(0, 4, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 8), Bits(1)),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 8), Bits(1)),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x00c7_6180, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 8), Bits(0xc01)),
                    Set32(Member(0, 0xc), Bits(0xc01)),
                    Answer(0x00c7_6180, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c7_fc60, operations::bhkutilfunctions_update(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(0, 0xc), Zero),
                    Slot(0, 4, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 8), Bits(1)),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 8), Bits(1)),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x00c7_f970, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 8), Bits(0xc01)),
                    Set32(Member(0, 0xc), Bits(0xc01)),
                    Answer(0x00c7_f970, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_0020, operations::bhkutilfunctions_query(Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x00c7_ffd0, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 4),
                    Answer(0x00c7_ffd0, &[At(1)]),
                    Slot(1, 0xe0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_1a90,
        operations::hk_map_base_u32_clear_and_deallocate(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 4),
                Set32(Member(0, 4), Zero),
                Answer(0x00cb_1a60, &[Sample(2)]),
                Answer(0x00cb_17e0, &[Sample(4)]),
                Slot(1, 8, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Answer(0x00cb_1a60, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_1e40,
        operations::hk_map_base_clear_and_deallocate(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 4), Zero),
                Answer(0x00cb_1e00, &[Sample(2)]),
                Slot(1, 8, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Answer(0x00cb_1e00, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_c550, operations::hkp_collision_dispatcher_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,6), Region(4,0x14), Region(5,4), Set32(Member(4,0x10),At(5)), Answer(0x00cf_c140, &[Sample(2)]), Answer(0x00c8_5750, &[At(4)]), Slot(5,8, &[Sample(6)])], &[Arguments(&[Bits(0x3430_0000), Zero]), Answer(0x00cf_c140, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00cf_d780, operations::hkp_simple_constraint_contact_mgr_factory_create_contact_mgr(Ptr, u32, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), At(1), At(2), Sample(3)]), Region(1,0x11), Region(2,0x11), Region(6,0x14), Region(7,4), Region(8,6), Region(0,0xc), Set32(Member(6,0x10),At(7)), Answer(0x00c8_5750, &[At(6)]), Slot(7,4, &[At(8)]), Answer(0x00cf_d670, &[Sample(11)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00d0_7030,
        operations::hk_statistics_collector_add_string_ptr(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), At(2)]),
                Region(2, 4),
                Set32(Member(2, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 4),
                Region(0, 4),
                Set32(Member(2, 0), Bits(0x8000_0000)),
                Answer(0x00cb_10d0, &[Sample(4)]),
                Answer(0x00d0_6f80, &[Sample(5)]),
                Slot(0, 0x14, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d1_82a0, operations::hkp3axissweep_initialize(u32, u32, i32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(3, 0x14),
                Region(4, 4),
                Region(5, 6),
                Set32(Member(3, 0x10), At(4)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[At(5)]),
                Answer(0x00d1_3bd0, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_a2d0, operations::hkp_3_axis_sweep_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,6), Region(3,0x14), Region(5,4), Set32(Member(3,0x10),At(5)), Answer(0x00d1_82e0, &[Sample(2)]), Answer(0x00c8_5750, &[At(3)]), Slot(5,8, &[Sample(6)])], &[Arguments(&[Bits(0x3430_0000), Zero]), Answer(0x00d1_82e0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00d2_72e0, operations::hk_buffered_stream_writer_flush(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00d2_7210, &[Sample(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(2, 4),
                    Set32(Member(0, 8), At(2)),
                    Answer(0x00d2_7210, &[Sample(1)]),
                    Slot(2, 0x14, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d3_3890,
        operations::hkp_convex_list_agent_cleanup(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Bits(1)),
                Answer(0x00da_d640, &[Sample(4)]),
                Slot(0, 0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Zero),
                Answer(0x00da_42b0, &[Sample(6)]),
                Slot(0, 0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d7_6940,
        operations::hkgp_convex_hull_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(4, 0x14),
                Region(5, 4),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00d7_ce20, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 8, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(7, 4),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0x10), At(7)),
                Slot(7, 0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d7_6ca0, operations::hkgp_convex_hull_construct(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(3, 0x14),
                    Region(4, 4),
                    Set32(Member(3, 0x10), At(4)),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 4, &[Bits(1)]),
                    Answer(0x00d7_f6a0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(3, 0x14),
                    Region(4, 4),
                    Set32(Member(3, 0x10), At(4)),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 4, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_00d76cf0() {
    Diff::new(entry!(0x00d7_6cf0, operations::hkgp_convex_hull_clone(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Region(5, 0x14),
                    Region(8, 0x14),
                    Region(9, 4),
                    Region(0, 0x14),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(5, 8), Bits(1)),
                    Set32(Member(8, 0x10), At(9)),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x00c8_5750, &[At(1), At(8)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d7_6ca0, &[At(5)]),
                    Answer(0x00d7_ce20, &[Sample(7)]),
                    Slot(9, 8, &[Sample(10)]),
                    Answer(0x00d7_f720, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Region(5, 0x14),
                    Region(0, 0x14),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(5, 8), Zero),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d7_6ca0, &[At(5)]),
                    Answer(0x00d7_f720, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Region(5, 0x14),
                    Region(0, 0x14),
                    Region(15, 4),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(5, 8), Zero),
                    Set32(Member(0, 0x10), At(15)),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d7_6ca0, &[At(5)]),
                    Answer(0x00d7_f720, &[Sample(12)]),
                    Slot(15, 4, &[Sample(16)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d7_d1c0, operations::hkgp_abstract_mesh_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,6), Region(7,0x14), Region(9,4), Set32(Member(7,0x10),At(9)), Answer(0x00d7_c250, &[Sample(3)]), Answer(0x00d7_c8d0, &[Sample(4)]), Answer(0x00d7_c200, &[Sample(5)]), Answer(0x00d7_c850, &[Sample(6)]), Answer(0x00c8_5750, &[At(7)]), Slot(9,8, &[Sample(10)])], &[Arguments(&[At(0), Zero]), Region(0,4), Answer(0x00d7_c250, &[Sample(3)]), Answer(0x00d7_c8d0, &[Sample(4)]), Answer(0x00d7_c200, &[Sample(5)]), Answer(0x00d7_c850, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(0x00da_cc00, operations::hkpgskfagent_update_memory_router(u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Bits(1)]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00da_cbd0, &[Sample(8)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Zero]), Region(4,0x14), Region(5,4), Region(9,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(9)]), Answer(0x00da_bf10, &[Sample(11)])]], false).run().assert_same();
    Diff::new(entry!(0x00db_a1e0, operations::hkversionpatchmanager_initialize() -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 6),
                Set32(Member(0, 0x10), At(1)),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
                Answer(0x00db_8540, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00db_e950,
        operations::hkbinarytagfilewriter_invoke_m_num_elems(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 4), Zero),
                Answer(0x00db_e920, &[Sample(2)]),
                Slot(1, 8, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Answer(0x00db_e920, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dc_0f20,
        operations::hk_native_resource_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(7, 0x14),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00dc_0de0, &[Sample(5)]),
                Answer(0x00c8_5750, &[At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(7, 0x14),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(7)]),
                Slot(8, 0x10, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dc_3b60,
        operations::hkdataobjectutil_invoke_m_num_elems(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 4), Zero),
                Answer(0x00dc_38f0, &[Sample(2)]),
                Slot(1, 8, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Answer(0x00dc_38f0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00dd_8700, operations::hk_large_block_allocator_critical_alloc(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 4),
                Slot(0, 4, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x9c),
                Region(4, 4),
                Set32(Member(0, 0x98), At(4)),
                Slot(0, 4, &[Zero]),
                Slot(4, 0x24, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x9c),
                Region(4, 4),
                Region(5, 4),
                Set32(Member(0, 0x98), At(4)),
                Slot(0, 4, &[Zero]),
                Slot(4, 0x24, &[At(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_5950, operations::query_slot(Ptr, u32, u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), At(2), Sample(3), At(4), Sample(5)]),
                Region(4, 4),
                Region(2, 0x24),
                Slot(4, 0x10, &[Sample(6)]),
                Answer(0x00e4_55f0, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_88a0, operations::query_slot_2(Ptr, u32, u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), At(2), Sample(3), At(4), Sample(5)]),
                Region(4, 4),
                Region(2, 0x24),
                Slot(4, 0x10, &[Sample(6)]),
                Answer(0x00e4_8830, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00c88930() {
    Diff::new(entry!(
        0x00c8_8930,
        operations::weapon_object_destructor(u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x00c8_86c0, &[Sample(2)]),
            Answer(0x00c8_1550, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c8_94d0, operations::weapon_object_weapon_object(u32, u32, u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(0,4), Answer(0x00c8_1600, &[Sample(6)]), Answer(0x00c8_92c0, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00c8_e9c0,
        operations::bhk_rigid_body_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set32(Global(0x0126_81bc), Sample(3)),
            Answer(0x00c8_da40, &[Sample(2)]),
            Answer(0x004e_e840, &[Sample(4)]),
            Answer(0x00c9_d620, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c8_eb00, operations::bhk_rigid_body_remove(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x00c8_e770, &[Sample(2)]),
                Answer(0x00c9_d590, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_da70, operations::hkpcharacterproxy_construct(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xa4),
                Answer(0x00ca_d500, &[Sample(19)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_0b80, operations::hk_string_ptr_hk_string_ptr_ov2(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Global(0x0126_8358), Sample(2)),
                Answer(0x00cb_0b10, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_0bd0, operations::hk_string_ptr_hk_string_ptr_ov3(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Global(0x0126_8358), Sample(2)),
                Answer(0x00cb_0b10, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_5990, operations::hkp_transform_shape_hkp_transform_shape(Ptr, Ptr, Ptr) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x18), Answer(0x00c9_0510, &[Sample(9)]), Answer(0x00cf_5950, &[Sample(10)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00d0_8fb0,
        operations::hkpaabbtreeworldmanager_update_offset_2(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x56),
            Answer(0x00d0_8c90, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_8fd0,
        operations::hkpaabbtreeworldmanager_update_offset_3(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x52),
            Answer(0x00d0_8c90, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_8ff0,
        operations::hkpaabbtreeworldmanager_update_offset_4(u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 8),
            Answer(0x00d0_8ac0, &[Sample(3)]),
            Answer(0x00d0_8b90, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_bc30, operations::construct_00d2bc30(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Answer(0x00d2_bbd0, &[Sample(6)]),
                Answer(0x00c9_0510, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bc70, operations::destructor_00d2bc70(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Answer(0x00c9_05b0, &[Sample(3)]),
                Answer(0x00d2_bc10, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_bfb0,
        operations::hkstdiostreamwriter_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x00d2_be50, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_4770,
        operations::hkp_simple_closest_contact_collector_reset(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x30),
            Set32(Global(0x0104_da48), Sample(1)),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_78c0, operations::construct_00d478c0(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x00d4_7860, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00d5e750() {
    Diff::new(entry!(0x00d5_e750, operations::construct(Ptr, u32, i32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x50),
                Answer(0x00d5_e6e0, &[Sample(13)]),
                Answer(0x00d5_e210, &[Sample(14)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_6cd0,
        operations::hkpmousepickingviewer_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x24),
            Answer(0x00d6_6c10, &[Sample(4)]),
            Answer(0x00dd_cc60, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d9_7970, operations::hk_kd_tree_hk_kd_tree(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x28),
                Answer(0x00d9_78d0, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d9_be30,
        operations::hk_aabb_tree_aabb_uint_clear(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x1c),
            Answer(0x00d9_be20, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d9_bed0, operations::hkaabbtree_clear(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Answer(0x00d9_be20, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_3080, operations::destructor_00da3080(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Answer(0x00da_2dc0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00db_0060,
        operations::initialize_shift(u32, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(1, 0x1c),
            Region(0, 0x1c),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dc_c5c0, operations::hk_istream_update_offset(u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Answer(0x00dc_c3b0, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dd_7360,
        operations::hk_free_list_free_all_free_blocks(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x14),
            Answer(0x00dd_71c0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dd_7430,
        operations::hkfreelist_update_offset(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x30),
            Region(1, 0x18),
            Answer(0x00dd_72a0, &[Sample(3), Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_8d40, operations::hk_large_block_allocator_hk_large_block_allocator(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x9c), Answer(0x00dd_7f10, &[Sample(5)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00dd_8d70,
        operations::hklargeblockallocator_update_offset(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x18),
            Region(0, 0xc4),
            Answer(0x00dd_8c20, &[Sample(2)]),
            Answer(0x00dd_8350, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_7300, operations::initialize(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 1),
                Answer(0x00df_7230, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_7c50, operations::hkp_mopp_default_assembler_assemble_cut_and_terminal_command(Ptr, Ptr, Ptr, Ptr) -> i32)).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2), Sample(3)]), Region(0,0x2c), Region(5,0x10), Region(1,0x60), Set32(Member(0,0x10),At(5)), Answer(0x00e0_6b20, &[Sample(4)]), Answer(0x00e0_6e00, &[Sample(8)]), Answer(0x00e0_7550, &[Sample(9)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00e4_2b00,
        operations::hkpvehicleraycastbatchingmanager_initialize_offset(Ptr, u32, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
            Region(0, 0x16),
            Region(3, 0x10),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e4_3060,
        operations::hkpvehiclelinearcastbatchingmanager_update_total_casts(Ptr, u32, u32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
            Region(0, 0x16),
            Region(3, 0x10),
            Answer(0x00e4_2fe0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00e44e70() {
    Diff::new(entry!(
        0x00e4_4e70,
        operations::hkpprojectilegun_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x00e4_4cf0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e6_1720, operations::hkx_mesh_section_copy_construct(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x28),
                Answer(0x00e6_1770, &[Sample(12)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}
