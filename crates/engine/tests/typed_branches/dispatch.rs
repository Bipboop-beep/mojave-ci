use super::*;
use engine_typed::dispatch::{methods, DISPATCH};

#[test]
fn conditions_from_00800700() {
    Diff::new(entry!(0x0080_0700, methods::initialize_offset(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c0),
                    Set8(Member(0, 0x2b4), Zero),
                    Set32(Global(0x0101_2054), Sample(2)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2b5),
                    Set8(Member(0, 0x2b4), Bits(1)),
                ],
            ],
            true,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x0080_09d0, methods::set_offset(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2b6),
                    Set8(Member(0, 0x2b4), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2b5),
                    Set8(Member(0, 0x2b4), Zero),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x0080_41c0, methods::update_form_type(Ptr, u32)))
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero]), Region(0, 0x40)],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x40),
                    Answer(0x0040_1170, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x40),
                    Answer(0x0040_1170, &[Bits(0x18)]),
                    Answer(0x0080_3e80, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x40),
                    Answer(0x0040_1170, &[Zero, Bits(0x1a)]),
                    Answer(0x0080_3e80, &[Sample(5)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_da30, methods::object_get(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_de60, methods::get_limit(Ptr) -> bool))
        .family(&DISPATCH)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(0xfd)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_fd30, methods::initialize_globals()))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_e134), Bits(1)),
                    Answer(0x0084_fd70, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_e134), Zero)],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0084_fec0,
        methods::invoke_string_copy(Ptr, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_6d30, &[Sample(3)]),
                Answer(0x0044_a670, &[Bits(8)]),
                Answer(0x0040_4dc0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_6d30, &[Sample(3)]),
                Answer(0x0044_a670, &[Zero]),
                Answer(0x0040_6d50, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_6d30, &[Sample(3)]),
                Answer(0x0044_a670, &[Bits(8)]),
                Answer(0x0040_4dc0, &[Bits(1)]),
                Answer(0x0040_6d50, &[Sample(6)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x0085_2700, methods::get_offset(Ptr) -> bool))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(0x20)),
                ],
                &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_ce80,
        methods::interlocked_decrement_destruct()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011f_3294), Zero),
                Answer(0x00fd_f1c4, &[Zero]),
            ],
            &[Arguments(&[]), Answer(0x00fd_f1c4, &[Bits(1)])],
            &[
                Arguments(&[]),
                Set32(Global(0x011f_3294), Bits(1)),
                Answer(0x00fd_f1c4, &[Zero]),
                Answer(0x00fd_f0a8, &[Sample(2)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_cfe0, methods::close_handle_destruct(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x00fd_f07c, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_d0a0, methods::e_pointer_update_co_task_mem_alloc(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x009f_d080, &[Sample(2)]),
                    Answer(0x00fd_f460, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x009f_d080, &[Sample(2)]),
                    Answer(0x00fd_f460, &[Bits(1)]),
                    Answer(0x00ec_44d0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_d180, methods::get_step(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 0xc),
                    Set32(Member(0, 0), At(1)),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_94f0, methods::initialize_globals_3() -> u32))
        .family(&DISPATCH)
        .goes_by_address(&[0x00a2_91f0])
        .with_paths(
            &[
                &[Arguments(&[]), Set8(Global(0x011f_367e), Bits(1))],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011f_367e), Zero),
                    Set32(Global(0x011f_3e28), Sample(1)),
                    Set32(Global(0x011f_3ac8), Sample(2)),
                    Set32(Global(0x011f_3a38), Sample(3)),
                    Set32(Global(0x011f_39a8), Sample(4)),
                    Set32(Global(0x011f_3918), Sample(5)),
                    Set8(Global(0x011f_3776), Sample(6)),
                    Answer(0x00a2_91f0, &[Sample(7)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a3_0330, methods::ni_interp_controller_construct_2() -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x3e),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00a2_f8c0, &[Sample(1)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a4_11c0, methods::create_blend_interpolator_query_operator_new(u32, u32, u32, u32, u32, u32) -> Ptr)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Answer(0x00aa_13e0, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Answer(0x00aa_13e0, &[Bits(1)]), Answer(0x00a4_0520, &[Sample(7)])]], true).goes_by_address(&[0x00a6_d220, 0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x00a4_11f0, methods::ni_float_extra_data_controller_construct() -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 4),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00a5_72a0, &[Sample(1)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a6_d290])
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00a537f0() {
    Diff::new(entry!(0x00a5_37f0, methods::ni_bool_data_create_object() -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x15),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00a5_d3a0, &[Sample(1)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_40d0, methods::destruct(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xc),
                    Answer(0x00b6_01a0, &[Sample(3)]),
                    Answer(0x00aa_10f0, &[Sample(5)]),
                    Answer(0x00aa_4060, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Answer(0x00b6_01a0, &[Sample(3)]),
                    Answer(0x00aa_10f0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_40a0, methods::destroy_node_map(u32)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x00b6_01a0, &[Sample(3), Sample(4)]),
                Answer(0x00aa_10f0, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_4370, methods::remove_all_destruct(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xc),
                    Answer(0x00b6_01a0, &[Sample(3), Sample(4)]),
                    Answer(0x00aa_10f0, &[Sample(6)]),
                    Answer(0x00aa_4060, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Answer(0x00b6_01a0, &[Sample(3), Sample(4)]),
                    Answer(0x00aa_10f0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_4410, methods::ni_t_array_destruct(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Answer(0x00aa_10f0, &[Sample(4)]),
                    Answer(0x00aa_4060, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 8),
                    Answer(0x00aa_10f0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_7750, methods::ni_blend_bool_interpolator_construct(Ptr, u32, u32, u32, f32, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Answer(0x00aa_13e0, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Answer(0x00aa_13e0, &[Bits(1)]), Answer(0x00a5_6560, &[Sample(7)])]], true).goes_by_address(&[0x00a7_b690, 0x00a8_a970]).run().assert_same();
    Diff::new(entry!(
        0x00a5_f7b0,
        methods::ni_source_texture_construct(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Global(0x011f_4500), Zero),
                Set32(Global(0x011f_4504), Zero),
                Answer(0x00fd_f05c, &[Sample(1)]),
                Answer(0x00fd_f100, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Global(0x011f_4500), Bits(1)),
                Set32(Global(0x011f_4504), Zero),
                Answer(0x00fd_f05c, &[Sample(1)]),
                Answer(0x00fd_f100, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(3, 0x30),
                Region(0, 0x30),
                Set32(Global(0x011f_4500), Zero),
                Set32(Global(0x011f_4504), At(3)),
                Answer(0x00fd_f05c, &[Sample(1)]),
                Answer(0x00fd_f100, &[Sample(7)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a6_e960,
        methods::ni_default_av_object_palette_invoke_map_remove_all(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x00aa_01f0, &[Sample(2)]),
                Answer(0x00a6_e870, &[Sample(3)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
    .run()
    .assert_same();
    Diff::new(entry!(0x00a6_ea00, methods::remove_all_destruct_2(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xc),
                    Answer(0x00aa_01f0, &[Sample(3)]),
                    Answer(0x00aa_10f0, &[Sample(5)]),
                    Answer(0x00aa_4060, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Answer(0x00aa_01f0, &[Sample(3)]),
                    Answer(0x00aa_10f0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a7_24e0, methods::ni_additional_geometry_data_ni_agd_data_block(Ptr, u32) -> Ptr)).family(&DISPATCH).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x00aa_4060, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).goes_by_address(&[0x00a7_b690, 0x00a8_a970]).run().assert_same();
    Diff::new(entry!(0x00a7_5ec0, methods::ni_tri_strips_data_install_table_and_call() -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x50),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00a8_a970, &[Sample(1)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a7_b790, methods::ni_tri_shape_data_create_object() -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x58),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00a8_a970, &[Sample(1)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00a8_1760, methods::ni_tri_shape_dynamic_data_install_table_and_call() -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
            &[
                Arguments(&[]),
                Region(0, 0x5c),
                Answer(0x00aa_13e0, &[At(0)]),
                Answer(0x00a7_b690, &[Sample(1)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
    .run()
    .assert_same();
    Diff::new(entry!(0x00a9_9a10, methods::ni_integers_extra_data_install_table_and_call() -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x14),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00a7_b2e0, &[Sample(1)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a9_9cd0, methods::ni_integer_extra_data_construct() -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 0x10),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00a7_b2e0, &[Sample(1)]),
                ],
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
            ],
            false,
        )
        .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a9_aea0, methods::ni_bsp_node_construct() -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0xac),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00a5_ecb0, &[Sample(1)]),
                    Answer(0x00a6_9940, &[Sample(3), Sample(4)]),
                    Answer(0x0060_bef0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_02b0, methods::destruct_2(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xc),
                    Answer(0x00aa_01f0, &[Sample(3)]),
                    Answer(0x00aa_10f0, &[Sample(5)]),
                    Answer(0x00aa_4060, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Answer(0x00aa_01f0, &[Sample(3)]),
                    Answer(0x00aa_10f0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a7_b690, 0x00a8_a970])
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00aa1a70() {
    Diff::new(entry!(0x00aa_1a70, methods::initialize_callback_slot(u32)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Bits(1)]), Set32(Global(0x011a_c228), Sample(1))],
                &[Arguments(&[Zero]), Set32(Global(0x011a_c228), Sample(1))],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_3530, methods::get_offset_4(u32, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[At(0), At(1)]), Region(0, 8), Region(1, 8)],
                &[Arguments(&[Bits(0x3431_0000), Bits(0x3431_0000)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_a5b0, methods::abstract_heap_destruct(u32, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00aa_8da0, &[Sample(2)]),
                    Answer(0x00aa_4060, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00aa_8da0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00aa_a5e0,
        methods::initialize_block_free_previous(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(1, 0x10),
                Set32(Member(0, 8), At(1)),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(2, 0xc),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0xc), At(2)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00ad_5e20, methods::query(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(1), Sample(2), Sample(3)]),
                    Answer(0x00ec_7ce3, &[Sample(4)]),
                ],
                &[Arguments(&[Zero, Zero, Sample(2), Sample(3)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ad_6990, methods::invoke_string_npos(u32, u32)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)])],
                &[
                    Arguments(&[Bits(1), Sample(1)]),
                    Set32(Global(0x0101_73f0), Sample(3)),
                    Answer(0x0044_a730, &[Sample(2)]),
                    Answer(0x0044_a580, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ae_8010, methods::remove_tail_update_free_node(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 4), Zero),
                    Answer(0x0045_cee0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Region(2, 4),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 4), At(2)),
                    Answer(0x0045_cee0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00af_ea20,
        methods::bs_simple_array_update_move_words(Ptr, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(0xffff_fffd)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0042_fb60, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x7fff_f529), Bits(0x7fff_fed6)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x8000_0003)),
                Answer(0x0042_fb60, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00af_f060, methods::flush_file_buffers_query_flush_file_buffers(Ptr) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x00fd_f138, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x00fd_f138, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00b4_6170, methods::get_stream_state(u32) -> i32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Region(1, 4),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Region(1, 0x38),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(1, 0), Bits(0xd)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_6990, methods::get_stream_state_2(u32, u32, u32) -> i32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1), Sample(2)])],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x20),
                    Region(3, 0x16b8),
                    Set32(Member(0, 0x1c), At(3)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_6b00, methods::query_bound(u32, u32) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x20),
                    Region(2, 0x2c),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0x28), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x20),
                    Region(2, 0x4c),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0x28), Bits(0xf)),
                    Set32(Member(2, 0x48), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x20),
                    Region(2, 0x4c),
                    Set32(Member(0, 0x1c), At(2)),
                    Set32(Member(2, 0x28), Bits(0xf)),
                    Set32(Member(2, 0x48), Bits(0xf)),
                    Answer(0x00b4_dea0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_f510, methods::initialize_globals_4()))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011f_949c), Bits(1)),
                    Set32(Global(0x011f_91a8), Sample(1)),
                    Answer(0x00b6_da10, &[Sample(2)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011f_949c), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_9930, methods::update_release_target(Ptr)))
        .family(&DISPATCH)
        .goes_by_address(&[0x00e8_0190])
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 0x68),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0x64), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 0x68),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0x64), Bits(1)),
                    Answer(0x00e8_0190, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_8690, methods::destruct_3(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x00b6_7380, &[Sample(3)]),
                    Answer(0x00aa_1460, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Answer(0x00b6_7380, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_86c0, methods::clarify_shader_update_update_properties(Ptr, u32, u32, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[At(0), Bits(0xffff_ff64), Sample(2), Sample(3)]), Region(0,0xb0), Region(5,4), Set32(Member(0,0xac),At(5)), Set32(Member(5,0),Zero), Answer(0x00a5_a040, &[Sample(4)])], &[Arguments(&[At(0), Zero, Sample(2), Sample(3)]), Region(0,0xb0), Region(5,4), Set32(Member(0,0xac),At(5)), Set32(Member(5,0),Zero)], &[Arguments(&[At(0), Zero, Sample(2), Sample(3)]), Region(0,0xb0), Region(5,4), Set32(Member(0,0xac),At(5)), Set32(Member(5,0),Bits(1))]], false).run().assert_same();
}

#[test]
fn conditions_from_00bc3350() {
    Diff::new(entry!(0x00bc_3350, methods::destruct_4(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00a3_60d0, &[Sample(2)]),
                    Answer(0x00aa_1460, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00a3_60d0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00bc_3800, methods::volumetric_fog_shader_property_destruct(Ptr, u32) -> Ptr),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Answer(0x00ba_a0e0, &[Sample(3)]),
                Answer(0x00aa_1460, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Answer(0x00ba_a0e0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x00bc_3930, methods::volumetric_fog_shader_property_test_color_compare(Ptr, u32) -> bool)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x004a_4c90, &[Bits(1)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x004a_4c90, &[Zero]), Answer(0x00c9_a420, &[Sample(3)])]], false).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x00c0_4d60, methods::is_active_get_offset(Ptr) -> bool))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x64),
                    Set32(Member(0, 0x60), Bits(1)),
                    Set8(Global(0x011f_941e), Sample(2)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x64),
                    Set32(Member(0, 0x60), Zero),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_4d80, methods::initialize_offset_2(Ptr, u8)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x59),
                    Set8(Member(0, 0x58), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x59),
                    Set8(Member(0, 0x58), Zero),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_5350, methods::is_active_get_bool(Ptr) -> bool))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Set8(Global(0x011f_9422), Bits(1)),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Set8(Global(0x011f_9422), Zero),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_5880, methods::ni_rtti_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x104),
                    Set32(Member(0, 0x24), Zero),
                    Answer(0x00bb_4520, &[Sample(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x104),
                    Set32(Member(0, 0x24), Bits(0x0080_0000)),
                    Answer(0x00bb_4520, &[Sample(1)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_58c0, methods::destruct_5(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x00bb_45b0, &[Sample(3)]),
                    Answer(0x00aa_1460, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Answer(0x00bb_45b0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c1_a450, methods::destruct_6(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00a8_9760, &[Sample(2)]),
                    Answer(0x00aa_1460, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00a8_9760, &[Sample(2)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c1_ad50, methods::initialize(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x0120_24d4), Zero),
                    Answer(0x00aa_2080, &[Sample(2)]),
                ],
                &[Arguments(&[Sample(0)]), Set32(Global(0x0120_24d4), Bits(1))],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_5710, methods::attach_point_array_deleting_dtor(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Answer(0x00aa_10f0, &[Sample(4)]),
                    Answer(0x00aa_4060, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 8),
                    Answer(0x00aa_10f0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_5760, methods::attach_point_array_ctor(Ptr, u16, u16) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x10),
                    Answer(0x00aa_1070, &[Sample(8)]),
                ],
                &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x10)],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_9840, methods::set_offset_2(Ptr, u32)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Region(2, 0x20),
                    Set32(Member(0, 4), At(2)),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                ],
            ],
            true,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ca_bfd0,
        methods::invoke_proxy_fill_info(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00ca_c9a0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_1710, methods::destruct_7(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00cc_1520, &[Sample(2)]),
                    Answer(0x00aa_1460, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00cc_1520, &[Sample(2)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_19e0, methods::destruct_8(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Answer(0x00aa_10f0, &[Sample(4)]),
                    Answer(0x00aa_4060, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 8),
                    Answer(0x00aa_10f0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00d213d0() {
    Diff::new(entry!(0x00d2_13d0, methods::get_step_2(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[Bits(1)])], &[Arguments(&[Zero])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d5_4960,
        methods::hk_scaled_mopp_bv_tree_shape_destruct(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(3)]),
                Answer(0x00d5_43e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
                Answer(0x00d5_43e0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e7_e7a0, methods::destruct_9(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00e7_ec60, &[Sample(2)]),
                    Answer(0x00aa_4060, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00e7_ec60, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_ed80, methods::initialize_globals_5()))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 0x10),
                    Region(1, 0xc),
                    Set32(Global(0x0126_f6cc), At(0)),
                    Set32(Member(0, 0xc), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(1, 8), Zero),
                    Answer(0x00e7_e7c0, &[Sample(4)]),
                    Answer(0x00aa_4060, &[Sample(7), Sample(10)]),
                    Answer(0x00aa_10f0, &[Sample(9)]),
                ],
                &[Arguments(&[]), Set32(Global(0x0126_f6cc), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_f6cc), At(0)),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x00aa_10f0, &[Sample(9)]),
                    Answer(0x00aa_4060, &[Sample(10)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x10),
                    Region(1, 0xc),
                    Set32(Global(0x0126_f6cc), At(0)),
                    Set32(Member(0, 0xc), At(1)),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(1, 8), Zero),
                    Answer(0x00aa_4060, &[Sample(7), Sample(10)]),
                    Answer(0x00aa_10f0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x10),
                    Region(1, 0xc),
                    Set32(Global(0x0126_f6cc), At(0)),
                    Set32(Member(0, 0xc), At(1)),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(1, 8), Bits(0x2000_0000)),
                    Answer(0x00e7_e7a0, &[Sample(6)]),
                    Answer(0x00aa_4060, &[Sample(7), Sample(10)]),
                    Answer(0x00aa_10f0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e8_03f0,
        methods::memory_manager_initialize_globals()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x0126_f72c), Bits(1)),
                Answer(0x00a9_0ac0, &[Sample(1)]),
                Answer(0x00aa_4060, &[Sample(2)]),
            ],
            &[Arguments(&[]), Set32(Global(0x0126_f72c), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e9_8b10, methods::destruct_10(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Answer(0x00aa_10f0, &[Sample(4)]),
                    Answer(0x00aa_4060, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 8),
                    Answer(0x00aa_10f0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3192, methods::destruct_11(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00ac_b720, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00ac_b720, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_32e3, methods::lockit_ctor(Ptr, i32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Answer(0x00ec_3aef, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Bits(0x4000_0000)]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_330b, methods::destruct_12(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x00ec_3aff, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(0x4000_0000)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3437, methods::at_module_exit(u32)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x00ec_658f, &[Bits(1)]),
                    Answer(0x00ec_f335, &[Sample(2)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x00ec_658f, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_34da, methods::set_global_locale(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Set8(Global(0x0126_fbbc), Zero),
                    Set32(Global(0x0126_fb98), Sample(3)),
                    Answer(0x00ec_3b0f, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set8(Global(0x0126_fbbc), Bits(1)),
                    Set32(Global(0x0126_fb98), Sample(3)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_35d7, methods::locinfo_dtor(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x50), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x58),
                    Set32(Member(0, 0x50), Bits(1)),
                    Set32(Member(0, 0x54), Zero),
                    Answer(0x00ed_036e, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x58),
                    Set32(Member(0, 0x50), Bits(1)),
                    Set32(Member(0, 0x54), Bits(0x20)),
                    Answer(0x00ed_036e, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_38a9, methods::getctype(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 8),
                    Region(0, 0x10),
                    Answer(0x00ed_0cb9, &[At(1)]),
                    Answer(0x00ed_0c93, &[Sample(4)]),
                    Answer(0x00ed_0d24, &[Bits(1)]),
                    Answer(0x00ed_08c8, &[Sample(8)]),
                    Answer(0x00ec_44d0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 8),
                    Region(0, 0x10),
                    Answer(0x00ed_0cb9, &[At(1)]),
                    Answer(0x00ed_0c93, &[Sample(4)]),
                    Answer(0x00ed_0d24, &[Zero]),
                    Answer(0x00ed_08c8, &[Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3b9a, methods::query_atexit() -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00ec_658f, &[Bits(1)])],
                &[Arguments(&[]), Answer(0x00ec_658f, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_408c, methods::security_check_cookie(u32)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero]), Set32(Global(0x011c_16bc), Zero)],
                &[
                    Arguments(&[Bits(1)]),
                    Set32(Global(0x011c_16bc), Zero),
                    Answer(0x00ed_159c, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_7ad2, methods::bad_typeid_deleting_dtor(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x00ec_79a1, &[Sample(3)]),
                    Answer(0x0040_1030, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Answer(0x00ec_79a1, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00ec7d40() {
    Diff::new(entry!(0x00ec_7d40, methods::object_get_2(i32) -> i32))
        .family(&DISPATCH)
        .with_paths(
            &[&[Arguments(&[Zero])], &[Arguments(&[Bits(0x8000_0000)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ed_417e, methods::initialize_globals_6() -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x0127_1a90), Zero),
                    Answer(0x00ed_3fe4, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x0127_1a90), Bits(1))],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6236, methods::get_fmode(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Region(1, 4),
                    Answer(0x00ec_85e3, &[At(1)]),
                    Answer(0x00ec_7c30, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Global(0x0127_08dc), Sample(4)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6c1b, methods::strdup(Ptr) -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x00ec_6130, &[Sample(1)]),
                    Answer(0x00ec_d1c7, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x00ec_6130, &[Sample(1)]),
                    Answer(0x00ec_d1c7, &[Bits(1)]),
                    Answer(0x00ec_65a6, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x00ec_6130, &[Sample(1)]),
                    Answer(0x00ec_d1c7, &[Bits(1)]),
                    Answer(0x00ec_65a6, &[Bits(1)]),
                    Answer(0x00ec_7b08, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fc_7490,
        methods::interlocked_increment_initialize_globals()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011f_49e0), Bits(1)),
                Set32(Global(0x0109_b220), Zero),
                Set32(Global(0x0126_f750), Sample(3)),
                Answer(0x00fd_f1c0, &[Sample(2)]),
                Answer(0x00ec_658f, &[Sample(4)]),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011f_49e0), Zero),
                Set32(Global(0x0109_b220), Zero),
                Set32(Global(0x0126_f750), Sample(3)),
                Answer(0x00ec_658f, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_00802220() {
    Diff::new(entry!(
        0x0080_2220,
        methods::set_body_part_enabled_invoke_set_body_part_enabled(Ptr, u32, u32, u8)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x005e_4810, &[Sample(4), Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0083_de40, methods::test_callee(Ptr) -> bool))
        .family(&DISPATCH)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0040_48e0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_dea0, methods::query_callee(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0040_48e0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_4fc0, methods::query_step(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_1000, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_b630, methods::query_free_sized(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0042_f5d0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_e490, methods::get_offset_2(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_9f20, methods::address_of_offset(Ptr) -> u32))
        .family(&DISPATCH)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd8)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_0ff0, methods::get_offset_3(u32) -> bool))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_dea0, methods::get_shift(u32) -> u32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_f530, methods::read_global() -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011f_91ac), Sample(0)),
                Answer(0x00b8_b190, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_5870, methods::fld1_get(Ptr) -> f32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[Sample(0)])]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c1_a2f0, methods::query_call(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00b7_a870, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_c860, methods::get_offset_5(Ptr) -> f32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x1b0)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_4d70, methods::get_offset_6(Ptr) -> f32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x1c)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_4db0, methods::get_offset_7(Ptr) -> f32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x14)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_4dd0, methods::get_offset_8(Ptr) -> f32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x18)]], true)
        .run()
        .assert_same();
}

#[test]
fn queries_from_00ec3bda() {
    Diff::new(entry!(0x00ec_3bda, methods::get_shift_2(u32) -> u32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
}

#[test]
fn slots_from_00802260() {
    Diff::new(entry!(
        0x0080_2260,
        methods::invoke_biped_entry(Ptr, u32, u32, u8)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(1, 4),
                Slot(1, 0x1e8, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(1, 4),
                Region(5, 0xc),
                Set32(Member(5, 8), Zero),
                Slot(1, 0x1e8, &[Bits(0x8000_0000)]),
                Answer(0x0043_f220, &[At(5)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(1, 4),
                Region(5, 0xc),
                Set32(Member(5, 8), Bits(1)),
                Slot(1, 0x1e8, &[Bits(0x8000_0000)]),
                Answer(0x0043_f220, &[At(5)]),
                Answer(0x0045_0f90, &[Sample(7)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0084_4c90,
        methods::update_should_shrink(Ptr, u32, u8)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0xc),
                Answer(0x006f_3170, &[Zero]),
                Answer(0x0072_ba80, &[Sample(13)]),
                Answer(0x0069_2480, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0xc),
                Answer(0x0072_ba80, &[Sample(13)]),
                Answer(0x0069_2480, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0x10),
                Answer(0x006f_3170, &[Bits(1)]),
                Answer(0x0086_9600, &[Sample(4)]),
                Slot(0, 4, &[Sample(5)]),
                Answer(0x0069_2480, &[Sample(7), Sample(10)]),
                Answer(0x0072_ba80, &[Sample(8)]),
                Answer(0x006a_8500, &[Sample(11)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x0085_27d0, methods::initialize_globals_2()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 4),
                Region(2, 0x1d),
                Set32(Global(0x011d_e134), At(2)),
                Answer(0x00af_2e50, &[At(0)]),
                Slot(0, 0xc, &[Sample(1)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0086_7090,
        methods::initialize_globals_held_object()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(0, 4),
                Set32(Global(0x0126_fac4), At(0)),
                Slot(0, 0, &[Sample(1)]),
            ],
            &[Arguments(&[]), Set32(Global(0x0126_fac4), Zero)],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_8170, methods::query_extra_list(Ptr) -> u8))
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x22c, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Slot(0, 0x22c, &[Bits(1)]),
                    Answer(0x005d_43c0, &[Sample(2)]),
                    Answer(0x0041_0220, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Slot(0, 0x22c, &[Bits(1)]),
                    Answer(0x005d_43c0, &[Sample(2)]),
                    Answer(0x0041_0220, &[Bits(1)]),
                    Answer(0x008a_81c0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_ceb0, methods::e_pointer_get_e_pointer(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 4),
                    Slot(0, 4, &[Sample(3)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_1ee0, methods::bs_simple_array_update_array_resize(Ptr) -> u32))
        .family(&DISPATCH)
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
                    Region(1, 4),
                    Set32(Member(0, 4), At(1)),
                    Slot(0, 0xc, &[At(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 8), Bits(0xc01)),
                    Set32(Member(0, 0xc), Bits(0xc01)),
                    Region(1, 4),
                    Set32(Member(0, 4), At(1)),
                    Slot(0, 0xc, &[At(1)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_f860, methods::interlocked_decrement_initialize(Ptr, Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0001_0000)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x00fd_f1c0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0001_0000)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(0x2000)),
                    Answer(0x00fd_f1c4, &[Bits(1)]),
                    Answer(0x00fd_f1c0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0001_0000)]),
                    Region(0, 4),
                    Region(2, 4),
                    Set32(Member(0, 0), At(2)),
                    Answer(0x00fd_f1c4, &[Zero]),
                    Slot(2, 4, &[Sample(4)]),
                    Answer(0x00fd_f1c0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(0x3432_0000)),
                    Answer(0x00fd_f1c4, &[Bits(0x4000_0000)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1a90, methods::ni_file_get_seek_origin(u32, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Global(0x010a_2484), Sample(2)),
                Slot(0, 0x14, &[Sample(3)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b7_9950,
        methods::ni_pointer_update_import_interlocked_decrement(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x60),
                Set32(Member(0, 0x5c), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x60),
                Set32(Member(0, 0x5c), Bits(2)),
                Answer(0x00fd_f1c4, &[Bits(1)]),
                Answer(0x00fd_f1c0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x60),
                Set32(Member(0, 0x5c), Zero),
                Answer(0x00fd_f1c0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0002_0001)]),
                Region(0, 0x60),
                Region(2, 4),
                Set32(Member(0, 0x5c), At(2)),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(2, 4, &[Sample(4)]),
                Answer(0x00fd_f1c0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x60),
                Region(2, 4),
                Set32(Member(0, 0x5c), At(2)),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(2, 4, &[Sample(4)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x00be_08c0, methods::invoke_get_property(Ptr, Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Answer(0x00a5_9d30, &[At(2)]),
                Slot(2, 0x9c, &[Sample(3)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_12a0, methods::interlocked_decrement_destruct_2(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Set32(Member(0, 0x38), Bits(1)),
                    Set32(Global(0x0109_b220), Zero),
                    Set32(Member(0, 0x34), Bits(1)),
                    Answer(0x00fd_f1c4, &[Sample(4), Bits(1)]),
                    Answer(0x00a6_d290, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Set32(Member(0, 0x38), Zero),
                    Set32(Global(0x0109_b220), Zero),
                    Set32(Member(0, 0x34), Bits(1)),
                    Answer(0x00fd_f1c4, &[Bits(1)]),
                    Answer(0x00a6_d290, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Set32(Member(0, 0x38), Zero),
                    Set32(Global(0x0109_b220), Zero),
                    Set32(Member(0, 0x34), Zero),
                    Answer(0x00a6_d290, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Region(5, 4),
                    Set32(Member(0, 0x38), Zero),
                    Set32(Global(0x0109_b220), Zero),
                    Set32(Member(0, 0x34), At(5)),
                    Answer(0x00fd_f1c4, &[Zero]),
                    Slot(5, 4, &[Sample(7)]),
                    Answer(0x00a6_d290, &[Sample(8)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00ca_9610, methods::hkp_character_context_construct(Ptr, u32, u32, u32) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x14),
            Region(6, 4),
            Region(8, 4),
            Answer(0x00cb_c510, &[At(6), At(8)]),
            Slot(6, 0x14, &[Sample(7)]),
            Slot(8, 0x10, &[Sample(9)]),
        ]],
        false,
    )
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_f3c0, methods::hk_array_clear(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x1c),
                    Region(2, 4),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(0, 0x18), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 0x10, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x1c),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x18), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_a4e0, methods::destroy_and_free_sized_block(Ptr, u8) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(3, 0x14),
                    Region(0, 6),
                    Region(4, 4),
                    Set32(Member(3, 0x10), At(4)),
                    Answer(0x00d5_9870, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 8, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Zero]),
                    Answer(0x00d5_9870, &[Sample(2)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
}

#[test]
fn writes_from_00a25f60() {
    Diff::new(entry!(
        0x00a2_5f60,
        methods::update(u32, u32, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), At(2), Sample(3), Sample(4)]),
            Region(1, 4),
            Region(2, 4),
            Answer(0x00ec_44d0, &[Sample(6)]),
        ]],
        false,
    )
    .goes_by_address(&[0x00a6_d220])
    .run()
    .assert_same();
    Diff::new(entry!(0x00a2_f8c0, methods::ni_interp_controller_construct(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xa),
                Answer(0x00a6_d220, &[Sample(1)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_f1e0, methods::ni_vertex_color_property_construct(u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1a),
                Answer(0x00a5_c200, &[Sample(1)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a5_f4d0, methods::ni_z_buffer_property_construct(u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1a),
                Answer(0x00a5_c200, &[Sample(1)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a9_9950, methods::ni_extra_data_destruct(u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x00aa_10f0, &[Sample(3)]),
                Answer(0x00a7_b300, &[Sample(4)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a9_9980, methods::ni_extra_data_construct(u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x14),
                Answer(0x00a7_b2e0, &[Sample(3)]),
                Answer(0x00a9_9800, &[Sample(6)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d220, 0x00a7_b2e0, 0x00a9_9800])
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_0390, methods::construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Answer(0x00fd_f1c0, &[Sample(3)]),
                Answer(0x00aa_1070, &[Sample(7)]),
                Answer(0x00ec_61c0, &[Sample(9)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b4_f570,
        methods::initialize_globals_cleared_word()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[Arguments(&[]), Set32(Global(0x011f_9168), Sample(0))]],
        false,
    )
    .goes_by_address(&[0x00a6_d220])
    .run()
    .assert_same();
    Diff::new(entry!(0x00bc_3040, methods::set_inner(Ptr, u32)))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x30),
                Region(2, 0x44),
                Region(1, 4),
                Set32(Member(0, 0x2c), At(2)),
            ]],
            true,
        )
        .goes_by_address(&[0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c0_bb20,
        methods::initialize_offset_3(Ptr, Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), At(2)]),
            Region(1, 0x28),
            Region(3, 0x18),
            Region(4, 0xc),
            Region(2, 0xb8),
            Region(7, 4),
            Region(8, 0xc),
            Set32(Member(1, 0x24), At(3)),
            Set32(Member(3, 0x10), At(4)),
            Set32(Global(0x011f_9530), Sample(5)),
            Set32(Member(2, 0xb4), At(7)),
            Set32(Member(3, 0x14), At(8)),
        ]],
        false,
    )
    .goes_by_address(&[0x00a6_d220])
    .run()
    .assert_same();
    Diff::new(entry!(0x00ca_9580, methods::construct_2(Ptr, u32, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x28),
                Set32(Global(0x0101_7868), Sample(3)),
                Set32(Global(0x010c_8190), Sample(12)),
                Answer(0x00c9_0510, &[Sample(15)]),
            ]],
            true,
        )
        .goes_by_address(&[0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_4190, methods::bhk_position_constraint_motor_ctor(Ptr) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x00cd_f560, &[Sample(1)]),
            ]],
            true,
        )
        .goes_by_address(&[0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3020, methods::ni_t_map_base_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x00ec_61c0, &[Sample(7)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3cdf, methods::unwind_nested_frames(Ptr, Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 8),
                Answer(0x00ee_8210, &[Sample(2)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3f87, methods::create_frame_info(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(3, 0x9c),
                Region(6, 0x9c),
                Answer(0x00ed_11de, &[At(3), At(6)]),
            ]],
            false,
        )
        .goes_by_address(&[0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ee_626f,
        methods::invalid_handle_value_initialize_globals()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011c_2f74), Sample(1)),
            Answer(0x00fd_f088, &[Sample(0)]),
        ]],
        false,
    )
    .goes_by_address(&[0x00a6_d220])
    .run()
    .assert_same();
}

#[test]
fn writes_from_00fb5f40() {
    Diff::new(entry!(0x00fb_5f40, methods::initialize_globals_7() -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0101_6248), Sample(0)),
                Set32(Global(0x011a_b5a4), Sample(1)),
                Set32(Global(0x011a_b5b0), Sample(2)),
                Set32(Global(0x011a_b59c), Sample(3)),
                Set32(Global(0x011a_b598), Sample(4)),
                Set32(Global(0x011a_b5ac), Sample(5)),
                Set32(Global(0x011a_b5a8), Sample(6)),
                Answer(0x00a8_8cd0, &[Sample(7)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ffc0, methods::initialize_globals_8()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x010d_6ae4), Sample(0)),
                Set8(Global(0x011b_7b89), Sample(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
}
