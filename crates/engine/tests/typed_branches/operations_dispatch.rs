use super::*;
use engine_typed::dispatch::{operations, DISPATCH};

#[test]
fn conditions_from_00801a60() {
    Diff::new(entry!(
        0x0080_1a60,
        operations::invoke_check(Ptr, u32, u32, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2), Sample(3), Sample(4)]),
                Answer(0x0070_9d00, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x2b5),
                Set8(Member(0, 0x129), Bits(1)),
                Set8(Member(0, 0x2b4), Zero),
                Answer(0x0070_9d00, &[Zero]),
                Answer(0x0080_1bb0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x12a),
                Set8(Member(0, 0x129), Zero),
                Answer(0x0070_9d00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x2b5),
                Set8(Member(0, 0x129), Bits(0x80)),
                Set8(Member(0, 0x2b4), Bits(1)),
                Answer(0x0070_9d00, &[Zero]),
                Answer(0x0080_1ad0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0080_29c0, operations::test_offset(Ptr, u32, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x20),
                    Answer(0x0080_2a20, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Sample(1), Sample(2)]),
                    Answer(0x0080_2a20, &[Bits(u32::MAX)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0080_2a90, operations::initialize_globals()))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_b800), Bits(1))],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_b800), Zero),
                    Answer(0x0040_1000, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_b800), Zero),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0080_27d0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_fd70, operations::destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0084_fe50, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0084_fe50, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_4130, operations::destruct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0086_4100, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0086_4100, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0086_4240, operations::set_at_grow_query_array_set_at(Ptr, u32, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Sample(2)]),
                Region(0, 0x18),
                Set32(Member(0, 8), Bits(2)),
                Answer(0x0086_4280, &[Sample(5)]),
                Answer(0x0061_bd20, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0061_bd20, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_9a50, operations::query_interface_id(Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x009f_9980, &[Zero, Zero])],
                &[Arguments(&[Sample(0)]), Answer(0x009f_9980, &[Bits(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_9cb0,
        operations::co_task_mem_free_invoke_co_task_mem_free(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1)]),
                Answer(0x009f_9c20, &[Sample(1)]),
                Answer(0x00fd_f45c, &[Sample(2)]),
            ],
            &[Arguments(&[Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_9d90, operations::e_pointer_get_e_pointer(Ptr, u32, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1), Zero])],
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(0, 0xc),
                    Region(2, 4),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a330, operations::query_argument(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x009f_9d50, &[Bits(0x8000_0000)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x009f_9d50, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a480, operations::e_pointer_get_e_pointer_3(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[Arguments(&[At(0), At(1)]), Region(0, 0x14), Region(1, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_a560,
        operations::c_media_sample_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Bits(1)),
                Answer(0x009f_9cb0, &[Sample(3)]),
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
    Diff::new(entry!(0x009f_a6f0, operations::c_media_sample_get_u32_3(Ptr, Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero, Bits(1)]), Region(0, 8)],
                &[
                    Arguments(&[At(0), At(1), At(2)]),
                    Region(1, 8),
                    Region(0, 0x30),
                    Region(2, 8),
                ],
                &[
                    Arguments(&[At(0), At(1), Zero]),
                    Region(1, 8),
                    Region(0, 0x28),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a760, operations::c_media_sample_get_u32_4(Ptr, Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Zero]),
                    Region(0, 5),
                    Set8(Member(0, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1), At(2)]),
                    Region(0, 0x3c),
                    Region(1, 8),
                    Region(2, 8),
                    Set8(Member(0, 4), Bits(0x20)),
                    Set32(Member(0, 0x38), Bits(0x8000_0000)),
                ],
                &[
                    Arguments(&[At(0), At(1), At(2)]),
                    Region(0, 0x3c),
                    Region(1, 8),
                    Region(2, 8),
                    Set8(Member(0, 4), Bits(0x20)),
                    Set32(Member(0, 0x38), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a7a0, operations::c_media_sample_get_u32_5(Ptr, Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero, Zero]), Region(0, 8)],
                &[
                    Arguments(&[At(0), At(1), At(2)]),
                    Region(1, 8),
                    Region(0, 0x3c),
                    Region(2, 4),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a8b0, operations::c_media_sample_get_u32_10(Ptr, i32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(2)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0001)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_009fa910() {
    Diff::new(entry!(0x009f_a910, operations::c_media_sample_update_argument(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x40),
                    Set32(Member(0, 0x3c), Bits(1)),
                    Answer(0x009f_9cb0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x40),
                    Set32(Member(0, 0x3c), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x40),
                    Set32(Member(0, 0x3c), Zero),
                    Answer(0x009f_9cd0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x40),
                    Set32(Member(0, 0x3c), Zero),
                    Answer(0x009f_9cd0, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_ae70,
        operations::release_semaphore_update_release_semaphore(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Bits(1)),
                Answer(0x00fd_f1b4, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_b020, operations::vfw_e_sizenotset_get_u32(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x38), Bits(1)),
                    Set32(Member(0, 0x40), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Set32(Member(0, 0x38), Bits(0x8000_0001)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x48),
                    Set32(Member(0, 0x38), Bits(1)),
                    Set32(Member(0, 0x40), Bits(1)),
                    Set32(Member(0, 0x44), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x38), Bits(1)),
                    Set32(Member(0, 0x40), Bits(1)),
                    Set32(Member(0, 0x44), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_bb30, operations::c_enum_pins_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x009f_9f70, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x009f_9f70, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_bca0, operations::c_enum_media_types_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x009f_a100, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x009f_a100, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_c460, operations::c_media_sample_destruct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x009f_a560, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x009f_a560, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_c580, operations::c_mem_allocator_destruct_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x009f_b1c0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x009f_b1c0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_cee0, operations::construct_3(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0xc),
                    Answer(0x009f_ce60, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(1)]),
                    Region(0, 0xc),
                    Answer(0x009f_ce60, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_cf10, operations::e_pointer_update_e_pointer_2(Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Sample(1), Zero])],
                &[
                    Arguments(&[Sample(0), Sample(1), Bits(0x8000_0000)]),
                    Answer(0x009f_9980, &[Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), At(2)]),
                    Region(2, 4),
                    Answer(0x009f_9980, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_cf60, operations::interlocked_increment_query_interlocked_increment(Ptr) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[At(0)]), Region(0,0xc), Set32(Member(0,8),Bits(2)), Answer(0x00fd_f1c0, &[Sample(1)])], &[Arguments(&[At(0)]), Region(0,0xc), Set32(Member(0,8),Zero), Answer(0x00fd_f1c0, &[Sample(1)])]], false).run().assert_same();
    Diff::new(entry!(0x009f_d1a0, operations::get_u32_2(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[At(0)]), Region(0, 0xc)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_d460, operations::query_return_zero(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .goes_by_address(&[0x00a3_8de0])
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xa4),
                    Set32(Member(0, 0xa0), Bits(1)),
                    Answer(0x00a3_8de0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xa4),
                    Set32(Member(0, 0xa0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_d490, operations::e_pointer_update_e_pointer_3(Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1), Zero])],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x8000_0000)]),
                    Region(0, 0xa4),
                    Answer(0x009f_9980, &[Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Sample(1), Bits(0x8000_0000)]),
                    Answer(0x009f_9980, &[Zero]),
                    Answer(0x009f_a260, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009f_d4e0, operations::e_invalidarg_query_e_invalidarg(Ptr, i32, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(0x8000_0001), Bits(1)])],
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 0x9c),
                Set32(Member(0, 0x98), Zero),
            ],
            &[Arguments(&[Bits(0x3430_0000), Bits(0x4000_0000), Bits(1)])],
            &[Arguments(&[Bits(0x3430_0000), Zero, Zero])],
            &[
                Arguments(&[At(0), Zero, Bits(0x8000_0000)]),
                Region(0, 0x9c),
                Set32(Member(0, 0x98), Bits(1)),
                Answer(0x009f_9d30, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_ddd0, operations::c_async_output_pin_destruct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x009f_d3c0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x009f_d3c0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_deb0, operations::c_async_reader_destruct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x009f_dc10, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x009f_dc10, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_009fe0c0() {
    Diff::new(entry!(0x009f_e0c0, operations::update_set_event(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x84),
                    Set32(Member(0, 0x80), Bits(1)),
                    Answer(0x00fd_f0d0, &[Sample(2)]),
                    Answer(0x00fd_f1c8, &[Sample(4)]),
                    Answer(0x00fd_f07c, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x84),
                    Set32(Member(0, 0x80), Zero),
                    Answer(0x00fd_f0d0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_e3f0, operations::set_event_query_set_event(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x009f_d270, &[Zero])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x70),
                    Answer(0x009f_d270, &[Bits(0x8000_0000)]),
                    Answer(0x00fd_f0d0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_37f0, operations::test_keyboard_device(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Bits(1)),
                    Answer(0x00a2_3820, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_5880, operations::initialize_globals_2()))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011f_3634), Zero),
                    Answer(0x00aa_3e40, &[Zero]),
                    Answer(0x00a2_5de0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011f_3634), Bits(1)),
                    Answer(0x00a2_5de0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011f_3634), Zero),
                    Answer(0x00aa_3e40, &[Bits(1)]),
                    Answer(0x00a2_59b0, &[Sample(2)]),
                    Answer(0x00a2_5de0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_5920, operations::initialize_globals_3() -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011f_3634), Zero),
                    Answer(0x00aa_3e40, &[Zero]),
                ],
                &[Arguments(&[]), Set32(Global(0x011f_3634), Bits(1))],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011f_3634), Zero),
                    Answer(0x00aa_3e40, &[Bits(1)]),
                    Answer(0x00a2_59b0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a5_b660,
        operations::memory_manager_initialize_globals()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011f_42c0), Bits(1)),
                Answer(0x00a5_b470, &[Sample(1)]),
                Answer(0x00aa_4060, &[Sample(2)]),
            ],
            &[Arguments(&[]), Set32(Global(0x011f_42c0), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00a9_82d0, operations::ni_persistent_src_texture_renderer_data_query_argument() -> u32)).with_paths(&[&[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])], &[Arguments(&[]), Answer(0x00aa_13e0, &[Bits(1)]), Answer(0x00a9_81d0, &[Sample(1)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00aa_1010,
        operations::ni_global_constant_entry_construct(Ptr, u32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(2), Zero]),
                Region(0, 0x18),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00aa_10f0, &[Sample(5)]),
                Answer(0x00aa_1070, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0001), Zero]),
                Region(0, 0x18),
                Set32(Member(0, 0x10), Bits(0x4800_0000)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00aa_1070, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 0x18),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Set32(Member(0, 0x14), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 0x18),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00aa_1070, &[Sample(6)]),
                Answer(0x00ec_44d0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00b4_5e30, operations::update_data_checksum(u32, u32, u32) -> i32))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1), Bits(1)])],
                &[
                    Arguments(&[At(0), Sample(1), Bits(1)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(1)]),
                    Region(0, 0x20),
                    Region(3, 4),
                    Set32(Member(0, 0x1c), At(3)),
                    Set32(Member(3, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(1)]),
                    Region(0, 0x20),
                    Region(3, 0x18),
                    Set32(Member(0, 0x1c), At(3)),
                    Set32(Member(3, 0), Bits(0xa)),
                    Set32(Member(3, 0x14), Zero),
                    Answer(0x00b4_9e20, &[Sample(5), Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(1)]),
                    Region(0, 0x20),
                    Region(3, 0x18),
                    Set32(Member(0, 0x1c), At(3)),
                    Set32(Member(3, 0), Bits(0xa)),
                    Set32(Member(3, 0x14), Zero),
                    Answer(0x00b4_9e20, &[Sample(5), Zero]),
                    Answer(0x00b4_5c00, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(1)]),
                    Region(0, 0x20),
                    Region(3, 0x30),
                    Set32(Member(0, 0x1c), At(3)),
                    Set32(Member(3, 0), Bits(0xa)),
                    Set32(Member(3, 0x14), Zero),
                    Set32(Member(3, 0x20), Zero),
                    Answer(0x00b4_9e20, &[Sample(5), Zero]),
                    Answer(0x00b4_5c00, &[Zero]),
                    Answer(0x00ec_44d0, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(1)]),
                    Region(0, 0x20),
                    Region(3, 0x30),
                    Set32(Member(0, 0x1c), At(3)),
                    Set32(Member(3, 0), Bits(0xa)),
                    Set32(Member(3, 0x14), Zero),
                    Set32(Member(3, 0x20), Bits(0x4000_0000)),
                    Answer(0x00b4_9e20, &[Sample(5), Zero]),
                    Answer(0x00b4_5c00, &[Zero]),
                    Answer(0x00ec_44d0, &[Sample(14)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_6880, operations::update_header_checksum(u32) -> i32))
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
                    Region(0, 0x28),
                    Set32(Member(0, 0x1c), Bits(0x0200_0000)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Set32(Member(0, 0x24), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Region(1, 0x24),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Set32(Member(0, 0x24), Bits(0x4000)),
                    Set32(Member(1, 0x18), Bits(0x8000_0080)),
                    Answer(0x00b4_9e20, &[Sample(14)]),
                    Answer(0x00b4_aad0, &[Sample(17)]),
                    Answer(0x00b4_76f0, &[Sample(18)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Region(1, 0x24),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Set32(Member(0, 0x24), Bits(0x4000)),
                    Set32(Member(1, 0x18), Bits(0x80)),
                    Answer(0x00b4_9e20, &[Sample(14)]),
                    Answer(0x00b4_aad0, &[Sample(17)]),
                    Answer(0x00b4_76f0, &[Sample(18)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Region(1, 0x24),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Set32(Member(0, 0x24), Bits(0x4000)),
                    Set32(Member(1, 0x18), Zero),
                    Answer(0x00b4_9e20, &[Sample(14)]),
                    Answer(0x00b4_aad0, &[Sample(17)]),
                    Answer(0x00b4_76f0, &[Sample(18)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Region(1, 0x24),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Set32(Member(0, 0x24), Bits(0x4000)),
                    Set32(Member(1, 0x18), Bits(0xffff_fffe)),
                    Answer(0x00b4_a070, &[Sample(13)]),
                    Answer(0x00b4_aad0, &[Sample(17)]),
                    Answer(0x00b4_76f0, &[Sample(18)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_86f0, operations::create_clone_query_ni_allocate(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x00ba_8630, &[Sample(3)]),
                    Answer(0x00b6_65d0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00aa_13e0, &[Zero]),
                    Answer(0x00b6_65d0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00bc_38c0, operations::volumetric_fog_shader_property_query_ni_allocate() -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
            &[
                Arguments(&[]),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x00bc_37b0, &[Sample(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00bc_3d80, operations::hair_shader_property_destruct(Ptr, u32) -> Ptr))
        .goes_by_address(&[0x00bc_39f0])
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00bc_39f0, &[Sample(2)]),
                    Answer(0x00aa_1460, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00bc_39f0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_52c0, operations::bs_attach_points_create_object() -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x00c6_4de0, &[Sample(1)]),
                    Answer(0x00a5_b950, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[Zero]),
                    Answer(0x00a5_b950, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_5650, operations::bs_attach_points_deleting_dtor(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00c6_4e70, &[Sample(2)]),
                    Answer(0x00aa_1460, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00c6_4e70, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_c5e0, operations::bhk_liquid_action_create() -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x00cb_c550, &[Sample(1)]),
                ],
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00d2c840() {
    Diff::new(entry!(0x00d2_c840, operations::destruct_6(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Answer(0x00d2_c7e0, &[Sample(2)]),
                ],
                &[Arguments(&[Zero, Sample(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3466, operations::fac_node_scalar_deleting_dtor(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00ec_3451, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00ec_3451, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3599, operations::facet_register(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x0126_fb94), Zero),
                    Answer(0x00ec_3437, &[Sample(2)]),
                    Answer(0x0040_1000, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x0126_fb94), Bits(1)),
                    Answer(0x0040_1000, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 8),
                    Set32(Global(0x0126_fb94), Zero),
                    Answer(0x00ec_3437, &[Sample(2)]),
                    Answer(0x0040_1000, &[At(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_008027d0() {
    Diff::new(entry!(0x0080_27d0, operations::construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Answer(0x0080_2b20, &[Sample(2)]),
                Answer(0x0040_1050, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0084_4ff0,
        operations::bs_scrap_array_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0084_54f0, &[Sample(2)]),
            Answer(0x0084_4fa0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_9a30, operations::clear(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Answer(0x00ec_61c0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a650, operations::c_media_sample_get_u32(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x10), Region(1, 4)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_b1c0,
        operations::c_mem_allocator_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x10),
            Answer(0x009f_af50, &[Sample(3)]),
            Answer(0x009f_b170, &[Sample(4)]),
            Answer(0x009f_abb0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_cb50, operations::c_media_sample_construct(Ptr, u32, Ptr, u32, u32, u32) -> Ptr)).family(&DISPATCH).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(0,0x48)]], false).run().assert_same();
    Diff::new(
        entry!(0x009f_cc20, operations::c_mem_allocator_construct(Ptr, Ptr, Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x64),
            Answer(0x009f_cb90, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_d120, operations::construct_4(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x18)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_d3c0,
        operations::c_async_output_pin_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x1c),
            Answer(0x009f_a1f0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_d450, operations::clear_2(Ptr, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xa4),
                Answer(0x009f_a350, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_d480, operations::clear_3(Ptr) -> u32))
        .family(&DISPATCH)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xa4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_dc10,
        operations::c_async_reader_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x14),
            Answer(0x009f_9c60, &[Sample(4)]),
            Answer(0x009f_d3c0, &[Sample(5)]),
            Answer(0x009f_e870, &[Sample(6)]),
            Answer(0x00fd_f058, &[Sample(7)]),
            Answer(0x009f_b550, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_dd70, operations::c_async_output_pin_construct(Ptr, u32, Ptr, Ptr, Ptr) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Region(0,0xa8), Answer(0x009f_c890, &[Sample(5)])]], false).run().assert_same();
    Diff::new(
        entry!(0x009f_ddf0, operations::c_async_reader_construct(Ptr, Ptr, Ptr, Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Region(0, 0x14),
            Answer(0x009f_c5a0, &[Sample(5)]),
            Answer(0x00fd_f054, &[Sample(9)]),
            Answer(0x009f_e1d0, &[Sample(10)]),
            Answer(0x009f_dd70, &[Sample(11)]),
            Answer(0x009f_9c70, &[Sample(12)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_e1d0, operations::construct_5(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x84),
                Answer(0x00fd_f054, &[Sample(2), Sample(4)]),
                Answer(0x009f_d120, &[Sample(6), Sample(7)]),
                Answer(0x009f_cfc0, &[Sample(8), Sample(9), Sample(12), Sample(13)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_4d10, operations::attach_point_pair_ctor(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 8),
                Set32(Global(0x0109_b220), Sample(3)),
                Answer(0x00c6_4da0, &[Sample(6)]),
                Answer(0x00c6_4dc0, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00c64de0() {
    Diff::new(entry!(0x00c6_4de0, operations::bs_attach_points_ctor(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x0120_43ec), Sample(1)),
                Answer(0x00a7_b440, &[Sample(2)]),
                Answer(0x00c6_5760, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_009f9c20() {
    Diff::new(entry!(
        0x009f_9c20,
        operations::co_task_mem_free_update_co_task_mem_free(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x48),
                Set32(Member(0, 0x40), Bits(1)),
                Set32(Member(0, 0x3c), Zero),
                Answer(0x00fd_f45c, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x3c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x44),
                Region(4, 4),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x3c), At(4)),
                Slot(4, 8, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_9db0, operations::c_async_reader_get_u32(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x1c),
                    Set32(Member(0, 0x18), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x1c),
                    Region(2, 4),
                    Set32(Member(0, 0x18), At(2)),
                    Slot(2, 0xc, &[Bits(0x8000_0000)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x28),
                    Region(2, 4),
                    Region(1, 8),
                    Set32(Member(0, 0x18), At(2)),
                    Slot(2, 0xc, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_9df0, operations::e_pointer_update_e_pointer(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x38),
                    Region(1, 0x104),
                    Set32(Member(0, 0x30), Bits(1)),
                    Set32(Member(0, 0x34), Zero),
                    Answer(0x009f_cff0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x38),
                    Region(1, 0x104),
                    Set32(Member(0, 0x30), Zero),
                    Set32(Member(0, 0x34), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x38),
                    Region(1, 0x104),
                    Region(5, 4),
                    Set32(Member(0, 0x30), Zero),
                    Set32(Member(0, 0x34), At(5)),
                    Slot(5, 4, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a060, operations::interlocked_decrement_query_interlocked_decrement(Ptr) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Zero]), Answer(0x00fd_f1c4, &[Zero])], &[Arguments(&[Zero]), Answer(0x00fd_f1c4, &[Bits(0x8000_0000)])], &[Arguments(&[At(0)]), Region(0,4), Answer(0x00fd_f1c4, &[Zero]), Slot(0,0x1c, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x009f_a0d0, operations::c_enum_pins_get_u32(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 4),
                Set32(Member(0, 0xc), At(1)),
                Slot(1, 0x14, &[Sample(2)]),
                Slot(1, 0x18, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a1a0, operations::interlocked_decrement_query_interlocked_decrement_2(Ptr) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Zero]), Answer(0x00fd_f1c4, &[Zero])], &[Arguments(&[Zero]), Answer(0x00fd_f1c4, &[Bits(0x8000_0000)])], &[Arguments(&[At(0)]), Region(0,4), Answer(0x00fd_f1c4, &[Zero]), Slot(0,0x1c, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x009f_a1d0, operations::c_enum_media_types_get_u32(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(Member(0, 8), At(1)),
                Slot(1, 0x10, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a380, operations::get_u32(Ptr) -> u32))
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
                    Set32(Member(0, 0x18), Bits(0x8000_0000)),
                    Slot(0, 0x2c, &[Bits(0x8000_0000)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Region(1, 4),
                    Set32(Member(0, 0x18), At(1)),
                    Slot(0, 0x2c, &[Zero]),
                    Slot(1, 8, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a3c0, operations::e_pointer_get_e_pointer_2(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 4),
                    Region(2, 4),
                    Set32(Member(0, 0xc), At(2)),
                    Slot(2, 4, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_abb0,
        operations::c_mem_allocator_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x5c),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x58), Zero),
                Answer(0x00fd_f07c, &[Sample(2)]),
                Answer(0x00fd_f058, &[Sample(5)]),
                Answer(0x009f_ce80, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x5c),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x58), Zero),
                Answer(0x00fd_f058, &[Sample(5)]),
                Answer(0x009f_ce80, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x5c),
                Region(3, 4),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x58), At(3)),
                Slot(3, 8, &[Sample(4)]),
                Answer(0x00fd_f058, &[Sample(5)]),
                Answer(0x009f_ce80, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_b550, operations::destruct_5(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Region(3, 4),
                    Set32(Member(0, 0x18), At(3)),
                    Answer(0x0040_1030, &[Sample(2)]),
                    Slot(3, 8, &[Sample(4)]),
                    Answer(0x009f_ce80, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Set32(Member(0, 0x18), Zero),
                    Answer(0x0040_1030, &[Sample(2)]),
                    Answer(0x009f_ce80, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_bc50, operations::c_enum_pins_get_u32_2(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x14),
                    Region(2, 4),
                    Set32(Member(0, 0xc), At(2)),
                    Set32(Member(0, 0x10), Zero),
                    Slot(2, 0x14, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x14),
                    Region(2, 4),
                    Set32(Member(0, 0xc), At(2)),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 8), Zero),
                    Slot(2, 0x14, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(3)]),
                    Region(0, 0x14),
                    Region(2, 4),
                    Set32(Member(0, 0xc), At(2)),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 8), Bits(2)),
                    Slot(2, 0x14, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_cf80, operations::interlocked_decrement_update_interlocked_decrement(Ptr) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[At(0)]), Region(0,0xc), Set32(Member(0,8),Zero), Answer(0x00fd_f1c4, &[Zero]), Slot(0,0xc, &[Sample(3)])], &[Arguments(&[At(0)]), Region(0,0xc), Set32(Member(0,8),Zero), Answer(0x00fd_f1c4, &[Bits(0x8000_0000)])], &[Arguments(&[At(0)]), Region(0,0xc), Set32(Member(0,8),Bits(0xffff_fffd)), Answer(0x00fd_f1c4, &[Bits(0x8000_0000)])]], false).run().assert_same();
    Diff::new(entry!(0x009f_d3a0, operations::get_u32_3(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Region(2, 4),
                Set32(Member(0, 0x18), At(2)),
                Slot(2, 0x10, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_d3f0, operations::get_u32_4(Ptr, Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Region(3, 4),
                Set32(Member(0, 0xc), At(3)),
                Slot(3, 0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_d410, operations::get_u32_5(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(Member(0, 0xc), At(1)),
                Slot(1, 4, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_009fd430() {
    Diff::new(entry!(0x009f_d430, operations::get_u32_6(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(Member(0, 0xc), At(1)),
                Slot(1, 8, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_dbf0, operations::get_u32_7(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x90),
                Region(3, 4),
                Set32(Member(0, 0x8c), At(3)),
                Slot(3, 0x24, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_dcb0, operations::get_slot(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Slot(0, 0x18, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Slot(0, 0x18, &[Bits(0x8000_0001)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_009f9c60() {
    Diff::new(entry!(0x009f_9c60, operations::destruct_3(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x009f_9c20, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_9c70, operations::construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x009f_9a30, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_9d10, operations::query(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x009f_9c80, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_9d30, operations::query_2(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x009f_9d10, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a040, operations::c_enum_pins_query_interlocked_increment(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00fd_f1c0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a090, operations::c_enum_pins_query_argument(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x009f_a0d0, &[Sample(1)]),
                Answer(0x009f_d140, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009f_a180, operations::c_enum_media_types_query_interlocked_increment(Ptr) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x00fd_f1c0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_a1f0, operations::destruct_4(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Answer(0x0040_1030, &[Sample(2)]),
                Answer(0x009f_9c60, &[Sample(3)]),
                Answer(0x009f_ce80, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009f_a5d0, operations::c_media_sample_query_interlocked_increment(Ptr) -> u32),
    )
    .family(&DISPATCH)
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x00fd_f1c0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_a670, operations::c_media_sample_get_u32_2(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x18)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a7e0, operations::c_media_sample_get_u32_6(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 5)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a820, operations::c_media_sample_get_u32_7(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 5)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a860, operations::c_media_sample_get_u32_8(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 5)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a8a0, operations::c_media_sample_get_u32_9(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_c450, operations::query_wide_string_duplicate(Ptr, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Answer(0x009f_d0a0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_d390, operations::query_3(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x009f_d200, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_009fdb60() {
    Diff::new(entry!(0x009f_db60, operations::query_argument_2(Ptr, u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0xa8),
                Answer(0x009f_e100, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_db90, operations::query_argument_3(Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xa8),
                Answer(0x009f_e090, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_dbb0, operations::query_argument_4(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xa8),
                Answer(0x009f_e690, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_dbd0, operations::query_argument_5(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xa8),
                Answer(0x009f_e2a0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_dce0, operations::query_argument_6(Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x009f_d3f0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009f_dcf0, operations::c_async_output_pin_query_argument(Ptr, Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x009f_d3f0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_dd00, operations::c_async_output_pin_query_argument_2(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x009f_dbd0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_dd10, operations::query_argument_7(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x009f_d430, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_dd20, operations::c_async_output_pin_query_argument_3(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x009f_d430, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_dd30, operations::c_async_output_pin_query_argument_4(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x009f_dbb0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_dd40, operations::query_argument_8(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x009f_d410, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_dd60, operations::c_async_output_pin_query_argument_5(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x009f_d410, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_e560, operations::create_thread_query(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x009f_e500, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_6220, operations::query_4(u32) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00a2_6240, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00af_e7b0, operations::resolve_archive_name_with_all_flags(u32, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x00af_e7d0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00b4_3fe0, operations::initialize_inflate_stream(u32, u32, u32) -> i32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00b4_3e70, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00b46360() {
    Diff::new(entry!(0x00b4_6360, operations::query_argument_3_2(u32, i32, u32, i32) -> i32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x00b4_6390, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_de80, operations::query_5(u32, u32, u32, u32) -> i32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x00b4_ddb0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d5_a4c0,
        operations::invoke(Ptr, Ptr, u32, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x00d5_a410, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00ec_3b35, operations::destruct_7()))
        .goes_by_address(&[0x00ec_3b4f])
        .with_paths(
            &[&[Arguments(&[]), Answer(0x00ec_3b4f, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3d69, operations::catch_guard_handler(Ptr, Ptr, Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(1, 0x18),
                Answer(0x00ec_408c, &[Sample(5)]),
                Answer(0x00ec_eeb8, &[Sample(9)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_8244, operations::mbscmp(Ptr, Ptr) -> i32))
        .goes_by_address(&[0x00ec_811d])
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_811d, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_858a, operations::mbsicmp(Ptr, Ptr) -> i32))
        .goes_by_address(&[0x00ec_8364])
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_8364, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_63a9, operations::mbsnbicoll(Ptr, Ptr, u32) -> i32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00ee_62bb, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6d2c, operations::mbschr(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ee_6c70, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}
