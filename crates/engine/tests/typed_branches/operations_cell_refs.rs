use super::*;
use engine_typed::cell_refs::{operations, CELL_REFS};

#[test]
fn queries_from_00435e20() {
    Diff::new(entry!(0x0043_5e20, operations::extra_friend_hits_get_hit_count(Ptr) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Answer(0x0043_5e40, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_81b0, operations::fixed_string_destruct(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0043_81d0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_8eb0, operations::mapmarkerdata_query(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0040_8da0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_8ed0, operations::map_marker_data_get_visible(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_8ef0, operations::map_marker_data_get_travel_loc(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_8f10, operations::map_marker_data_get_hidden(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_9090, operations::multi_bound_marker_data_differs(Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0043_90c0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_9150, operations::multi_bound_marker_data_is_default(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0043_9090, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_9320,
        operations::ni_alpha_property_destruct(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0043_92c0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_9340,
        operations::ni_alpha_property_set_field_1(Ptr, u16)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0043_9360, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_9390,
        operations::ni_alpha_property_set_field_5(Ptr, u16)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0043_9360, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_93e0,
        operations::ni_alpha_property_set_field_10(Ptr, u16)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0043_9360, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_a390, operations::door_teleport_data_get_teleport_world_location(Ptr, Ptr) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x0043_a3f0, &[Sample(2)]), Answer(0x0071_7e50, &[Sample(3)]), Answer(0x0043_a3c0, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x0043_aaf0, operations::model_model(Ptr, u32, Ptr, u8, u8) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Answer(0x0063_3c90, &[Sample(5)]),
                Answer(0x0066_b0d0, &[Sample(6)]),
                Answer(0x0043_ace0, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_ab70, operations::model_destructor(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0066_b0d0, &[Sample(1)]),
                Answer(0x0040_1030, &[Sample(3)]),
                Answer(0x0045_cec0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0043_b250, operations::modelloader_read_global_shared_property_second() -> Ptr),
    )
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[&[Arguments(&[]), Set32(Global(0x011f_4438), Sample(0))]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_0043b2a0() {
    Diff::new(
        entry!(0x0043_b2a0, operations::modelloader_read_global_shared_property_first() -> Ptr),
    )
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[&[Arguments(&[]), Set32(Global(0x011f_4444), Sample(0))]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_b750, operations::modelloader_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_1030, &[Sample(2)]),
                Answer(0x0066_b0d0, &[Sample(3), Sample(4)]),
                Answer(0x0045_cec0, &[Sample(5), Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_b9f0, operations::ni_fixed_string_query_offset(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0043_ba10, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_c0d0,
        operations::modelloader_invoke_set_flag_bit_2(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0044_ae60, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_c100,
        operations::modelloader_invoke_set_flag_bit_4(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0044_aea0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_c4c0,
        operations::bs_texture_palette_get_texture(u32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x011f_4468), Sample(3)),
            Answer(0x0066_b0d0, &[Sample(2)]),
            Answer(0x0043_c4f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_c4f0, operations::modelloader_test_texture_map_find(Ptr, u32, Ptr) -> bool),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0043_c530, &[Sample(3)]),
            Answer(0x00a6_1a60, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_c830, operations::modelloader_destruct_3(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0040_c110, &[Sample(1)]),
                Answer(0x00c3_cea0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_ccc0,
        operations::modelloader_invoke_set_flag_bit_4_2(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0044_aea0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_cf60,
        operations::modelloader_invoke_set_flag_bit_8(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0044_af30, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_d670,
        operations::queued_tree_billboard_finish(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0043_c550, &[Sample(1)]),
            Answer(0x0043_d690, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_d690,
        operations::iomanager_add_post_process_task(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x0120_2d98), Sample(1)),
            Answer(0x0043_d6b0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_daa0, operations::modelloader_finish(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0043_c610, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_e1b0,
        operations::queued_file_entry_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0044_b030, &[Sample(1)]),
            Answer(0x00c3_cea0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_e630, operations::queued_kf_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0045_cec0, &[Sample(1)]),
                Answer(0x0043_e1b0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_e840,
        operations::queued_anim_idle_cancel(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x40),
            Set32(Global(0x011c_3b3c), Sample(5)),
            Answer(0x00c3_cb70, &[Sample(3)]),
            Answer(0x0043_e810, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_0043e920() {
    Diff::new(entry!(0x0043_e920, operations::modelloader_destruct_4(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0043_e1b0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_eac0,
        operations::queued_replacement_kf_list_cancel(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x2c),
            Set32(Global(0x011c_3b3c), Sample(5)),
            Answer(0x00c3_cb70, &[Sample(3)]),
            Answer(0x0043_ea90, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_eff0,
        operations::queued_helmet_post_process(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0043_fb80, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_f1f0,
        operations::modelloader_invoke_set_flag_bit_1(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0044_ae20, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_fad0, operations::ni_pointer_address_of_offset(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc0)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_fb10,
        operations::queued_helmet_cancel(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x120),
            Set32(Global(0x011c_3b3c), Sample(5)),
            Answer(0x00c3_cb70, &[Sample(3)]),
            Answer(0x0043_fb50, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_05b0, operations::modelloader_invoke(Ptr, u8)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0044_05d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_06b0, operations::io_task_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0045_cec0, &[Sample(1)]),
                Answer(0x0044_0640, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_0eb0, operations::modelloader_destruct_5(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0043_fe40, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_14f0,
        operations::queued_reference_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0044_cbf0, &[Sample(1), Sample(2)]),
            Answer(0x0044_0eb0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_1980, operations::modelloader_destruct_6(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0044_0eb0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_1b80, operations::modelloader_destruct_7(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0044_14f0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_2040,
        operations::queued_file_load_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0044_b2c0, &[Sample(1)]),
            Answer(0x0045_cec0, &[Sample(2)]),
            Answer(0x0044_1d20, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_6dc0, operations::modelloader_query_offset(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Answer(0x0044_6de0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_6e30, operations::modelloader_read_global()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011c_3b3c), Sample(0)),
                Answer(0x0044_6cb0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_6f00, operations::modelloader_read_global_2() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011c_3b3c), Sample(0)),
                Answer(0x0044_6dc0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00446f10() {
    Diff::new(entry!(0x0044_6f10, operations::modelloader_read_global_3()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011c_3b3c), Sample(0)),
                Answer(0x0044_6f20, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_6f20,
        operations::modelloader_invoke_offset(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x2c),
            Answer(0x0044_6f40, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_6f90, operations::modelloader_read_global_4()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011c_3b3c), Sample(0)),
                Answer(0x0044_6fa0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_6fa0,
        operations::modelloader_invoke_offset_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x2c),
            Answer(0x0044_6fc0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_8a40, operations::modelloader_test_argument(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0044_8a60, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_f560, operations::modelloader_read_global_5() -> Ptr))
        .goes_by_address(&[0x0044_f570])
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011f_96a0), Sample(1)),
                Answer(0x0044_f570, &[Sample(0)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0049_ee60,
        operations::bgsautowater_invoke(Ptr, u8)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0049_ee80, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0049_f190, operations::bgsautowater_test_argument_4(Ptr, u32) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0049_f7d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0049_fe20,
        operations::bgs_decal_manager_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0062_2bc0, &[Sample(1)]),
            Answer(0x0066_b0d0, &[Sample(2), Sample(5), Sample(6)]),
            Answer(0x004a_4650, &[Sample(3)]),
            Answer(0x004e_d900, &[Sample(4)]),
            Answer(0x0045_cec0, &[Sample(7), Sample(8), Sample(11)]),
            Answer(0x004a_1a30, &[Sample(9)]),
            Answer(0x0049_fe00, &[Sample(10)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0049_fff0,
        operations::bgs_decal_manager_invoke_in_order(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x004a_0010, &[Sample(1)]),
            Answer(0x004a_0030, &[Sample(2)]),
            Answer(0x004a_03f0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_1a30,
        operations::bgsdecalmanager_destruct(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x004a_47b0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_3b70,
        operations::bgsdecalmanager_invoke_hit_array_constructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0062_6870, &[Sample(1)]),
            Answer(0x004a_3b50, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_3d20, operations::hkp_shape_ray_cast_output_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x004a_3d40, &[Sample(1)]),
                Answer(0x004a_3d80, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004a_3d40, operations::hkp_shape_ray_cast_collector_output_construct(Ptr) -> Ptr),
    )
    .family(&LEAVES)
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x004a_3d60, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_3f40,
        operations::hk_length_call_member_default_length_vector(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0045_8b20, &[Sample(2)]),
            Answer(0x004a_3f90, &[Sample(3)]),
            Answer(0x004a_3f10, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_3f90,
        operations::hk_length_call_member_hk_length(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x004a_3f10, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_004a40a0() {
    Diff::new(entry!(0x004a_40a0, operations::query_offset(Ptr) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x006a_7f50, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_40c0, operations::query_offset_2(Ptr) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x006b_9130, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_40e0, operations::tes_actor_base_data_query_offset(Ptr) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0047_c860, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4100, operations::test_offset(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004a_4120, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4140, operations::test_offset_2(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004a_4160, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4180, operations::test_offset_3(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004a_41a0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_41c0, operations::virtual_actor_path_handler_query_offset(Ptr) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004a_7bd0, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_41e0, operations::query_offset_3(Ptr) -> u16))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004a_4200, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4220, operations::bgs_save_form_buffer_get_form(Ptr) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x78)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4240, operations::query_elapsed_time_owner() -> f32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Answer(0x0047_6c00, &[Sample(0)]),
                Answer(0x004a_4260, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4c90, operations::bgsprimitive_query(Ptr, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_4cc0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_5200, operations::bgsprimitive_query_offset(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xbc),
                Answer(0x004a_5230, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_5230, operations::bgsprimitive_query_step(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_5250, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_6310, operations::ni_pointer_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0045_cec0, &[Sample(1)]),
                Answer(0x004a_7090, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_7130, operations::bgsprimitive_destruct(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004a_7c20, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_7c20, operations::bgsprimitive_invoke(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004a_7090, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_004aae50() {
    Diff::new(entry!(0x004a_ae50, operations::bipedanim_invoke(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004a_ae70, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_aff0,
        operations::bipedanim_invoke_objects_offset(Ptr, u32, u8, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x004a_b020, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_d050, operations::bipedanim_query_argument(Ptr, f32) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_d0c0, &[Sample(2)]),
                Answer(0x004a_d240, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_d270,
        operations::ni_cloning_process_destructor(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x004a_d1d0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_de20, operations::bipedanim_invoke_2(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004a_fc20, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_9ab0, operations::ragdolldata_test(Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004d_9ae0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004d_9fa0,
        operations::ragdolldata_invoke_argument(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x004d_9fc0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_e2d0, operations::renderer_query(Ptr, u8) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004d_e2b0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_4430, operations::teswater_query(f32) -> f32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004e_4450, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_4470, operations::teswater_query_2(f32) -> f32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004e_4490, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_44b0, operations::teswater_query_3(f32) -> f32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004e_44d0, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004e_7730, operations::teswater_query_4(Ptr, f32, u32, u32, bool, bool) -> u32),
    )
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
            Answer(0x004e_7770, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004e_a980, operations::ni_pointer_get_offset(u32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x138)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_a9a0, operations::ni_pointer_get_terrain_pointer_a(u32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_86a8), Sample(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_a9c0, operations::ni_pointer_get_terrain_pointer_b(u32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_8690), Sample(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_a9e0, operations::ni_pointer_get_terrain_pointer_c(u32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_86bc), Sample(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00527cb0() {
    Diff::new(entry!(
        0x0052_7cb0,
        operations::exterior_cell_loader_task_run(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x20),
            Region(2, 0x10),
            Set32(Member(0, 0x1c), At(2)),
            Answer(0x0052_8620, &[Sample(3)]),
            Answer(0x0055_71a0, &[Sample(5)]),
        ]],
        false,
    )
    .goes_by_address(&[0x00a7_1c40])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_7e50,
        operations::exteriorcellloader_invoke_in_order(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0052_7fc0, &[Sample(1)]),
            Answer(0x0052_8be0, &[Sample(2)]),
        ]],
        false,
    )
    .goes_by_address(&[0x00a7_1c40])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_8540,
        operations::exterior_cell_loader_cancel_all_cell_loads(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0052_7fc0, &[Sample(1)])]],
        false,
    )
    .goes_by_address(&[0x00a7_1c40])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_a040,
        operations::imagespacemodifierinstance_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0052_95c0, &[Sample(1)])]],
        false,
    )
    .goes_by_address(&[0x00a7_1c40])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_a650,
        operations::imagespacemodifierinstance_destruct_3(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0052_a040, &[Sample(1)])]],
        false,
    )
    .goes_by_address(&[0x00a7_1c40])
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_0700, operations::tesland_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0054_0780, &[Sample(1)])]],
            false,
        )
        .goes_by_address(&[0x00a7_1c40])
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_08e0, operations::tesland_destruct_2(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0054_0ad0, &[Sample(1)]),
                Answer(0x0048_3710, &[Sample(2)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a7_1c40])
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_6930, operations::tesobjectcell_address_of_offset(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x50)]], false)
        .goes_by_address(&[0x00a7_1c40])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0054_6c70,
        operations::tesobjectcell_invoke_detach_time_source(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0086_7e30, &[Sample(1)]),
            Answer(0x0054_6b10, &[Sample(2)]),
        ]],
        false,
    )
    .goes_by_address(&[0x00a7_1c40])
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_3300, operations::tesobjectcell_query_argument_1(u32) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0055_3320, &[Sample(1)])]],
            false,
        )
        .goes_by_address(&[0x00a7_1c40])
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_3520, operations::tesobjectcell_destruct(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0055_3540, &[Sample(1)])]],
            false,
        )
        .goes_by_address(&[0x00a7_1c40])
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_45b0, operations::tesobjectcell_invoke(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0055_45d0, &[Sample(1)])]],
            false,
        )
        .goes_by_address(&[0x00a7_1c40])
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_45d0, operations::tesobjectcell_invoke_2(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0055_45f0, &[Sample(1)])]],
            false,
        )
        .goes_by_address(&[0x00a7_1c40])
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_4880, operations::tesobjectcell_test(Ptr, u8) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0055_48a0, &[Sample(2)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a7_1c40])
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_8690, operations::tesobjectcell_construct(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0055_7d50, &[Sample(1)])]],
            false,
        )
        .goes_by_address(&[0x00a7_1c40])
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_86c0, operations::tesobjectcell_invoke_3(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0055_86e0, &[Sample(1)])]],
            false,
        )
        .goes_by_address(&[0x00a7_1c40])
        .run()
        .assert_same();
}

#[test]
fn queries_from_00559810() {
    Diff::new(entry!(
        0x0055_9810,
        operations::tesobjectcell_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0055_9c30, &[Sample(1)]),
            Answer(0x0048_3710, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_a020, operations::tesobjectcell_query_offset(Ptr) -> Ptr))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0055_a160, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0056_0c80, operations::hk_quaternion_query_quaternion_set_0(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Region(2, 4),
            Region(5, 4),
            Region(8, 4),
            Region(11, 4),
            Answer(0x0056_0d10, &[At(2), At(5), At(8), At(11)]),
            Answer(0x004f_5d90, &[Sample(4)]),
            Answer(0x0056_0cf0, &[Sample(7)]),
            Answer(0x0063_f790, &[Sample(10)]),
            Answer(0x0052_ce20, &[Sample(13)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_0d10, operations::tesobjectrefr_get_stride(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0056_21f0,
        operations::tesobjectrefr_invoke_offset(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0056_2210, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_31e0, operations::tesobjectrefr_test(Ptr, u32) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0056_3200, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0056_d710,
        operations::tesobjectrefr_destruct_2(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0056_d6c0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_d730, operations::tesobjectrefr_invoke(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0056_d780, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_d780, operations::tesobjectrefr_invoke_2(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0056_d7a0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0056_d7c0,
        operations::tesobjectrefr_destruct_4(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0056_d710, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_e0b0, operations::tesobjectrefr_query_offset(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0056_e180, &[Sample(1)]),
                Answer(0x0056_e270, &[Sample(2)]),
                Answer(0x0056_e120, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0056_e120,
        operations::tesobjectrefr_invoke_offset_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0056_e140, &[Sample(1)]),
            Answer(0x004b_4fc0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_e180, operations::tesobjectrefr_query_offset_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0056_e1e0, &[Sample(1)]),
                Answer(0x0054_07b0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e270, operations::tesobjectrefr_query_offset_3(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0056_e2a0, &[Sample(1)]),
                Answer(0x004b_4fa0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e4e0, operations::tesobjectrefr_construct_3(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0056_e180, &[Sample(1)]),
                Answer(0x0043_7c10, &[Sample(2)]),
                Answer(0x0053_8f40, &[Sample(3), Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e860, operations::tesobjectrefr_query_offset_4(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0056_e8d0, &[Sample(1)]),
                Answer(0x004b_4fa0, &[Sample(2)]),
                Answer(0x0056_e8a0, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00576800() {
    Diff::new(entry!(
        0x0057_6800,
        operations::tesobjectrefr_invoke_in_order(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0057_6830, &[Sample(2)]),
            Answer(0x0062_05e0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_7070,
        operations::tesobjectrefr_invoke_offset_3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0057_7090, &[Sample(1)]),
            Answer(0x0053_8f40, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_7c10, operations::hk_u_float8_query_offset(Ptr) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x009d_9f40, &[Sample(1)]),
                Answer(0x0046_0140, &[Sample(2)]),
                Answer(0x0057_7bf0, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_b700,
        operations::tesobjectrefr_invoke_in_order_3(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0057_b730, &[Sample(2)]),
            Answer(0x0061_ff30, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_b730, operations::tesobjectrefr_query_offset_5(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Answer(0x0057_b750, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_6480,
        operations::tesworldspace_invoke_set_climate(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x0103_1920), Sample(5)),
            Answer(0x0087_ce80, &[Sample(1)]),
            Answer(0x004f_ebb0, &[Sample(2)]),
            Answer(0x0044_2a80, &[Sample(3)]),
            Answer(0x0058_4150, &[Sample(4)]),
            Answer(0x0058_6110, &[Sample(6)]),
            Answer(0x0058_6130, &[Sample(7)]),
            Answer(0x0048_9100, &[Sample(8)]),
            Answer(0x0040_3d30, &[Sample(9)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_8a40, operations::tesworldspace_test(Ptr, u8) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0058_8a60, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_00437ab0() {
    Diff::new(entry!(0x0043_7ab0, operations::extra_patrol_ref_in_use_data_get_can_be_used_by(Ptr, Ptr) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x10), Set32(Member(1,0xc),Zero), Set32(Member(0,0xc),Zero)], &[Arguments(&[At(0), Zero]), Region(0,0x10), Set32(Member(0,0xc),Zero), Answer(0x0048_39c0, &[Zero])], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x10), Set32(Member(1,0xc),Bits(1)), Set32(Member(0,0xc),Zero), Answer(0x0048_39c0, &[Zero])], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x10), Region(4,4), Set32(Member(1,0xc),Bits(1)), Set32(Member(0,0xc),Zero), Answer(0x0048_39c0, &[At(4)]), Slot(4,0x22c, &[Bits(2)])], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x10), Region(4,4), Set32(Member(1,0xc),Bits(1)), Set32(Member(0,0xc),Zero), Answer(0x0048_39c0, &[At(4)]), Slot(4,0x22c, &[Zero]), Answer(0x0043_7b90, &[Bits(0x10)])], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x10), Region(4,4), Set32(Member(1,0xc),Bits(1)), Set32(Member(0,0xc),Zero), Answer(0x0048_39c0, &[At(4)]), Slot(4,0x22c, &[Zero]), Answer(0x0043_7b90, &[Zero]), Slot(4,0x100, &[Zero])], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x10), Region(4,4), Set32(Member(1,0xc),Bits(1)), Set32(Member(0,0xc),Zero), Answer(0x0048_39c0, &[At(4)]), Slot(4,0x22c, &[Zero]), Answer(0x0043_7b90, &[Zero]), Slot(4,0x100, &[Bits(0x20)]), Answer(0x0043_7bf0, &[Zero]), Answer(0x0043_7bd0, &[Bits(0x20)])], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x10), Region(4,4), Set32(Member(1,0xc),Bits(1)), Set32(Member(0,0xc),Zero), Answer(0x0048_39c0, &[At(4)]), Slot(4,0x22c, &[Zero]), Answer(0x0043_7b90, &[Zero]), Slot(4,0x100, &[Bits(0x20)]), Answer(0x0043_7bf0, &[Bits(1)])], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x10), Region(4,0x88), Set32(Member(1,0xc),Bits(1)), Set32(Member(0,0xc),Zero), Set8(Member(4,0x87),Zero), Answer(0x0048_39c0, &[At(4)]), Slot(4,0x22c, &[Zero]), Answer(0x0043_7b90, &[Zero]), Slot(4,0x100, &[Bits(0x20)]), Answer(0x0043_7bf0, &[Zero]), Answer(0x0043_7bd0, &[Zero]), Answer(0x0093_1850, &[Bits(1)])], &[Arguments(&[At(0), At(1)]), Region(1,0x10), Region(0,0x10), Region(4,4), Set32(Member(1,0xc),Bits(1)), Set32(Member(0,0xc),Zero), Answer(0x0048_39c0, &[At(4)]), Slot(4,0x22c, &[Zero]), Answer(0x0043_7b90, &[Zero]), Slot(4,0x100, &[Bits(0x20)]), Answer(0x0043_7bf0, &[Zero]), Answer(0x0043_7bd0, &[Zero]), Answer(0x0093_1850, &[Zero])]], false).run().assert_same();
    Diff::new(entry!(
        0x0043_bde0,
        operations::queued_file_notify_child_finished(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x24),
            Answer(0x0043_be10, &[Sample(3)]),
            Slot(0, 0x28, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_c890, operations::tes_model_construct(Ptr, Ptr, u32, u32, u8, u8) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(0, 0x44),
            Region(1, 4),
            Answer(0x00c3_ce60, &[Sample(6)]),
            Answer(0x0063_3c90, &[Sample(8)]),
            Slot(1, 0x14, &[Sample(12)]),
            Answer(0x00c3_cee0, &[Sample(13)]),
            Answer(0x00c3_cf60, &[Sample(14)]),
            Answer(0x0043_c7a0, &[Sample(15)]),
            Answer(0x0043_c7d0, &[Sample(16)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_e080,
        operations::queued_magic_item_check_finished(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1)]),
                Answer(0x0044_9110, &[Bits(1)]),
                Answer(0x0043_caa0, &[Zero]),
            ],
            &[Arguments(&[Bits(1)]), Answer(0x0044_9110, &[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Set32(Member(0, 8), Zero),
                Answer(0x0044_9110, &[Bits(0x80)]),
                Answer(0x0043_caa0, &[Bits(0x80)]),
                Answer(0x0040_ab70, &[Sample(4)]),
                Slot(0, 0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x0044_9110, &[Bits(0x80)]),
                Answer(0x0043_caa0, &[Bits(0x80)]),
                Answer(0x0040_ab70, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_ec20, operations::queued_head_queue_me(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Answer(0x0043_cc60, &[Sample(1)]),
                Answer(0x0065_7150, &[Sample(3)]),
                Slot(0, 0x28, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_ec60,
        operations::queued_head_check_finished(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(3, 4),
                Set32(Global(0x0120_2d98), At(3)),
                Answer(0x0043_caa0, &[Bits(1)]),
                Answer(0x0069_b080, &[Bits(1)]),
                Slot(3, 0x48, &[Sample(4)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x0043_caa0, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0043_caa0, &[Bits(0x80)]),
                Answer(0x0069_b080, &[Zero]),
                Answer(0x00c3_c930, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_08f0,
        operations::queued_reference_cancel(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x3c),
                Set32(Member(0, 0x38), Bits(1)),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x0044_9170, &[Sample(4)]),
                Answer(0x00c3_cb70, &[Sample(5)]),
                Answer(0x0044_09e0, &[Sample(12)]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x3c),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(0, 0x34), Zero),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x00c3_cb70, &[Sample(5)]),
                Answer(0x0044_09e0, &[Sample(12)]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x3c),
                Region(6, 4),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x28), At(6)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x00c3_cb70, &[Sample(5)]),
                Answer(0x0057_1080, &[Sample(8)]),
                Answer(0x0066_b0d0, &[Sample(9)]),
                Slot(6, 0x1cc, &[Sample(10)]),
                Answer(0x0044_09e0, &[Sample(12)]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x3c),
                Region(6, 4),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x28), At(6)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x00c3_cb70, &[Sample(5)]),
                Answer(0x0057_1080, &[Sample(8)]),
                Answer(0x0066_b0d0, &[Sample(9)]),
                Slot(6, 0x1cc, &[Sample(10)]),
                Answer(0x0044_09e0, &[Sample(12)]),
                Answer(0x008d_6f30, &[Bits(1), Sample(14)]),
                Answer(0x0044_0a10, &[Sample(15)]),
                Answer(0x0057_2350, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x3c),
                Region(6, 4),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x28), At(6)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Global(0x011c_3b3c), Sample(11)),
                Answer(0x00c3_cb70, &[Sample(5)]),
                Answer(0x0057_1080, &[Sample(8)]),
                Answer(0x0066_b0d0, &[Sample(9)]),
                Slot(6, 0x1cc, &[Sample(10)]),
                Answer(0x0044_09e0, &[Sample(12)]),
                Answer(0x008d_6f30, &[Bits(1), Sample(14), Sample(17)]),
                Answer(0x0044_0a10, &[Sample(15)]),
                Answer(0x0057_2350, &[Bits(1)]),
                Answer(0x0044_0a50, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0044_0dc0, operations::queued_reference_get_description(Ptr, u32, u32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2)]),
                Answer(0x0044_9130, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x2c),
                Region(4, 0x24),
                Set32(Member(0, 0x28), At(4)),
                Answer(0x0044_9130, &[Zero]),
                Answer(0x0044_0e30, &[Sample(6)]),
                Slot(4, 0x130, &[Sample(8)]),
                Answer(0x0040_6d00, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_1200, operations::queued_actor_queue_me(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Region(1, 4),
                    Set32(Member(0, 0x28), At(1)),
                    Set32(Global(0x011c_3b3c), Sample(3)),
                    Set32(Global(0x011d_ea3c), Zero),
                    Slot(1, 0x260, &[Sample(2)]),
                    Answer(0x0043_c130, &[Sample(4)]),
                    Answer(0x0093_6ef0, &[Zero]),
                    Answer(0x0044_1290, &[Sample(7), Sample(11)]),
                    Answer(0x008b_7b70, &[Zero]),
                    Answer(0x0043_fed0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Region(1, 4),
                    Set32(Member(0, 0x28), At(1)),
                    Set32(Global(0x011c_3b3c), Sample(3)),
                    Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                    Slot(1, 0x260, &[Sample(2)]),
                    Answer(0x0043_c130, &[Sample(4)]),
                    Answer(0x008b_7b70, &[Zero]),
                    Answer(0x0043_fed0, &[Sample(10)]),
                    Answer(0x0044_1290, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Region(1, 4),
                    Set32(Member(0, 0x28), At(1)),
                    Set32(Global(0x011c_3b3c), Sample(3)),
                    Set32(Global(0x011d_ea3c), Zero),
                    Slot(1, 0x260, &[Sample(2)]),
                    Answer(0x0043_c130, &[Sample(4)]),
                    Answer(0x0093_6ef0, &[Zero]),
                    Answer(0x0044_1290, &[Sample(7), Sample(11)]),
                    Answer(0x008b_7b70, &[Bits(1)]),
                    Answer(0x008b_7360, &[Sample(9)]),
                    Answer(0x0043_fed0, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_f4f0,
        operations::modelloader_destruct_11(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Region(2, 4),
            Answer(0x0044_f560, &[At(2)]),
            Slot(2, 8, &[Sample(3)]),
            Answer(0x0040_4950, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_0dd0,
        operations::bgsdecalmanager_invoke_text_set_screen_space_camera_data(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x004a_0e10, &[Bits(1)]),
                Slot(0, 0x190, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x004a_0e10, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_b020,
        operations::bipedanim_update_must_defer(Ptr, Ptr, u8, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Zero, Sample(3)]),
                Region(1, 0xc),
                Region(10, 4),
                Set32(Member(1, 8), Bits(1)),
                Set32(Member(1, 4), At(10)),
                Set32(Global(0x011c_3b3c), Sample(12)),
                Answer(0x004a_b130, &[Sample(5)]),
                Answer(0x008c_7aa0, &[Zero]),
                Answer(0x004a_b0c0, &[Sample(7)]),
                Slot(10, 0x14, &[Sample(11)]),
                Answer(0x0045_a5e0, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero, Sample(3)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Zero),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero, Sample(3)]),
                Region(1, 0xc),
                Region(10, 4),
                Set32(Member(1, 8), Bits(0x8000_0000)),
                Set32(Member(1, 4), At(10)),
                Set32(Global(0x011c_3b3c), Sample(12)),
                Answer(0x004a_b130, &[Sample(5)]),
                Answer(0x008c_7aa0, &[Bits(0x80)]),
                Answer(0x0045_37b0, &[Sample(8)]),
                Answer(0x0087_acb0, &[Sample(9)]),
                Slot(10, 0x14, &[Sample(11)]),
                Answer(0x0045_a5e0, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Bits(1), Sample(3)]),
                Region(1, 0xc),
                Region(10, 4),
                Set32(Member(1, 8), Bits(0x8000_0000)),
                Set32(Member(1, 4), At(10)),
                Set32(Global(0x011c_3b3c), Sample(12)),
                Answer(0x004a_b130, &[Sample(5)]),
                Answer(0x008c_7aa0, &[Bits(0x80)]),
                Answer(0x0045_37b0, &[Sample(8)]),
                Answer(0x0087_acb0, &[Sample(9)]),
                Slot(10, 0x14, &[Sample(11)]),
                Answer(0x0045_a5e0, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0055_4960,
        operations::tesobjectcell_get3_d(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0045_43c0, &[Bits(1)]),
                Answer(0x0054_5cb0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0045_43c0, &[Zero]),
                Answer(0x0054_5cb0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Answer(0x0045_43c0, &[At(2)]),
                Answer(0x0054_5cb0, &[Bits(0x4000_0000)]),
                Slot(2, 0xd8, &[Sample(4)]),
                Answer(0x0055_4a20, &[Sample(5)]),
                Answer(0x004b_6f90, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_5650, operations::tes_object_refr_get_world_location(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0057_5ca0, &[Sample(2)]),
                Slot(0, 0x1f4, &[Sample(3)]),
                Answer(0x0043_a3c0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_5690,
        operations::tes_object_refr_set_object_reference(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Answer(0x0047_53d0, &[Sample(3)]),
                Answer(0x0048_46a0, &[Sample(4)]),
                Slot(0, 0xfc, &[Bits(1)]),
                Answer(0x0055_e200, &[Sample(6)]),
                Slot(0, 0x1f8, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Answer(0x0047_53d0, &[Sample(3)]),
                Answer(0x0048_46a0, &[Sample(4)]),
                Slot(0, 0xfc, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_89b0,
        operations::tes_object_refr_add_lock_change(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0056_9140, &[Bits(1)]),
                Slot(0, 0x48, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x0056_9140, &[Zero]),
                Answer(0x0056_8e50, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Region(3, 4),
                Set32(Member(3, 0), Zero),
                Answer(0x0056_9140, &[Zero]),
                Answer(0x0056_8e50, &[At(3)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Region(3, 4),
                Region(4, 4),
                Set32(Member(3, 0), At(4)),
                Answer(0x0056_9140, &[Zero, Bits(1)]),
                Answer(0x0056_8e50, &[At(3)]),
                Slot(4, 0x48, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Region(3, 4),
                Set32(Member(3, 0), Bits(0x3434_0000)),
                Answer(0x0056_9140, &[Zero, Zero]),
                Answer(0x0056_8e50, &[At(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_0057b410() {
    Diff::new(entry!(0x0057_b410, operations::tesobjectrefr_get_slot(Ptr) -> bool))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Region(1, 4),
                    Set32(Member(0, 0x20), At(1)),
                    Slot(1, 0xb8, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_004381d0() {
    Diff::new(entry!(0x0043_81d0, operations::fixed_string_release(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Set32(Global(0x0109_b220), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Global(0x0109_b220), Zero),
                    Answer(0x0043_8210, &[Sample(3)]),
                    Answer(0x0040_19a0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_8f90,
        operations::multi_bound_marker_data_save(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0043_9150, &[Zero]),
                Answer(0x0048_5710, &[Sample(2)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x0043_9150, &[Bits(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_9060, operations::multi_bound_marker_data_compare(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0043_90c0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_a210,
        operations::door_teleport_data_set_connected_cells_public(Ptr, Ptr, u8)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Sample(2)])],
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2)]),
                Answer(0x0043_a2b0, &[Zero]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2)]),
                Answer(0x0043_a2b0, &[Bits(1)]),
                Answer(0x0054_6a40, &[Zero]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2)]),
                Answer(0x0043_a2b0, &[Bits(1)]),
                Answer(0x0054_6a40, &[Bits(1)]),
                Answer(0x0054_4390, &[Sample(5)]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2)]),
                Answer(0x0043_a2b0, &[Zero]),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0054_6a40, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2), Sample(2)]),
                Answer(0x0043_a2b0, &[Zero]),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0054_6a40, &[Bits(1)]),
                Answer(0x0054_4390, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_d5b0,
        operations::queued_texture_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Set32(Member(0, 0x38), Bits(1)),
                Answer(0x0043_d640, &[Sample(3)]),
                Answer(0x0043_bf80, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Set32(Member(0, 0x38), Zero),
                Answer(0x0043_bf80, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0043_d850, operations::tes_model_construct_2(Ptr, Ptr, Ptr, u32, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero, Sample(3), Sample(4)]),
                Region(0, 0x50),
                Answer(0x0043_c890, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1), Sample(3), Sample(4)]),
                Region(0, 0x50),
                Answer(0x0043_c890, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_e4b0, operations::queued_kf_finish(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Set32(Member(0, 0x30), Bits(1)),
                    Set32(Global(0x011c_3b3c), Sample(4)),
                    Answer(0x0043_e530, &[Zero]),
                    Answer(0x0044_7040, &[Zero]),
                    Answer(0x0044_83e0, &[Sample(6)]),
                    Answer(0x0044_b070, &[Sample(7)]),
                    Answer(0x0043_c610, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Set32(Member(0, 0x30), Zero),
                    Answer(0x0043_c610, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Set32(Member(0, 0x30), Bits(1)),
                    Set32(Global(0x011c_3b3c), Sample(4)),
                    Answer(0x0043_e530, &[Zero]),
                    Answer(0x0044_7040, &[Bits(1)]),
                    Answer(0x0043_c610, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_e770,
        operations::queued_anim_idle_check_finished(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0044_9110, &[Bits(1)]),
                Answer(0x0043_caa0, &[Zero]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x0044_9110, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0044_9110, &[Bits(1)]),
                Answer(0x0043_caa0, &[Bits(1)]),
                Answer(0x0043_d690, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_e7b0,
        operations::queued_anim_idle_post_process(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(5)),
                Answer(0x0044_9130, &[Zero]),
                Answer(0x0049_6cd0, &[Sample(4)]),
                Answer(0x0043_e810, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x30), Zero),
                Set32(Global(0x011c_3b3c), Sample(5)),
                Answer(0x0043_e810, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_e940,
        operations::queued_replacement_kf_finish(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x3c), Zero),
                Answer(0x0043_e4b0, &[Sample(1)]),
                Answer(0x0044_9130, &[Zero]),
                Answer(0x0043_d690, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Zero),
                Answer(0x0043_e4b0, &[Sample(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x3c), Bits(1)),
                Answer(0x0043_e4b0, &[Sample(1)]),
                Answer(0x0044_9130, &[Zero]),
                Answer(0x0043_e990, &[Sample(5)]),
                Answer(0x0043_d690, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_e9b0,
        operations::queued_replacement_kf_post_process(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Zero),
                Answer(0x0044_9130, &[Zero]),
                Answer(0x0049_0fa0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x0044_9130, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Bits(1)),
                Answer(0x0044_9130, &[Zero]),
                Answer(0x0049_0fa0, &[Sample(4)]),
                Answer(0x0043_ea30, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_ea30,
        operations::modelloader_update_task_state_at_least_4(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Zero),
                Answer(0x0044_9110, &[Bits(1)]),
                Answer(0x0043_caa0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Zero),
                Answer(0x0044_9110, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x2c), Zero),
                Answer(0x0044_9110, &[Bits(1)]),
                Answer(0x0043_caa0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(0xffff_fffd)),
                Set32(Member(0, 0x2c), Bits(0xffff_fffe)),
                Set32(Global(0x011c_3b3c), Sample(6)),
                Answer(0x0044_9110, &[Bits(1)]),
                Answer(0x0043_caa0, &[Bits(1)]),
                Answer(0x0043_ea90, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_f2b0, operations::queued_helmet_finish(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Zero),
                    Answer(0x0044_9130, &[Zero]),
                    Answer(0x0043_d690, &[Sample(3)]),
                    Answer(0x0043_c610, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Bits(1)),
                    Answer(0x0043_c610, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_18b0,
        operations::modelloader_call_member_reference_query(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x48),
                Set32(Member(0, 0x40), Bits(1)),
                Set32(Member(0, 0x44), Zero),
                Answer(0x005d_9f90, &[Sample(2)]),
                Answer(0x0043_ed90, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x48),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x44), Zero),
                Answer(0x005d_9f90, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x48),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x44), Bits(1)),
                Answer(0x005d_9f90, &[Sample(2)]),
                Answer(0x0043_fb80, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_3aa0,
        operations::modelloader_call_member_task_pointer_assign(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(1)),
                Answer(0x006f_74f0, &[Sample(2)]),
                Answer(0x00c3_c700, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Zero),
                Answer(0x006f_74f0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_6f40,
        operations::modelloader_invoke_current_thread_id(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0040_fc90, &[Zero]),
                Answer(0x0044_6f70, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_fc90, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00446fc0() {
    Diff::new(entry!(
        0x0044_6fc0,
        operations::modelloader_invoke_current_thread_id_2(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0040_fc90, &[Zero]),
                Answer(0x0044_6ff0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x0040_fc90, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_89b0,
        operations::model_loader_load_addon_nodes(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1)]),
                Answer(0x0044_8a80, &[Sample(3)]),
                Answer(0x00a5_bdd0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Bits(1)]),
                Answer(0x0044_8a80, &[Sample(3)]),
                Answer(0x00a5_bdd0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1), Bits(1)]),
                Answer(0x0044_8a80, &[Sample(3)]),
                Answer(0x00a5_bdd0, &[Bits(1)]),
                Answer(0x0044_8a40, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1), Bits(1)]),
                Answer(0x0044_8a80, &[Sample(3)]),
                Answer(0x00a5_bdd0, &[Bits(1)]),
                Answer(0x0044_8a40, &[Bits(1)]),
                Answer(0x0044_8a20, &[Zero]),
                Answer(0x0044_8a90, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_afe0, operations::modelloader_construct_14(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x0044_b010, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_b030, operations::modelloader_destruct_8(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0044_b050, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_b070, operations::modelloader_initialize(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0044_b050, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0044_b010, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_b0c0, operations::modelloader_construct_15(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x0044_b0f0, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_b160, operations::modelloader_destruct_9(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0044_b180, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_b220, operations::modelloader_initialize_2(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0044_b180, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0044_b0f0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_b270, operations::modelloader_construct_16(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x0044_b2a0, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_b2c0,
        operations::modelloader_destruct_10(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x0044_b2e0, &[Sample(2)]),
            ],
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_b300, operations::modelloader_initialize_3(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0044_b2e0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0044_b2a0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0d00, operations::tes_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Set32(Member(0, 0x64), Bits(1)),
                    Answer(0x0045_0d50, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Set32(Member(0, 0x64), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_fef0, operations::initialize_globals() -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_57f8), Zero),
                    Answer(0x0040_1000, &[Zero]),
                ],
                &[Arguments(&[]), Set32(Global(0x011c_57f8), Bits(1))],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_57f8), Zero),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0049_fcd0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_ff80, operations::initialize_globals_2()))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_57f8), Bits(1)),
                    Answer(0x0049_ffc0, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011c_57f8), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_0e10, operations::bgsdecalmanager_test_offset(Ptr, u32, u8) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1), Sample(2)]),
                    Answer(0x004a_0e50, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x209),
                    Answer(0x004a_0e50, &[Bits(0x80)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4040, operations::interface_manager_read_global() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x004a_4080, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_004afad0() {
    Diff::new(entry!(0x004a_fad0, operations::bipedanim_invoke_step(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 6),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x004a_fb00, &[Sample(3)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_52f0, operations::lip_synch_anim_load_from_file(u32) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(1)]), Answer(0x0045_6a20, &[Zero])],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0045_6a20, &[Bits(1)]),
                    Answer(0x00af_df20, &[Sample(2)]),
                    Answer(0x004d_5350, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_cd30, operations::renderer_query_in_order(Ptr, u32) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x004d_c160, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x004d_c160, &[Bits(1)]),
                    Answer(0x004d_cd60, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_cdb0, operations::renderer_query_adapter_list_pointer(u32) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x004d_ce30, &[Zero])],
                &[
                    Arguments(&[Zero]),
                    Region(2, 4),
                    Set32(Global(0x011c_70dc), At(2)),
                    Set32(Member(2, 0), Zero),
                    Answer(0x004d_ce30, &[Bits(0x8000_0000)]),
                ],
                &[
                    Arguments(&[Zero]),
                    Region(2, 4),
                    Set32(Global(0x011c_70dc), At(2)),
                    Set32(Member(2, 0), Bits(1)),
                    Answer(0x004d_ce30, &[Bits(0x8000_0000)]),
                    Answer(0x004d_cdf0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004e_5df0,
        operations::tes_water_system_remove_tes_object_from_water_group(Ptr, u32, u32, f32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Zero, Sample(3)])],
            &[
                Arguments(&[Sample(0), Bits(1), Zero, Sample(3)]),
                Answer(0x004e_59f0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Bits(1), Sample(3)]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1), Bits(1), Sample(3)]),
                Answer(0x004e_59f0, &[Bits(0x8000_0000)]),
                Answer(0x004e_5e50, &[Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_7d00,
        operations::exterior_cell_loader_task_post_process(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(1, 0x11),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(1, 0xc), Zero),
                Answer(0x0044_9130, &[Zero]),
                Answer(0x0052_8560, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(1, 0x11),
                Set32(Member(0, 0x1c), At(1)),
                Answer(0x0044_9130, &[Bits(1)]),
                Answer(0x0052_8560, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(1, 0x11),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(1, 0xc), Bits(1)),
                Set8(Member(1, 0x10), Zero),
                Answer(0x0044_9130, &[Zero]),
                Answer(0x0052_8560, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(1, 0x11),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(1, 0xc), Bits(1)),
                Set8(Member(1, 0x10), Bits(1)),
                Answer(0x0044_9130, &[Zero]),
                Answer(0x0052_87b0, &[Sample(6)]),
                Answer(0x0052_8560, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_7d80,
        operations::exterior_cell_loader_task_cancel(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(1, 0x10),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(1, 0xc), Bits(1)),
                Set32(Global(0x011d_ea10), Sample(4)),
                Answer(0x0045_11e0, &[Zero]),
                Answer(0x0052_8560, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(1, 0x10),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(1, 0xc), Zero),
                Answer(0x0052_8560, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(1, 0x10),
                Set32(Member(0, 0x1c), At(1)),
                Set32(Member(1, 0xc), Bits(1)),
                Set32(Global(0x011d_ea10), Sample(4)),
                Set32(Global(0x011c_3f2c), Sample(6)),
                Answer(0x0045_11e0, &[Bits(1)]),
                Answer(0x0046_2290, &[Sample(7)]),
                Answer(0x0052_8560, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_7eb0,
        operations::exteriorcellloader_initialize_globals()
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011c_9618), Zero),
                Answer(0x0040_1000, &[Zero]),
            ],
            &[Arguments(&[]), Set32(Global(0x011c_9618), Bits(1))],
            &[
                Arguments(&[]),
                Set32(Global(0x011c_9618), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0052_7e30, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_7f40,
        operations::exteriorcellloader_initialize_globals_2()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011c_9618), Bits(1)),
                Answer(0x0052_7f90, &[Sample(1)]),
            ],
            &[Arguments(&[]), Set32(Global(0x011c_9618), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0053_df00, operations::tesland_get_p_loaded_data(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Set32(Member(0, 0x28), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Region(1, 0xc),
                    Set32(Member(0, 0x28), At(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_1c80, operations::tesobjectcell_query(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(1)]), Answer(0x0054_1cb0, &[Sample(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_43e0, operations::tesobjectcell_test_cell_flag_20(Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0050_2180, &[Bits(1)])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0050_2180, &[Zero]),
                    Answer(0x0054_4420, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_3440,
        operations::tesobjectcell_invoke_holder_get_world(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0054_1c80, &[Bits(1)]),
                Answer(0x0055_33c0, &[Sample(3), Sample(5)]),
                Answer(0x00c9_3a20, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0054_1c80, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0055_3480,
        operations::tesobjectcell_update_holder_get_world(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x24),
                Answer(0x0055_33f0, &[Sample(2)]),
                Answer(0x0054_1c80, &[Bits(1)]),
                Answer(0x0055_33c0, &[Sample(4), Sample(6)]),
                Answer(0x00c9_3860, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x24),
                Answer(0x0055_33f0, &[Sample(2)]),
                Answer(0x0054_1c80, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x24),
                Answer(0x0055_33f0, &[Sample(2)]),
                Answer(0x0054_1c80, &[Bits(0x8000_0000)]),
                Answer(0x0055_33c0, &[Sample(4), Sample(6)]),
                Answer(0x00c9_3860, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_35c0, operations::hkp_world_cinfo_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0055_3540, &[Sample(2)]), Answer(0x0053_8eb0, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0055_3540, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0055_4810, operations::tes_object_cell_is_form_cell_child(Ptr) -> u8))
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Global(0x0118_7020), Zero),
                    Answer(0x0048_6890, &[Sample(4)]),
                    Answer(0x0055_48a0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Global(0x0118_7020), Bits(1)),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Global(0x0118_7020), Bits(1)),
                    Set32(Member(0, 0xc), Bits(6)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Global(0x0118_7020), Bits(1)),
                    Set32(Member(0, 0xc), Bits(8)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00554910() {
    Diff::new(entry!(0x0055_4910, operations::tesobjectcell_query_cell_havok_world(Ptr) -> u8))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0045_43c0, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0045_43c0, &[Bits(1)]),
                    Answer(0x004b_ae00, &[Sample(2)]),
                    Answer(0x0055_4960, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_96e0, operations::scrap_heap_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x11),
                    Set8(Member(0, 0x10), Bits(1)),
                    Answer(0x0055_9bc0, &[Sample(3)]),
                    Answer(0x00aa_5460, &[Sample(7)]),
                    Answer(0x0055_96a0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x11),
                    Set8(Member(0, 0x10), Zero),
                    Answer(0x00aa_5460, &[Sample(7)]),
                    Answer(0x0055_96a0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_a160, operations::tesobjectcell_query_allocate(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0055_a220, &[Sample(2)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x0040_1000, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_ac90,
        operations::tesobjectrefr_update_memset(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Region(4, 0xc),
                Set32(Member(0, 0x64), At(4)),
                Set32(Global(0x0101_5f5c), Sample(6)),
                Set32(Global(0x011d_df38), Zero),
                Answer(0x0040_3d30, &[Sample(2)]),
                Answer(0x0057_c300, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Set32(Member(0, 0x64), Zero),
                Set32(Global(0x011d_df38), Zero),
                Answer(0x0040_3d30, &[Sample(2)]),
                Answer(0x0057_c300, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Set32(Member(0, 0x64), Zero),
                Set32(Global(0x011d_df38), Bits(1)),
                Answer(0x0040_3d30, &[Sample(2)]),
                Answer(0x0041_21b0, &[Zero]),
                Answer(0x0057_c300, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Set32(Member(0, 0x64), Zero),
                Set32(Global(0x011d_df38), Bits(1)),
                Answer(0x0040_3d30, &[Sample(2)]),
                Answer(0x0041_21b0, &[Bits(1)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_8fa0, operations::tes_object_refr_get_linked_door_teleport_position(Ptr) -> u32)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0)]), Region(1,4), Set32(Member(1,0),Zero), Answer(0x0056_8e50, &[At(1)])], &[Arguments(&[Sample(0)]), Answer(0x0056_8e50, &[Zero])], &[Arguments(&[Sample(0)]), Region(1,4), Set32(Member(1,0),Bits(1)), Answer(0x0056_8e50, &[At(1), Zero])], &[Arguments(&[Sample(0)]), Region(1,4), Set32(Member(1,0),Bits(1)), Answer(0x0056_8e50, &[At(1), Bits(1)]), Answer(0x0071_7e50, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x0056_91b0, operations::tes_object_refr_get_lock_level(Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0056_9160, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0056_9160, &[Bits(1)]),
                    Answer(0x0043_0a10, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_9250, operations::tes_object_refr_lock(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0056_91f0, &[Bits(1)]),
                    Answer(0x0056_9280, &[Sample(2)]),
                    Answer(0x0057_89b0, &[Sample(3)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x0056_91f0, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0056_92a0,
        operations::tes_object_refr_un_lock(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0056_91f0, &[Bits(1)]),
                Answer(0x0051_7360, &[Sample(2)]),
                Answer(0x0057_89b0, &[Sample(3)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x0056_91f0, &[Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_d6e0, operations::tesobjectrefr_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0056_d710, &[Sample(2)]),
                    Answer(0x0053_8eb0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0056_d710, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_d750, operations::tesobjectrefr_destruct_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0056_d7c0, &[Sample(2)]),
                    Answer(0x0053_8eb0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0056_d7c0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_7190, operations::tesobjectrefr_query_in_order(Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0057_71f0, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0057_71f0, &[Bits(1)]),
                    Answer(0x0057_71d0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_7c40,
        operations::hk_u_float8_invoke_in_order(Ptr, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Bits(1)]),
                Answer(0x0057_7c70, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_9220,
        operations::tesobjectrefr_invoke_in_order_2(Ptr, f32, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Bits(1)]),
                Answer(0x0045_2370, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Sample(1), Zero]),
                Answer(0x0045_2370, &[Bits(0x80)]),
                Answer(0x0047_7ba0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x24),
                Answer(0x0045_2370, &[Bits(0x80)]),
                Answer(0x0047_7ba0, &[Zero]),
                Answer(0x0047_5400, &[Sample(6)]),
                Answer(0x0047_5b20, &[Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_a3c0,
        operations::tes_object_refr_update_addon_node_sounds(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x0045_23e0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0043_fcd0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x0045_23e0, &[Bits(1)]),
                Answer(0x0057_a410, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_b790, operations::tesobjectrefr_test_offset(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(1)),
                    Set32(Global(0x011d_ea10), Sample(2)),
                    Answer(0x0045_11e0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_7ff0,
        operations::tes_world_space_add_persistent_ref(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0058_8070, &[Sample(3)]),
                Answer(0x0054_8230, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_004391c0() {
    Diff::new(entry!(0x0043_91c0, operations::ni_alpha_property_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1a),
                Answer(0x0043_9260, &[Sample(1)]),
                Answer(0x0049_ed90, &[Sample(4)]),
                Answer(0x0043_9340, &[Sample(5)]),
                Answer(0x0043_9390, &[Sample(6)]),
                Answer(0x0043_93c0, &[Sample(7)]),
                Answer(0x0043_93e0, &[Sample(8)]),
                Answer(0x0094_db80, &[Sample(9)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_a810,
        operations::teleportdata_update_set_first_word(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 0x1d),
            Region(0, 0x1d),
            Answer(0x0053_7e90, &[Sample(3)]),
            Answer(0x0071_7e50, &[Sample(4)]),
            Answer(0x006f_4ed0, &[Sample(5)]),
            Answer(0x0046_0140, &[Sample(6)]),
            Answer(0x0043_a280, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_be60, operations::modelloader_construct(Ptr, Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x35),
                Answer(0x00c3_ce60, &[Sample(3)]),
                Answer(0x0063_3c90, &[Sample(5)]),
                Answer(0x00c3_cf40, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_bef0, operations::modelloader_construct_2(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x35),
                Answer(0x00c3_ce60, &[Sample(3)]),
                Answer(0x0063_3c90, &[Sample(5)]),
                Answer(0x0066_b0d0, &[Sample(7)]),
                Answer(0x0044_9150, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_bf80, operations::modelloader_destruct_2(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0045_cec0, &[Sample(2)]),
                Answer(0x00c3_cea0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0043_c6e0, operations::modelloader_construct_3(Ptr, u32, u32, u32, u8, u8) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]),
            Region(0, 0x44),
            Answer(0x00c3_ce60, &[Sample(6)]),
            Answer(0x0063_3c90, &[Sample(8)]),
            Answer(0x00c3_cee0, &[Sample(12)]),
            Answer(0x00c3_cf60, &[Sample(13)]),
            Answer(0x0043_c7a0, &[Sample(14)]),
            Answer(0x0043_c7d0, &[Sample(15)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_c960, operations::modelloader_construct_4(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x44),
                Answer(0x00c3_ce60, &[Sample(3)]),
                Answer(0x0063_3c90, &[Sample(5)]),
                Answer(0x0044_aed0, &[Sample(9)]),
                Answer(0x0044_9150, &[Sample(10)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_d090, operations::bs_stream_destructor(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_d100, &[Sample(2)]),
                Answer(0x0045_cec0, &[Sample(3)]),
                Answer(0x00a6_5300, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_d540, operations::modelloader_construct_5(Ptr, u32, u32, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x3c),
                Answer(0x0043_bd10, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_d8f0, operations::queued_model_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_c830, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_e0f0, operations::queued_kf_queued_kf(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x35),
                Answer(0x00c3_ce60, &[Sample(3)]),
                Answer(0x0044_afe0, &[Sample(5)]),
                Answer(0x00c3_cee0, &[Sample(7)]),
                Answer(0x00c3_cf60, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_e210, operations::queued_file_entry_construct(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x35),
                Answer(0x00c3_ce60, &[Sample(3)]),
                Answer(0x0044_afe0, &[Sample(5)]),
                Answer(0x0044_b070, &[Sample(7)]),
                Answer(0x0044_9150, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_e580, operations::queued_kf_construct(Ptr, u32, u32, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x3c),
                Answer(0x0043_e0f0, &[Sample(5)]),
                Answer(0x0063_3c90, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0043_e8b0, operations::modelloader_construct_6(Ptr, u32, u32, Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Region(0, 0x40),
            Answer(0x0043_e0f0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_04c0, operations::modelloader_construct_7(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x1c),
                Answer(0x0044_0540, &[Sample(3)]),
                Answer(0x0063_3c90, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_0540, operations::io_task_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0044_9090, &[Sample(2)]),
                Answer(0x0044_05b0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00440e50() {
    Diff::new(entry!(0x0044_0e50, operations::modelloader_construct_8(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0043_fd40, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_11d0, operations::modelloader_construct_9(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0043_fd40, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_1440, operations::modelloader_construct_10(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0044_11d0, &[Sample(3)]),
                Answer(0x0052_8cb0, &[Sample(5), Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_1920, operations::modelloader_construct_11(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0044_11d0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_1b20, operations::modelloader_construct_12(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Answer(0x0044_1440, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_1f80, operations::modelloader_construct_13(Ptr, u32, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 4),
                Answer(0x0044_1c50, &[Sample(4)]),
                Answer(0x0063_3c90, &[Sample(6)]),
                Answer(0x0044_b270, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_20b0, operations::queued_file_load_construct(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0044_1d80, &[Sample(3)]),
                Answer(0x0063_3c90, &[Sample(5)]),
                Answer(0x0044_b270, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_2130, operations::queued_file_load_construct_2(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0044_1d80, &[Sample(3)]),
                Answer(0x0063_3c90, &[Sample(5)]),
                Answer(0x0044_b270, &[Sample(6)]),
                Answer(0x0066_b0d0, &[Sample(7)]),
                Answer(0x0044_b300, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_f600, operations::modelloader_construct_17(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0044_f700, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_ec80, operations::bgsautowater_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Answer(0x0043_9260, &[Sample(1)]),
                Answer(0x0049_ed90, &[Sample(6)]),
                Answer(0x0049_edb0, &[Sample(7)]),
                Answer(0x0053_3fb0, &[Sample(8)]),
                Answer(0x0049_ee10, &[Sample(9)]),
                Answer(0x0049_ede0, &[Sample(10)]),
                Answer(0x0049_ee30, &[Sample(11)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_f640, operations::bgsautowater_construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0049_fbf0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_3a70, operations::bgsdecalmanager_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x004a_3b30, &[Sample(1)]),
                Answer(0x004a_4730, &[Sample(3)]),
                Answer(0x004a_3b70, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_3b30, operations::bgsdecalmanager_construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x004a_3b50, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_3bc0,
        operations::bgsdecalmanager_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x004a_4440, &[Sample(2)]),
            Answer(0x004a_3ae0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_3d00, operations::hkp_world_ray_cast_output_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Answer(0x004a_3d20, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_5280, operations::bgsprimitive_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x004a_4ac0, &[Sample(1)]),
                Answer(0x0066_b0d0, &[Sample(3), Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_004a61f0() {
    Diff::new(entry!(0x004a_61f0, operations::bgsprimitive_construct_2(Ptr, Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x104),
                Answer(0x004a_5ff0, &[Sample(4)]),
                Answer(0x0063_3c90, &[Sample(6)]),
                Answer(0x0066_b0d0, &[Sample(12)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_6370, operations::bgsprimitive_construct_3(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x004a_4ac0, &[Sample(1)]),
                Answer(0x0066_b0d0, &[Sample(3), Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_7150, operations::bgsprimitive_construct_4(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x004a_4ac0, &[Sample(1)]),
                Answer(0x0066_b0d0, &[Sample(3), Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_ba90, operations::teswater_destruct(u32)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x004e_bb50, &[Sample(2)]),
                Answer(0x004e_bb30, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_d7a0, operations::teswater_construct(u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x004e_d960, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_d7d0, operations::teswater_construct_2(u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x004e_da60, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0052_9690,
        operations::imagespacemodifierinstance_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0066_b0d0, &[Sample(2)]),
            Answer(0x0045_cec0, &[Sample(3)]),
            Answer(0x0052_95c0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0053_9f50, operations::tesland_destruct(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x00a7_b2e0, &[Sample(3)]),
                Answer(0x0053_a070, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_0780, operations::tesland_construct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0054_0940, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_0830, operations::tesland_construct_3(Ptr, u16, u16) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0054_0b00, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_09b0, operations::tesland_destruct_3(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x0054_0a10, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_34f0,
        operations::tesobjectcell_update_offset(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x2c),
            Answer(0x0055_33f0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_7da0, operations::render_test_cell_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Answer(0x0055_7d50, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_94b0, operations::ni_t_array_construct(Ptr, u16, u16) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0055_9ad0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_95e0, operations::bs_scrap_map_bs_scrap_map(Ptr, u32, u8) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x11),
                Set32(Global(0x010a_2720), Sample(8)),
                Answer(0x0055_9b40, &[Sample(3)]),
                Answer(0x00aa_53f0, &[Sample(5)]),
                Answer(0x00aa_54a0, &[Sample(9)]),
                Answer(0x0040_3d30, &[Sample(11)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_97d0,
        operations::add_tail_update_list_allocate_node(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 4),
            Region(2, 0xc),
            Answer(0x0047_05c0, &[At(2)]),
            Answer(0x0055_9a70, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00559cc0() {
    Diff::new(entry!(0x0055_9cc0, operations::ni_t_map_base_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0055_9d20, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_9e50, operations::tesobjectcell_construct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0055_9eb0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_9f90,
        operations::tesobjectcell_destruct_3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0055_9ff0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_a2f0, operations::tes_object_refr_tes_object_refr(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Answer(0x0048_3370, &[Sample(1)]),
                Answer(0x0053_3240, &[Sample(2)]),
                Answer(0x0055_a400, &[Sample(5)]),
                Answer(0x0041_0360, &[Sample(6)]),
                Answer(0x004f_15a0, &[Sample(7)]),
                Answer(0x0055_ac90, &[Sample(9)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_d5f0, operations::tesobjectrefr_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0056_d610, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_d610, operations::tesobjectrefr_construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0056_d640, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e8d0, operations::tesobjectrefr_initialize(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Global(0x010c_72bc), Sample(2)),
                Answer(0x0056_e900, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_c470, operations::tesobjectrefr_construct_4(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0057_c7e0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_c8d0,
        operations::tesobjectrefr_destruct_5(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0057_c930, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_c9d0,
        operations::tesobjectrefr_destruct_6(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0057_ca30, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_8fa0, operations::tesworldspace_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0058_90c0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_8fd0, operations::tesworldspace_construct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0058_91c0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_9000, operations::tesworldspace_construct_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0058_92c0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_9130, operations::tesworldspace_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x0058_9190, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_9230,
        operations::tesworldspace_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0058_9290, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_9330,
        operations::tesworldspace_destruct_3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0058_9390, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}
