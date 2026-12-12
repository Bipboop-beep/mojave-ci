use super::*;
use engine_typed::cell_refs::{methods, CELL_REFS};

#[test]
fn conditions_from_00408da0() {
    Diff::new(entry!(0x0040_8da0, methods::mapmarkerdata_get_offset(Ptr) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_5630, methods::extra_multi_bound_data_compare(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(2, 0x10),
                    Region(0, 0x10),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0043_9060, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_6d80, methods::extradataobjects_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x0047_0470, &[Sample(3)]),
                    Answer(0x0047_02f0, &[Sample(4)]),
                    Answer(0x0040_ecb0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x0047_0470, &[Sample(3)]),
                    Answer(0x0040_ecb0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_7240,
        methods::extradataobjects_initialize_offset(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[Arguments(&[At(0), At(1)]), Region(1, 0x10), Region(0, 0x10)],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_8170, methods::fixed_string_construct(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Global(0x0109_b220), Sample(2)),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x00a5_b690, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_9f90, methods::multi_bound_marker_data_is_marker_form(Ptr) -> bool))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                    Set32(Global(0x011c_a230), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(1)),
                    Set32(Global(0x011c_a230), Zero),
                    Set32(Global(0x011c_a238), Sample(3)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_a2b0, methods::door_teleport_data_get_teleport_cell(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x008d_6f30, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_a2e0,
        methods::door_teleport_data_get_teleport_cell_map_name(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
                Answer(0x0040_37f0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x0057_8870, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_a3f0, methods::teleportdata_get_space(Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0057_5ca0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_a860, methods::door_teleport_data_compare(Ptr, Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1d),
                    Region(1, 0x1d),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Zero),
                    Set8(Member(0, 0x1c), Zero),
                    Set8(Member(1, 0x1c), Zero),
                    Answer(0x0071_7e50, &[Sample(4), Sample(5)]),
                    Answer(0x0043_9090, &[Sample(6), Sample(9)]),
                    Answer(0x0046_0140, &[Sample(7), Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Zero),
                    Answer(0x0071_7e50, &[Sample(4), Sample(5)]),
                    Answer(0x0043_9090, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Zero),
                    Answer(0x0071_7e50, &[Sample(4), Sample(5)]),
                    Answer(0x0043_9090, &[Zero, Bits(1)]),
                    Answer(0x0046_0140, &[Sample(7), Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_a9f0,
        methods::teleportdata_update_lookup_form(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_acb0,
        methods::modelloader_call_member_interlocked_decrement(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0040_19a0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x8000_0001)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_b2b0,
        methods::message_handler_inc_disable_warning_count(u8)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1)]),
                Set32(Global(0x0120_2d6c), Sample(3)),
                Answer(0x0040_b460, &[Sample(1)]),
            ],
            &[
                Arguments(&[Zero]),
                Set32(Global(0x0120_2d6c), Sample(3)),
                Answer(0x0040_19a0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Zero]),
                Set32(Global(0x0120_2d6c), Bits(0x8000_0000)),
                Answer(0x0040_19a0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_ba60,
        methods::modelloader_invoke_fixed_string_refcount(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Set32(Global(0x0109_b220), Zero),
                Answer(0x0043_8210, &[Sample(3)]),
                Answer(0x0040_b460, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
                Set32(Global(0x0109_b220), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_bac0,
        methods::modelloader_call_member_interlocked_decrement_2(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x0040_19a0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(0x8000_0001)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_c430, methods::modelloader_query_texture_get_surface(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0059_bb30, &[Bits(1), Sample(2)]),
                    Answer(0x0043_c490, &[Sample(3)]),
                    Answer(0x0043_c470, &[Sample(4)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x0059_bb30, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_0043caa0() {
    Diff::new(entry!(0x0043_caa0, methods::modelloader_test_finished_count_getter(Ptr) -> bool))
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
                    Region(1, 0xc),
                    Set32(Member(0, 0x20), At(1)),
                    Answer(0x0044_edb0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_dac0,
        methods::queued_tree_model_cancel(Ptr, i32, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x4000_0000), Sample(2)]),
                Region(0, 0x4c),
                Set32(Global(0x011d_5c48), Sample(4)),
                Answer(0x00c3_cb70, &[Sample(3)]),
                Answer(0x0066_5be0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0xc000_0000), Sample(2)]),
                Answer(0x00c3_cb70, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_21d0, methods::background_clone_thread_background_clone_thread(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x3c), Set8(Member(0,0x30),Zero), Answer(0x00c4_2dd0, &[Sample(2)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x0044_b350, &[Sample(7)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x3c), Set8(Member(0,0x30),Zero), Answer(0x00c4_2dd0, &[Sample(2)]), Answer(0x0040_1000, &[Zero])]], false).run().assert_same();
    Diff::new(entry!(0x0044_6990, methods::modelloader_get_p_children(Ptr) -> u32))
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
                    Region(1, 0xc),
                    Set32(Member(0, 0x20), At(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_6e40, methods::modelloader_read_global() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_3b3c), Sample(0)),
                    Answer(0x0044_8c10, &[Bits(1)]),
                    Answer(0x0044_8cc0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_3b3c), Sample(0)),
                    Answer(0x0044_8c10, &[Zero]),
                    Answer(0x0044_8cc0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_6ea0, methods::modelloader_read_global_2()))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_e45c), Sample(3)),
                    Answer(0x0044_6ef0, &[Sample(0)]),
                    Answer(0x0087_8080, &[Sample(1)]),
                    Answer(0x0082_fb70, &[Sample(2)]),
                    Answer(0x0047_c850, &[Bits(1), Sample(5)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_e45c), Sample(3)),
                    Answer(0x0044_6ef0, &[Sample(0)]),
                    Answer(0x0087_8080, &[Sample(1)]),
                    Answer(0x0082_fb70, &[Sample(2)]),
                    Answer(0x0047_c850, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_e45c), Sample(3)),
                    Answer(0x0044_6ef0, &[Sample(0)]),
                    Answer(0x0087_8080, &[Sample(1)]),
                    Answer(0x0082_fb70, &[Sample(2)]),
                    Answer(0x0047_c850, &[Bits(1), Bits(1)]),
                    Answer(0x0086_1ea0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0044_7950, methods::modelloader_test_object_positive_count(Ptr, u32) -> bool),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x004f_d400, &[Sample(2)]),
            ],
            &[Arguments(&[Sample(0), Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_9c00, methods::lock_free_map_iterator_queued_helmet_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0044_9a00, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0044_9a00, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0044_aed0, methods::ni_pointer_model_assign(Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0040_c130, &[Sample(3)]),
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
                    Answer(0x0040_f6e0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0044_b4d0, methods::interfaced_class_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0044_b4b0, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0044_b4b0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_f620, methods::modelloader_destruct_3(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0087_7a10, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0087_7a10, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0570, methods::tes_query_offset(Ptr) -> Ptr))
        .family(&CELL_REFS)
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
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0043_b230, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_05a0, methods::tes_query_offset_2(Ptr) -> Ptr))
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
                    Set32(Member(0, 0x28), Bits(1)),
                    Answer(0x0068_38b0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_1250, methods::tes_clear_offset(Ptr, u8)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x25),
                    Set8(Member(0, 0x24), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x25),
                    Set8(Member(0, 0x24), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_1e40, methods::tes_test_form_get_type(Ptr, Ptr) -> bool))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x24),
                    Set32(Member(1, 8), Bits(0x20)),
                    Answer(0x0040_1170, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x24),
                    Set32(Member(1, 8), Zero),
                    Answer(0x0040_1170, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_db00, methods::bgsautowater_get_step(Ptr) -> f32))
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
                    Region(1, 0xa4),
                    Set32(Member(0, 0x28), At(1)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_0049db30() {
    Diff::new(entry!(0x0049_db30, methods::bgsautowater_get_step_2(Ptr) -> Ptr))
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
                    Region(1, 8),
                    Set32(Member(0, 0x28), At(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_f510, methods::bgsautowater_update_step(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x0072_ba80, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_f590, methods::bgsautowater_update_step_2(Ptr, Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 4),
                    Region(2, 4),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 0), Bits(0x3432_0000)),
                    Set32(Member(2, 0), Bits(1)),
                    Answer(0x007b_5390, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 8),
                    Set32(Member(1, 0), Bits(0x3432_0000)),
                    Set32(Member(0, 0), Bits(0xb432_0000)),
                    Set32(Member(0, 4), Bits(0x3432_0000)),
                    Answer(0x004e_df00, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Region(8, 4),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 0), Bits(0xb432_0000)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(0, 4), Bits(0x3433_0000)),
                    Set32(Member(2, 4), At(8)),
                    Answer(0x004a_49e0, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 0), Bits(0xb432_0000)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(0, 4), Bits(0x3433_0000)),
                    Set32(Member(2, 4), Zero),
                    Answer(0x004a_49e0, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Region(4, 8),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 0), Bits(0xb432_0000)),
                    Set32(Member(2, 0), At(4)),
                    Set32(Member(0, 4), Bits(0x3433_0000)),
                    Set32(Member(2, 4), Zero),
                    Answer(0x004a_49e0, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0049_f850, methods::ni_point3_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0049_f1f0, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0049_f1f0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0049_fcd0, methods::bgs_decal_manager_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0063_3c90, &[Sample(1), Sample(4), Sample(5)]),
                    Answer(0x0048_f200, &[Sample(2), Sample(3)]),
                    Answer(0x00aa_13e0, &[Zero, Sample(9)]),
                    Answer(0x0066_b0d0, &[Sample(8), Sample(11)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0063_3c90, &[Sample(1), Sample(4), Sample(5)]),
                    Answer(0x0048_f200, &[Sample(2), Sample(3)]),
                    Answer(0x00aa_13e0, &[Bits(1), Sample(9)]),
                    Answer(0x00b6_60d0, &[Sample(7)]),
                    Answer(0x0066_b0d0, &[Sample(8), Sample(11)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0063_3c90, &[Sample(1), Sample(4), Sample(5)]),
                    Answer(0x0048_f200, &[Sample(2), Sample(3)]),
                    Answer(0x00aa_13e0, &[Sample(6), Bits(1)]),
                    Answer(0x0066_b0d0, &[Sample(8), Sample(11)]),
                    Answer(0x00a7_12f0, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_0e50, methods::bgsdecalmanager_get_offset(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x204),
                    Set32(Member(0, 0x200), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x204),
                    Set32(Member(0, 0x200), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_0ff0, methods::bs_culling_process_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_0f60, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_0f60, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x004a_3a40, methods::bgsdecalmanager_get(u32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[At(0)]), Region(0, 0xc)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_3b00, methods::bgsdecalmanager_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x004a_3ae0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x004a_3ae0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_3fe0,
        methods::bgs_decal_emitter_update_decal_manager_instance(Ptr, Ptr, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Zero]),
                Region(1, 0x4c),
                Set32(Member(1, 0x48), Zero),
                Answer(0x0049_fef0, &[Sample(5)]),
                Answer(0x004a_10d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Zero]),
                Region(1, 0x4c),
                Set32(Member(1, 0x48), Bits(1)),
                Answer(0x0049_fef0, &[Sample(5)]),
                Answer(0x004a_10d0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_d0c0, methods::bipedanim_initialize(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xd),
                    Set8(Member(0, 0xc), Zero),
                    Answer(0x0040_1000, &[Bits(1), Sample(5)]),
                    Answer(0x004a_fb20, &[Sample(3)]),
                    Answer(0x004a_d1b0, &[Sample(8)]),
                    Answer(0x004a_d1c0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xd),
                    Set8(Member(0, 0xc), Zero),
                    Answer(0x0040_1000, &[Zero, Sample(5)]),
                    Answer(0x004a_d1b0, &[Sample(8)]),
                    Answer(0x004a_d1c0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xd),
                    Set8(Member(0, 0xc), Zero),
                    Answer(0x0040_1000, &[Sample(2), Bits(1)]),
                    Answer(0x004a_fb50, &[Sample(6)]),
                    Answer(0x004a_d1b0, &[Sample(8)]),
                    Answer(0x004a_d1c0, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_f240,
        methods::bipedanim_add_addon_nodes(Ptr, Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0044_8a80, &[Sample(4)]),
                Answer(0x00a5_bdd0, &[Bits(1)]),
                Answer(0x0044_8a40, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0044_8a80, &[Sample(4)]),
                Answer(0x00a5_bdd0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x0044_8a80, &[Sample(4)]),
                Answer(0x00a5_bdd0, &[Bits(1)]),
                Answer(0x0044_8a40, &[Bits(1)]),
                Answer(0x0057_7e20, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004d_9fc0,
        methods::ragdolldata_clear_offset(Ptr, u8, u16)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 0xe),
                Set16(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0xe),
                Set16(Member(0, 0xc), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_a4d0, methods::renderer_kill(u8)))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1)]),
                    Set32(Global(0x011c_73b4), Zero),
                    Answer(0x00b5_4630, &[Sample(1)]),
                    Answer(0x0066_b0d0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Zero]),
                    Answer(0x00b5_4630, &[Sample(1)]),
                    Answer(0x0066_b0d0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Bits(0x80)]),
                    Region(2, 8),
                    Set32(Global(0x011c_73b4), At(2)),
                    Set32(Member(2, 4), Zero),
                    Answer(0x00b5_4630, &[Sample(1)]),
                    Answer(0x0046_1300, &[Sample(4)]),
                    Answer(0x005b_5e40, &[Sample(6)]),
                    Answer(0x0066_b0d0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Bits(0x80)]),
                    Region(2, 8),
                    Set32(Global(0x011c_73b4), At(2)),
                    Set32(Member(2, 4), Bits(1)),
                    Answer(0x00b5_4630, &[Sample(1)]),
                    Answer(0x0066_b0d0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Bits(0x80)]),
                    Region(2, 8),
                    Set32(Global(0x011c_73b4), At(2)),
                    Set32(Member(2, 4), Bits(2)),
                    Answer(0x00b5_4630, &[Sample(1)]),
                    Answer(0x0046_1300, &[Sample(4)]),
                    Answer(0x005b_5e40, &[Sample(5)]),
                    Answer(0x0066_b0d0, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c060, methods::renderer_get_value_when_set(u8) -> i32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Bits(1)]), Set32(Global(0x011f_91bc), Sample(1))],
                &[Arguments(&[Zero]), Set32(Global(0x011f_91c0), Sample(2))],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004d_c0c0,
        methods::renderer_update_shadow_filter_map(i32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011f_91c0), Zero),
                Set32(Global(0x011f_948c), Sample(4)),
                Answer(0x0042_f5a0, &[Sample(2)]),
                Answer(0x0040_3940, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011f_91c0), Bits(0x4000_0000)),
                Set32(Global(0x011f_948c), Sample(4)),
                Answer(0x0042_f5a0, &[Sample(2)]),
                Answer(0x0040_3940, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_004dc330() {
    Diff::new(entry!(0x004d_c330, methods::renderer_clear(u32)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1)]),
                    Set8(Global(0x011c_6fc8), Zero),
                    Answer(0x0040_46f0, &[Sample(2)]),
                ],
                &[Arguments(&[Zero]), Set8(Global(0x011c_6fc8), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004d_c6e0,
        methods::renderer_invoke_full_screen_mode(u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0044_6e10, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0044_6e10, &[Zero]),
                Answer(0x0045_ce80, &[Sample(3), Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_ce30, methods::renderer_initialize_globals() -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_70dc), Zero),
                    Answer(0x00e6_9a60, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011c_70dc), Bits(1))],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_d270, methods::renderer_update_free(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0040_1030, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e080, methods::renderer_read_global_eyefinity_flag() -> u8))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set8(Global(0x011c_70ed), Bits(1)),
                    Set8(Global(0x011c_70ee), Zero),
                ],
                &[Arguments(&[]), Set8(Global(0x011c_70ed), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e290, methods::renderer_initialize_step(Ptr, f32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[At(0), Sample(1)]), Region(0, 8)],
                &[Arguments(&[Zero, Sample(1)])],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e2b0, methods::renderer_initialize_offset(Ptr, u8) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 5),
                    Set8(Member(0, 4), Zero),
                ],
                &[Arguments(&[Zero, Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004e_3c00,
        methods::teswater_invoke_p_render_pass_list(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Bits(1)),
                Answer(0x004e_3c20, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0052_85c0, methods::exteriorcellloader_initialize(Ptr, u32, u32, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Sample(2), Sample(3)])],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000), Sample(2), Sample(3)]),
                Region(4, 0x11),
                Set8(Member(4, 0x10), Zero),
                Answer(0x0040_1000, &[At(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_87b0,
        methods::exterior_cell_loader_attach_loaded_cell(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0054_5cb0, &[Sample(2)]),
            ],
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(Global(0x011d_ea10), Sample(3)),
                Answer(0x0054_5cb0, &[Bits(1)]),
                Answer(0x0045_4b90, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_8840, methods::exteriorcellloader_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0052_8800, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0052_8800, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_0a70, methods::tesland_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0053_7ce0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0053_7ce0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0054_4300,
        methods::tes_object_cell_set_interior(Ptr, bool)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_6ac0, methods::tes_object_cell_get_ownership_rank(Ptr) -> i32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0046_10d0, &[Sample(1)]),
                    Answer(0x0041_86c0, &[Bits(u32::MAX)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0046_10d0, &[Sample(1)]),
                    Answer(0x0041_86c0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_33c0,
        methods::tesobjectcell_invoke_holder_get_world(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0054_1c80, &[Bits(1)]),
                Answer(0x0048_3710, &[Sample(2)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x0054_1c80, &[Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_4670, methods::tesobjectcell_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_4650, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_4650, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_005547c0() {
    Diff::new(entry!(0x0055_47c0, methods::tes_object_cell_get_land_height(Ptr, Ptr, Ptr) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1), At(2)]),
                    Region(2, 4),
                    Answer(0x0054_6fb0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Bits(0x3432_0000)]),
                    Answer(0x0054_6fb0, &[Bits(0x8000_0000)]),
                    Answer(0x0053_f180, &[Sample(5)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_7760,
        methods::tesobjectcell_update_release_held(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x68),
                Set32(Member(0, 0x64), Bits(1)),
                Answer(0x0054_1a30, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x68),
                Set32(Member(0, 0x64), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_8c30, methods::tesobjectcell_get_held_pointer_offset(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Set32(Member(0, 0x64), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(1, 4),
                    Set32(Member(0, 0x64), At(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_8c60,
        methods::tesobjectcell_set_held_pointer_offset(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x68),
                Region(2, 4),
                Set32(Member(0, 0x64), At(2)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x68),
                Set32(Member(0, 0x64), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_8e80, methods::tesobjectcell_release(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x00c9_05b0, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_96a0, methods::tesobjectcell_destruct_2(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_9ad0, methods::tesobjectcell_construct(Ptr, u16, u16) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Zero]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(0, 0xa), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Answer(0x0096_afc0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Zero, Zero]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(0, 0xa), Zero),
                    Set16(Member(0, 0xc), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_9b40, methods::tesobjectcell_construct_2(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x10),
                    Answer(0x0040_1000, &[Sample(5)]),
                    Answer(0x00ec_61c0, &[Sample(7)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_a1e0, methods::deallocate_destruct(Ptr, Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_a240, &[Sample(2)]),
                ],
                &[Arguments(&[Sample(0), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0056_1580,
        methods::tesobjectrefr_invoke_body_entity(Ptr, u8)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x004a_e750, &[Bits(1)]),
                Answer(0x00a2_9680, &[Sample(3), Sample(6)]),
                Answer(0x00c9_c240, &[Sample(5)]),
            ],
            &[Arguments(&[Sample(0), Zero]), Answer(0x004a_e750, &[Zero])],
            &[
                Arguments(&[Sample(0), Bits(4)]),
                Answer(0x004a_e750, &[Bits(1)]),
                Answer(0x00a2_9680, &[Sample(3), Sample(6)]),
                Answer(0x00c9_c1d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_8680, methods::tes_object_refr_is_furniture(Ptr) -> bool))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0040_1170, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0056_e050,
        methods::tesobjectrefr_invoke_in_order(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Bits(1)]),
                Answer(0x00a2_9680, &[Sample(3), Sample(5)]),
                Answer(0x00c9_e910, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_3ed0,
        methods::tesobjectrefr_invoke_argument(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x004d_9fc0, &[Sample(2)]),
                Answer(0x0057_3f00, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x004d_9fc0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_6100, methods::tesobjectrefr_get_offset_2(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 6),
                    Set32(Member(0, 4), At(1)),
                    Set8(Member(1, 5), Zero),
                ],
                &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_6830, methods::tesobjectrefr_query_offset(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x0057_6870, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_7ca0,
        methods::tes_object_refr_debug_display_callback(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero])],
            &[
                Arguments(&[Bits(1)]),
                Answer(0x00aa_13e0, &[Sample(1)]),
                Answer(0x0044_1130, &[Sample(3)]),
                Answer(0x0043_9410, &[Sample(4)]),
                Answer(0x00b5_7e30, &[Sample(5)]),
            ],
            &[
                Arguments(&[Bits(1)]),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x00b6_fc90, &[Sample(2)]),
                Answer(0x0044_1130, &[Sample(3)]),
                Answer(0x0043_9410, &[Sample(4)]),
                Answer(0x00b5_7e30, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00577de0() {
    Diff::new(entry!(0x0057_7de0, methods::tesobjectrefr_test_in_order(Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0055_d310, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0055_d310, &[Bits(1)]),
                    Answer(0x004b_f220, &[Sample(2)]),
                    Answer(0x004d_0360, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_84b0, methods::tes_object_refr_has_addon_flags(u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0044_8a80, &[Sample(1)]),
                    Answer(0x00a5_bdd0, &[Bits(1)]),
                    Answer(0x0044_8a40, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0044_8a80, &[Sample(1)]),
                    Answer(0x00a5_bdd0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_9620, methods::tesobjectrefr_query_dynamic_cast(u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_a740, methods::tesobjectrefr_query_find_record_by_type(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0052_7080, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x10),
                    Answer(0x0052_7080, &[At(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_cb70, methods::ni_t_array_construct(Ptr, u16, u16) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Zero]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(0, 0xa), Zero),
                    Set16(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000), Zero]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(0, 0xa), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Answer(0x0096_afc0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_61d0,
        methods::tesworldspace_clear_c_flags(Ptr, bool)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x4d),
                Set8(Member(0, 0x4c), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x4d),
                Set8(Member(0, 0x4c), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_6280,
        methods::tesworldspace_clear_c_flags_2(Ptr, bool)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x4d),
                Set8(Member(0, 0x4c), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x4d),
                Set8(Member(0, 0x4c), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_63d0,
        methods::tesworldspace_initialize_p_parent_world(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x74),
                Set16(Member(0, 0x4e), Zero),
            ],
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x74)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_6440, methods::tes_texture_query_parent_for(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0058_6390, &[Bits(1), Sample(2)]),
                    Answer(0x0040_8da0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0058_6390, &[Zero]),
                    Answer(0x0040_8da0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_8030,
        methods::tes_world_space_remove_persistent_ref(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x005f_36f0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x0054_ca90, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_8070, methods::tes_world_space_create_persistent_cell(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Set32(Member(0, 0x34), Zero),
                    Answer(0x0040_1000, &[Sample(2)]),
                    Answer(0x0055_16f0, &[Sample(4)]),
                    Answer(0x0054_4630, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Set32(Member(0, 0x34), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Set32(Member(0, 0x34), Zero),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0054_15b0, &[Sample(3)]),
                    Answer(0x0055_16f0, &[Sample(4)]),
                    Answer(0x0054_4630, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_8120,
        methods::tesworldspace_invoke_get_persistent_cell(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x0054_c8c0, &[Sample(2)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x005f_36f0, &[Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_8270,
        methods::tesworldspace_invoke_get_persistent_cell_2(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x0054_db50, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x005f_36f0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_84e0,
        methods::tesworldspace_invoke_get_persistent_cell_3(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x005f_36f0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x0054_b830, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_8520,
        methods::tesworldspace_invoke_get_persistent_cell_4(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x005f_36f0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x005f_36f0, &[Bits(1)]),
                Answer(0x0054_b8c0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00ae_78e0, methods::bs_semaphore_signal(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x49),
                    Set8(Member(0, 0x48), Bits(1)),
                    Answer(0x00fd_f1b4, &[Sample(3)]),
                    Answer(0x00fd_f1c0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x49),
                    Set8(Member(0, 0x48), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00435de0() {
    Diff::new(entry!(0x0043_5de0, methods::extradataobjects_construct(Ptr, f32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_cfd0, methods::ni_stream_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x5c8),
                Answer(0x00a6_6150, &[Sample(1)]),
                Answer(0x0063_3c90, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_eaf0, methods::queued_file_construct(Ptr, Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x2c),
                Answer(0x00c3_c590, &[Sample(3)]),
                Answer(0x0063_3c90, &[Sample(6), Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_fd40, methods::modelloader_construct(Ptr, Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x2c),
                Answer(0x00c3_c590, &[Sample(3)]),
                Answer(0x0052_8cb0, &[Sample(6), Sample(9)]),
                Answer(0x0063_3c90, &[Sample(7), Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_1c50, methods::modelloader_construct_2(Ptr, u32, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x38),
                Answer(0x00c3_ce60, &[Sample(4)]),
                Answer(0x0044_b0c0, &[Sample(6)]),
                Answer(0x00c3_cee0, &[Sample(8)]),
                Answer(0x0044_9050, &[Sample(9)]),
                Answer(0x00c3_cf60, &[Sample(10)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_1d80, methods::queued_file_entry_construct(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x38),
                Answer(0x00c3_ce60, &[Sample(3)]),
                Answer(0x0044_b0c0, &[Sample(5)]),
                Answer(0x0044_b220, &[Sample(7)]),
                Answer(0x0044_9150, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_4020,
        methods::modelloader_set_mf_overridden_visual_distance(Ptr, f32)
    ))
    .family(&CELL_REFS)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x44)]], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0045_0d80,
        methods::tes_initialize_i_current_grid_x(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x50)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0045_2390, methods::tes_set_offset(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xac),
                Set16(Member(0, 0xaa), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_0010, methods::initialize_globals_counter()))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011c_57e4), Sample(0)),
                Set32(Global(0x011c_57e8), Sample(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_39f0,
        methods::bgsdecalmanager_set_mask(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_3cc0, methods::hk_bool_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Answer(0x0062_2570, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_3d60, methods::initialize_m_hit_fraction(Ptr)))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x18)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_3d80,
        methods::initialize_m_shape_key_index(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x44)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_d240,
        methods::bipedanim_initialize_m_f_scale_z(Ptr, f32)
    ))
    .family(&CELL_REFS)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x1c)]], true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_0940, methods::tesland_construct(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x0040_3d30, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00541cd0() {
    Diff::new(entry!(
        0x0054_1cd0,
        methods::tesobjectcell_initialize_globals_static_reset_word()
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[]), Set32(Global(0x011c_c54c), Sample(0))]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0055_ac80,
        methods::tesobjectrefr_initialize_globals_global_last_refr()
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[]), Set32(Global(0x011d_ea24), Sample(0))]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0056_2210,
        methods::bgs_change_flags_clear(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_e1e0, methods::tesobjectrefr_initialize(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x0062_99a0, &[Sample(1)]),
                Answer(0x0054_07b0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0056_e8a0,
        methods::tesobjectrefr_initialize_offset(Ptr, f32)
    ))
    .family(&CELL_REFS)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0xc)]], true)
    .run()
    .assert_same();
}

#[test]
fn queries_from_00437a30() {
    Diff::new(entry!(0x0043_7a30, methods::extra_patrol_ref_in_use_data_compare(Ptr, Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x10), Region(1, 0x10)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_7bd0, methods::extradataobjects_test_reference_kind(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004f_8960, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_7bf0, methods::extradataobjects_test_reference_kind_2(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004f_8960, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_7c10, methods::extradataobjects_construct_2(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_8210, methods::extradataobjects_get_step(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_b1e0, methods::modelloader_address_of_offset(Ptr) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x22c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_b260, methods::modelloader_get_offset(Ptr, Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x1a),
                Region(1, 0x1a),
                Set16(Member(0, 0x18), Zero),
                Set16(Member(1, 0x18), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_be10,
        methods::modelloader_call_member_interlocked_increment(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0040_b460, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_c7a0,
        methods::modelloader_call_member_set_flag_bit_1(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Zero]),
            Answer(0x0044_ae20, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_c7d0,
        methods::modelloader_call_member_set_flag_bit_2(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Zero]),
            Answer(0x0044_ae60, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_e480,
        methods::modelloader_call_member_set_flag_bit_1_2(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Zero]),
            Answer(0x0044_ae20, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_ebb0, methods::queued_file_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0045_cec0, &[Sample(1), Sample(2)]),
                Answer(0x00c3_c620, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_faf0, methods::modelloader_query_setting_byte_pointer() -> u8))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
                Answer(0x0040_8d60, &[At(0)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_fe40, methods::queued_file_destruct_2(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0044_cbf0, &[Sample(1), Sample(4)]),
                Answer(0x0045_cec0, &[Sample(2)]),
                Answer(0x0040_c110, &[Sample(3)]),
                Answer(0x00c3_c620, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0044_1420, methods::modelloader_query_array_element_address(Ptr, u32) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Region(2, 4),
            Answer(0x006a_7ad0, &[At(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_1d20, methods::modelloader_destruct_2(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0044_b160, &[Sample(1)]),
                Answer(0x00c3_cea0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00443190() {
    Diff::new(entry!(0x0044_3190, methods::modelloader_address_of_i_ref_count(Ptr) -> i32))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_31b0, methods::modelloader_address_of_i_ref_count_2(Ptr) -> i32))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_3ff0,
        methods::modelloader_call_member_queued_model_set_flag_bit_20(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Zero]),
            Answer(0x0044_afb0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_4d00, methods::modelloader_get_offset_2(Ptr, u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0xcc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_6390, methods::modelloader_get_current_weapon(Ptr) -> i32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xf5),
                Set8(Member(0, 0xf4), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_6e10, methods::modelloader_query_setting_value_pointer() -> u8))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
                Answer(0x0040_8d60, &[At(0)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_7190,
        methods::modelloader_call_member_set_flag_bit_10(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Zero]),
            Answer(0x0044_af70, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_8a60, methods::modelloader_get_offset_6(Ptr, u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x10)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_ae10, methods::modelloader_get(u8) -> bool))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[Zero])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_ae50, methods::modelloader_get_mask(u8) -> bool))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[Zero])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_ae90, methods::modelloader_get_mask_2(u8) -> bool))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[Zero])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_af20, methods::modelloader_get_mask_3(u8) -> bool))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[Zero])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_af60, methods::modelloader_get_mask_4(u8) -> bool))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[Zero])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_afa0, methods::modelloader_get_mask_5(u8) -> bool))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[Zero])]], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0044_b130, methods::modelloader_test_try_enter_critical_section(Ptr) -> bool),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x00fd_f1b0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0045_03f0, methods::tes_query_setting_value_address_int(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Answer(0x0043_d4d0, &[At(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00450410() {
    Diff::new(entry!(0x0045_0410, methods::tes_query_setting_value_address_float(Ptr) -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Answer(0x0040_3e20, &[At(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_0fb0, methods::tes_test_limit(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_0fd0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_1010, methods::tes_read_global_exterior_world() -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[Arguments(&[]), Set32(Global(0x011c_a0d8), Sample(0))]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_23c0, methods::tes_test_limit_2(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_0fd0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_ec60, methods::bgsautowater_get_step_3(Ptr) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xbc),
                Region(1, 0x24),
                Set32(Member(0, 0xb8), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_faa0, methods::bgsautowater_query_array_set_size(Ptr, u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Answer(0x006f_31f0, &[Sample(2)]),
                Answer(0x0049_fb50, &[Sample(4)]),
                Answer(0x0049_f8b0, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_0330, methods::ni_pointer_address_of_decal_target_node(Ptr) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x110)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_03a0, methods::bgsdecalmanager_address_of_offset(Ptr) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004a_0e90, methods::bgsdecalmanager_read_global_query_texture_format() -> u32),
    )
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[&[Arguments(&[]), Set32(Global(0x011f_9508), Sample(0))]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_3a20, methods::bgsdecalmanager_get_shift(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4020, methods::get_offset(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x39),
                Set8(Member(0, 0x38), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4080, methods::get_offset_2(Ptr, u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x1ac)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_4200, methods::get_offset_3(Ptr) -> u16))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1d),
                Set8(Member(0, 0x1c), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_51b0, methods::bgsprimitive_get_stride(Ptr, u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_bf80, methods::bipedanim_get_offset(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x15),
                Set8(Member(0, 0x14), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_c110, methods::tes_race_address_of_offset(Ptr) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x114)]], false)
        .run()
        .assert_same();
}

#[test]
fn queries_from_004afa20() {
    Diff::new(entry!(0x004a_fa20, methods::bipedanim_query_set_path_entry(Ptr, u32, Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0048_9100, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_fc50,
        methods::bipedanim_invoke_step(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xc),
            Set16(Member(0, 0xa), Zero),
            Answer(0x004b_02d0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_5080, methods::lipsynchanim_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(Member(0, 8), At(1)),
                Answer(0x0040_1030, &[Sample(3), Sample(4), Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_52d0, methods::lip_synch_anim_load_from_file(Ptr) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x004d_52f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_9da0, methods::ragdolldata_get_shift(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c310, methods::renderer_read_global_multisample_type() -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[]), Set32(Global(0x011c_70cc), Sample(0))]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c560, methods::renderer_read_global()))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011d_ee84), Sample(0)),
                Answer(0x0048_3710, &[Sample(1)]),
                Answer(0x0066_b0d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c590, methods::renderer_read_global_2()))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011d_eca4), Sample(0)),
                Answer(0x0048_3710, &[Sample(1)]),
                Answer(0x0066_b0d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e0c0, methods::renderer_read_global_eyefinity_total_width() -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[]), Set32(Global(0x0118_948c), Sample(0))]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e0d0, methods::renderer_read_global_eyefinity_total_height() -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[]), Set32(Global(0x0118_9490), Sample(0))]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e0f0, methods::renderer_read_global_eyefinity_view_height() -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[]), Set32(Global(0x0118_9498), Sample(0))]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_6540, methods::teswater_get_offset(u32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xfc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_7ff0, methods::teswater_read_global_water_root_slot() -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[Arguments(&[]), Set32(Global(0x011c_7c28), Sample(0))]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_89e0, methods::teswater_query_setting_value() -> u8))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
                Answer(0x0040_8d60, &[At(0)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_9510, methods::teswater_test_render_global_object() -> bool))
        .with_paths(
            &[&[
                Arguments(&[]),
                Answer(0x0043_c4b0, &[Sample(0)]),
                Answer(0x004e_9530, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_7df0, methods::exterior_cell_loader_task_get_description(Ptr, Ptr, u32) -> bool)).family(&CELL_REFS).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x20), Region(3,8), Set32(Member(0,0x1c),At(3)), Answer(0x0040_6d00, &[Sample(6)])]], false).run().assert_same();
}

#[test]
fn queries_from_005287e0() {
    Diff::new(entry!(0x0052_87e0, methods::exteriorcellloader_get_offset(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x10)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0053_9ef0,
        methods::tesland_call_member_geometry_data_set_shared(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xbc),
            Answer(0x00a6_7260, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0053_ca40, methods::tesland_query_setting_get_float_address() -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[]), Region(0, 4), Answer(0x0040_3e20, &[At(0)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0053_fa10, methods::tesland_test_quadrant(Ptr, Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 0x40),
                Answer(0x0053_45c0, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_4490, methods::tesobjectcell_get_mask(Ptr) -> bool))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_6aa0, methods::tes_object_cell_get_ownership_global(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0046_10d0, &[Sample(1)]),
                Answer(0x0041_8690, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_6af0, methods::tes_object_cell_get_detach_time(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0046_10d0, &[Sample(1)]),
                Answer(0x0042_1820, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_7590, methods::tes_object_cell_get_acoustic_space(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0046_10d0, &[Sample(1)]),
                Answer(0x0041_c160, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_8720, methods::tesobjectcell_test_cell_state(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_0fd0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_95d0, methods::tesobjectcell_address_of_offset(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xb8)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_95f0, methods::tesobjectcell_address_of_offset_2(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xbc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_9690, methods::tesobjectcell_test_mask_test(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0044_8a60, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_24d0, methods::tesobjectcell_query_byte_holder_get() -> u8))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
                Answer(0x0040_8d60, &[At(0)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_a400, methods::obj_refr_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_e200, methods::tesobjectrefr_test_argument(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0046_1580, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_3200, methods::tesobjectrefr_get_offset(Ptr, u32) -> u32))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
}

#[test]
fn queries_from_00578950() {
    Diff::new(entry!(0x0057_8950, methods::tes_object_refr_add_talking_activator_mobile_object_refr(Ptr) -> u32)).family(&CELL_REFS).family(&LEAVES).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x24), Answer(0x004f_f070, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0057_90b0, methods::tesobjectrefr_query_object_sound_range_min() -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[]), Region(0, 4), Answer(0x0040_3e20, &[At(0)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_90d0, methods::tesobjectrefr_query_object_sound_range_max() -> f32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[]), Region(0, 4), Answer(0x0040_3e20, &[At(0)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_9670, methods::tesobjectrefr_get_offset_3(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x1b0)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_6230, methods::tesworldspace_get_mask(Ptr) -> bool))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_7410, methods::tesworldspace_get_shift(i16, i16) -> u32))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[Zero, Zero])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_8c50, methods::tesworldspace_construct(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0088_b0c0, methods::tes_test_offset(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0062_1270, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_00438df0() {
    Diff::new(entry!(
        0x0043_8df0,
        methods::mapmarkerdata_initialize_slot(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x14),
            Region(1, 0x14),
            Set8(Member(1, 0xc), Zero),
            Set8(Member(0, 0xc), Zero),
            Set16(Member(1, 0xe), Zero),
            Set16(Member(0, 0xe), Zero),
            Slot(0, 8, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_8e40, methods::map_marker_data_compare(Ptr, Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Slot(0, 0xc, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xd),
                    Region(1, 0xd),
                    Set8(Member(0, 0xc), Bits(1)),
                    Set8(Member(1, 0xc), Zero),
                    Slot(0, 0xc, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 0x10),
                    Set8(Member(0, 0xc), Zero),
                    Set8(Member(1, 0xc), Zero),
                    Set16(Member(0, 0xe), Bits(1)),
                    Set16(Member(1, 0xe), Zero),
                    Slot(0, 0xc, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x14),
                    Region(1, 0x14),
                    Set8(Member(0, 0xc), Zero),
                    Set8(Member(1, 0xc), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(1, 0xe), Zero),
                    Slot(0, 0xc, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_d100, methods::modelloader_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c8),
                    Region(1, 4),
                    Set32(Member(0, 0x5c4), At(1)),
                    Slot(1, 0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c8),
                    Set32(Member(0, 0x5c4), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_e810,
        methods::modelloader_set_offset(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x14),
            Region(2, 4),
            Set32(Member(0, 0x10), At(2)),
            Slot(2, 0x14, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_ea90,
        methods::modelloader_set_offset_2(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x18),
            Region(2, 4),
            Set32(Member(0, 0x14), At(2)),
            Slot(2, 0x14, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0043_fb50,
        methods::modelloader_set_offset_3(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x1c),
            Region(2, 4),
            Set32(Member(0, 0x18), At(2)),
            Slot(2, 0x14, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_1e10, methods::queued_kf_queue_me(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Set32(Global(0x0120_2d98), At(1)),
                Slot(1, 0x48, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_22c0, methods::bs_task_thread_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Region(2, 4),
                    Set32(Member(0, 0x38), At(2)),
                    Slot(2, 0, &[Sample(3)]),
                    Answer(0x00c4_2f00, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Set32(Member(0, 0x38), Zero),
                    Answer(0x00c4_2f00, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_4ed0, methods::modelloader_query_reference_process_slot(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 4),
                    Set32(Member(1, 0), Zero),
                    Answer(0x0089_1170, &[At(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 4),
                    Region(2, 4),
                    Set32(Member(1, 0), At(2)),
                    Answer(0x0089_1170, &[At(1)]),
                    Slot(2, 0x154, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_6c90, methods::modelloader_get_offset_3(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), At(1)),
                Slot(1, 0x44, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_6da0, methods::modelloader_get_offset_4(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Region(1, 4),
                Set32(Member(0, 0x64), At(1)),
                Slot(1, 0xc, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_6de0, methods::modelloader_get_offset_5(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Region(1, 4),
                Set32(Member(0, 0x38), At(1)),
                Slot(1, 0x10, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_8370,
        methods::modelloader_set_offset_4(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x28),
            Region(2, 4),
            Set32(Member(0, 0x24), At(2)),
            Slot(2, 0x14, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0045_1da0, methods::tes_invoke_slot(Ptr, Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero]), Answer(0x0056_4e60, &[Zero])],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0056_4e60, &[Bits(1)]),
                    Slot(1, 0x1d0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0056_4e60, &[Bits(1)]),
                    Slot(1, 0x1d0, &[Bits(0x8000_0000)]),
                    Answer(0x0056_51e0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0056_4e60, &[Bits(1)]),
                    Slot(1, 0x1d0, &[Bits(0x8000_0000), Sample(5)]),
                    Answer(0x0056_51e0, &[Bits(0x80)]),
                    Answer(0x0096_11e0, &[Zero]),
                    Answer(0x0057_0f70, &[Sample(9)]),
                    Answer(0x0056_5210, &[Sample(10)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Region(6, 4),
                    Answer(0x0056_4e60, &[Bits(1)]),
                    Slot(1, 0x1d0, &[Bits(0x8000_0000), Sample(5), Sample(7)]),
                    Answer(0x0056_51e0, &[Bits(0x80)]),
                    Answer(0x0096_11e0, &[At(6)]),
                    Slot(6, 0xe8, &[Sample(8)]),
                    Answer(0x0057_0f70, &[Sample(9)]),
                    Answer(0x0056_5210, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_1ea0, methods::tes_invoke_slot_2(Ptr, Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Slot(1, 0x100, &[Bits(1)]),
                    Slot(1, 0x260, &[Sample(3)]),
                    Answer(0x0096_f400, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Slot(1, 0x100, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_1ff0, methods::bgsdecalmanager_query_object_of_node(Ptr) -> u16))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 4),
                Answer(0x0054_95f0, &[At(1)]),
                Slot(1, 0xa8, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_004ab0c0() {
    Diff::new(entry!(
        0x004a_b0c0,
        methods::biped_anim_run_biped_3d_detach(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Zero])],
            &[
                Arguments(&[Bits(0x8000_0000)]),
                Region(6, 4),
                Answer(0x004b_6ce0, &[Sample(1)]),
                Answer(0x0045_0b80, &[Sample(2)]),
                Answer(0x00b5_b1c0, &[Sample(3)]),
                Answer(0x0096_11e0, &[Bits(1), At(6)]),
                Answer(0x00c6_9ee0, &[Sample(5)]),
                Slot(6, 0xe8, &[Sample(7)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000)]),
                Answer(0x004b_6ce0, &[Sample(1)]),
                Answer(0x0045_0b80, &[Sample(2)]),
                Answer(0x00b5_b1c0, &[Sample(3)]),
                Answer(0x0096_11e0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_d1d0, methods::bipedanim_set_slot(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(0, 4), Zero),
                    Slot(1, 0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(0, 4), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(3, 4),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(0, 4), At(3)),
                    Slot(3, 0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_f290, methods::biped_anim_get_lighting_property(Ptr) -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Slot(0, 0x18, &[Sample(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Slot(0, 0x18, &[Bits(1)]),
                    Answer(0x004a_f350, &[Sample(2)]),
                    Answer(0x00a5_9d30, &[Sample(3), Sample(5), Sample(6)]),
                    Answer(0x004a_f340, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Slot(0, 0x18, &[Bits(1)]),
                    Answer(0x004a_f350, &[Sample(2)]),
                    Answer(0x00a5_9d30, &[Sample(3), Sample(5), Bits(1)]),
                    Answer(0x004a_f340, &[Sample(4)]),
                    Answer(0x0044_1110, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Slot(0, 0x18, &[Bits(1)]),
                    Answer(0x004a_f350, &[Sample(2)]),
                    Answer(0x00a5_9d30, &[Sample(3), Sample(5), Bits(1)]),
                    Answer(0x004a_f340, &[Sample(4)]),
                    Answer(0x0044_1110, &[Bits(0x4000_0000), Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e2f0, methods::renderer_construct(Ptr, u32, u8) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 4),
                Region(5, 4),
                Answer(0x0045_cfb0, &[Sample(3)]),
                Answer(0x0045_d180, &[At(5)]),
                Slot(5, 4, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e370, methods::renderer_construct_2(Ptr, u32, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x7f80_0000)]),
                    Region(0, 4),
                    Region(5, 4),
                    Answer(0x0040_e130, &[Sample(3)]),
                    Answer(0x004d_e490, &[At(5)]),
                    Slot(5, 4, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 4),
                    Region(5, 4),
                    Answer(0x0040_e130, &[Sample(3)]),
                    Answer(0x004d_e490, &[At(5)]),
                    Slot(5, 4, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x7f80_0001)]),
                    Region(0, 4),
                    Region(5, 4),
                    Answer(0x0040_e130, &[Sample(3)]),
                    Answer(0x004d_e490, &[At(5)]),
                    Slot(5, 4, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0052_8560,
        methods::exteriorcellloader_invoke_slot(Ptr, u16, u16)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Zero, Zero]),
            Region(0, 4),
            Answer(0x0058_7410, &[Sample(3)]),
            Slot(0, 0x14, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_4340,
        methods::tesobjectcell_clear_c_cell_flags(Ptr, bool)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Zero),
                Slot(0, 0x48, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Zero),
                Slot(0, 0x48, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_4390,
        methods::tes_object_cell_set_temp_public(Ptr, bool)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Zero),
                Slot(0, 0x48, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Zero),
                Slot(0, 0x48, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_4440,
        methods::tesobjectcell_clear_c_cell_game_flags(Ptr, bool)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x26),
                Set8(Member(0, 0x25), Zero),
                Slot(0, 0x48, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x26),
                Set8(Member(0, 0x25), Zero),
                Slot(0, 0x48, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_6bf0,
        methods::tesobjectcell_invoke_cell_extra_data_list(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x0046_10d0, &[Sample(2)]),
            Answer(0x0041_9700, &[Sample(3)]),
            Slot(0, 0x48, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0055_2900,
        methods::tesobjectcell_invoke_cell_update_reference_flags(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0048_4730, &[Sample(2)]),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0046_0340, &[Bits(1)]),
                Answer(0x0042_5fd0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0048_4730, &[Sample(2)]),
                Answer(0x0040_77c0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Region(6, 4),
                Answer(0x0048_4730, &[Sample(2)]),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0046_0340, &[Bits(1)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_ddd0, &[At(6)]),
                Slot(6, 0xc8, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0048_4730, &[Sample(2)]),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0046_0340, &[Bits(1)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_ddd0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0055_d6d0,
        methods::tesobjectrefr_invoke_slot(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 4),
                Slot(1, 0x10, &[Bits(0x8000)]),
                Answer(0x0056_5090, &[Bits(2)]),
                Answer(0x0070_58c0, &[Bits(9)]),
                Answer(0x0070_5b10, &[Sample(5)]),
                Answer(0x0054_b800, &[Sample(6)]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 4),
                Slot(1, 0x10, &[Zero]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 4),
                Slot(1, 0x10, &[Bits(4)]),
                Answer(0x0056_5090, &[Zero]),
                Answer(0x0070_58c0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x24),
                Slot(1, 0x10, &[Bits(4)]),
                Answer(0x0056_5090, &[Zero]),
                Answer(0x0070_58c0, &[Bits(9)]),
                Answer(0x0045_c6b0, &[Sample(8)]),
                Answer(0x0070_5b10, &[Sample(9)]),
                Answer(0x0047_6ab0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_5770, methods::x_angle(Ptr, f32)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x28),
                Slot(0, 0x48, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_57a0,
        methods::tes_object_refr_set_angle_on_reference_y(Ptr, f32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x2c),
            Slot(0, 0x48, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0057_6420, methods::tes_object_refr_get_face_animation_data(Ptr, u32) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 4),
                Slot(0, 0x1b4, &[At(2)]),
                Slot(2, 0x100, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x1b4, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_8920,
        methods::tesobjectrefr_invoke_slot_2(Ptr, u8)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Zero]),
            Region(0, 4),
            Slot(0, 0x1d0, &[Sample(2)]),
            Answer(0x00c6_bd00, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_0057a8d0() {
    Diff::new(entry!(0x0057_a8d0, methods::tesobjectrefr_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Region(2, 4),
                    Set32(Member(0, 0xc), At(2)),
                    Slot(2, 0, &[Sample(3)]),
                    Answer(0x0040_ecb0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x0040_ecb0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005c_1c10,
        methods::tes_object_refr_set_scale(Ptr, f32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0056_7490, &[Sample(2)]),
                Slot(0, 0xc8, &[Sample(3)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}
