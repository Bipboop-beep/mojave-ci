use super::*;
use engine_typed::dispatch::{components, DISPATCH};

#[test]
fn writes_from_00800d10() {
    Diff::new(entry!(0x0080_0d10, components::initialize_offset(Ptr, u32)))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x258),
                Set32(Member(0, 0x240), Bits(4)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a4e0, components::c_async_output_pin_update_argument(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00fd_f100, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_ded0, components::vfw_e_timeout_get_u32(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8), Sample(9)]), Region(0,0x28)]], false).run().assert_same();
    Diff::new(entry!(
        0x00a2_4f60,
        components::initialize_shift(Ptr, i32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(0x10), Sample(2)]),
            Region(0, 0x1bf9),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b4_7250,
        components::initialize_shift_2(u32, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x18),
            Region(2, 0x12),
            Set32(Member(0, 8), At(2)),
            Set32(Member(0, 0x14), Bits(0x10)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00f4_b250, components::initialize_globals()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 4),
                Set32(Global(0x011c_9f6c), Sample(2)),
                Answer(0x0043_d4d0, &[At(0)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_8060, components::initialize_globals_record()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011f_7184), Sample(0)),
                Set32(Global(0x011f_7188), Sample(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_80d0,
        components::initialize_globals_record_2()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011f_718c), Sample(0)),
            Set32(Global(0x011f_7190), Sample(1)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00fb_8140,
        components::initialize_globals_record_3()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011f_7194), Sample(0)),
            Set32(Global(0x011f_7198), Sample(1)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00fb_81b0, components::initialize_globals_3()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011f_719c), Sample(0)),
                Set32(Global(0x011f_71a0), Sample(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_8230,
        components::initialize_globals_record_4()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011f_7250), Sample(0)),
            Set32(Global(0x011f_7254), Sample(1)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00fb_82a0,
        components::initialize_globals_record_5()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011f_7258), Sample(0)),
            Set32(Global(0x011f_725c), Sample(1)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00fb_8310,
        components::initialize_globals_record_6()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011f_7260), Sample(0)),
            Set32(Global(0x011f_7264), Sample(1)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00fb_8380, components::initialize_globals_4()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011f_7268), Sample(0)),
                Set32(Global(0x011f_726c), Sample(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_8400,
        components::initialize_globals_record_7()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011f_727c), Sample(0)),
            Set32(Global(0x011f_7280), Sample(1)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00fb_8470,
        components::initialize_globals_record_8()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011f_7284), Sample(0)),
            Set32(Global(0x011f_7288), Sample(1)),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00fb84e0() {
    Diff::new(entry!(
        0x00fb_84e0,
        components::initialize_globals_record_9()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011f_728c), Sample(0)),
            Set32(Global(0x011f_7290), Sample(1)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00fb_8550, components::initialize_globals_5()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011f_7294), Sample(0)),
                Set32(Global(0x011f_7298), Sample(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cb40, components::initialize_globals_6()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0126_782c), Sample(1)),
                Answer(0x00b0_0e40, &[Sample(0)]),
                Answer(0x00ec_658f, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cb70, components::initialize_globals_7()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0126_7b0c), Sample(1)),
                Answer(0x00b0_0e40, &[Sample(0)]),
                Answer(0x00ec_658f, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d4e0, components::initialize_globals_8()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011b_02f4), Sample(1)),
                Set32(Global(0x011b_02f8), Sample(2)),
                Set32(Global(0x011b_02f0), Sample(4)),
                Answer(0x00aa_1070, &[Sample(0)]),
                Answer(0x00ec_61c0, &[Sample(3)]),
                Answer(0x00ec_658f, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d520, components::initialize_globals_9()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011b_0304), Sample(1)),
                Set32(Global(0x011b_0308), Sample(2)),
                Set32(Global(0x011b_0300), Sample(4)),
                Answer(0x00aa_1070, &[Sample(0)]),
                Answer(0x00ec_61c0, &[Sample(3)]),
                Answer(0x00ec_658f, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d610, components::hk_memory_router_destruct()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0126_8108), Sample(1)),
                Answer(0x00fd_f048, &[Sample(0)]),
                Answer(0x00ec_658f, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_d8c0, components::tls_alloc_destruct()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0126_81d8), Sample(1)),
                Answer(0x00fd_f048, &[Sample(0)]),
                Answer(0x00ec_658f, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_dd80,
        components::hk_monitor_stream_destruct()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_835c), Sample(1)),
            Answer(0x00fd_f048, &[Sample(0)]),
            Answer(0x00ec_658f, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00fb_dff0, components::initialize_globals_10()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011b_2194), Sample(1)),
                Set32(Global(0x011b_2198), Sample(2)),
                Set32(Global(0x011b_2190), Sample(4)),
                Answer(0x00aa_1070, &[Sample(0)]),
                Answer(0x00ec_61c0, &[Sample(3)]),
                Answer(0x00ec_658f, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_e810,
        components::hk_worker_thread_func_destruct()
    ))
    .family(&DISPATCH)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_87c8), Sample(1)),
            Answer(0x00fd_f048, &[Sample(0)]),
            Answer(0x00ec_658f, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_008019d0() {
    Diff::new(entry!(0x0080_19d0, components::update_switch(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(8, 4),
                Region(11, 4),
                Set32(Global(0x0120_07fc), Sample(13)),
                Answer(0x004e_3270, &[Sample(1), Sample(4), Sample(7), Sample(10)]),
                Answer(0x004e_bbc0, &[Sample(2), Sample(5), At(8), At(11)]),
                Answer(0x004f_15a0, &[Sample(3), Sample(6)]),
                Slot(8, 0x14, &[Sample(9)]),
                Slot(11, 0x14, &[Sample(12)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_b5d0, components::update_argument(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x30),
                    Region(1, 4),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Slot(1, 4, &[Sample(4)]),
                    Answer(0x00fd_f100, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x30),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Answer(0x00fd_f100, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x30),
                    Region(5, 4),
                    Set32(Member(0, 0xc), At(5)),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Slot(5, 8, &[Sample(6)]),
                    Answer(0x00fd_f100, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_b650, components::c_async_reader_update_e_pointer(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x30),
                    Region(4, 4),
                    Region(1, 4),
                    Set32(Member(0, 0xc), At(4)),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Slot(4, 4, &[Sample(5)]),
                    Answer(0x00fd_f100, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x30),
                    Region(1, 4),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Answer(0x00fd_f100, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_e1a0, components::e_pointer_get_e_pointer(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(2, 4),
                    Region(1, 4),
                    Set32(Member(0, 0x18), At(2)),
                    Slot(2, 0x10, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a8_5580,
        components::ni_skin_instance_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(4, 4),
                Set32(Global(0x011f_4748), At(4)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_10f0, &[Sample(3)]),
                Slot(4, 0x104, &[Sample(5)]),
                Answer(0x00fd_f1c4, &[Bits(1), Bits(1)]),
                Answer(0x00a5_d3d0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011f_4748), Zero),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_10f0, &[Sample(3)]),
                Answer(0x00fd_f1c4, &[Bits(1), Bits(1)]),
                Answer(0x00a5_d3d0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011f_4748), Zero),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_10f0, &[Sample(3)]),
                Answer(0x00fd_f1c4, &[Bits(1)]),
                Answer(0x00a5_d3d0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(6, 4),
                Set32(Global(0x011f_4748), Zero),
                Set32(Member(0, 0xc), At(6)),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00aa_10f0, &[Sample(3)]),
                Answer(0x00fd_f1c4, &[Zero, Bits(1)]),
                Slot(6, 4, &[Sample(8)]),
                Answer(0x00a5_d3d0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(6, 4),
                Set32(Global(0x011f_4748), Zero),
                Set32(Member(0, 0xc), At(6)),
                Set32(Member(0, 8), Zero),
                Answer(0x00aa_10f0, &[Sample(3)]),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(6, 4, &[Sample(8)]),
                Answer(0x00a5_d3d0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(6, 4),
                Region(9, 4),
                Set32(Global(0x011f_4748), Zero),
                Set32(Member(0, 0xc), At(6)),
                Set32(Member(0, 8), At(9)),
                Answer(0x00aa_10f0, &[Sample(3)]),
                Answer(0x00fd_f1c4, &[Zero, Zero]),
                Slot(6, 4, &[Sample(8)]),
                Slot(9, 4, &[Sample(11)]),
                Answer(0x00a5_d3d0, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00af_e7d0, components::compile_vertex_shader_hlsl_query_argument(u32, u32, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Region(4,4), Answer(0x00ec_61c0, &[Sample(3)]), Answer(0x00af_6160, &[At(4)]), Slot(4,0x18, &[Sample(5)]), Answer(0x00b0_1b60, &[Sample(6)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x00ec_61c0, &[Sample(3)]), Answer(0x00af_6160, &[Zero]), Answer(0x00b0_1b60, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(0x00d5_49d0, components::hk_array_destruct(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x1c),
                    Region(2, 4),
                    Region(7, 0x14),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(7, 0x10), Zero),
                    Set32(Member(0, 0xc), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7)]),
                    Slot(2, 0x10, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x1c),
                    Region(7, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x18), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), Zero),
                    Set32(Member(0, 0xc), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x1c),
                    Region(7, 0x14),
                    Region(8, 4),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x18), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), At(8)),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x00c8_5750, &[At(1), At(7)]),
                    Slot(8, 0x10, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e6_8830,
        components::ni_dx9_source_texture_data_destruct(Ptr)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x78),
                Set32(Member(0, 0x74), Bits(1)),
                Answer(0x00fd_f1c4, &[Bits(1)]),
                Answer(0x00e8_a2b0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x78),
                Set32(Member(0, 0x74), Zero),
                Answer(0x00e8_a2b0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x78),
                Region(2, 4),
                Set32(Member(0, 0x74), At(2)),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(2, 4, &[Sample(4)]),
                Answer(0x00e8_a2b0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e6_8ea0, components::ni_dx9_source_texture_data_destruct_2(Ptr, u32) -> Ptr),
    )
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x78),
                Set32(Member(0, 0x74), Bits(1)),
                Answer(0x00fd_f1c4, &[Bits(1)]),
                Answer(0x00e8_a2b0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x78),
                Set32(Member(0, 0x74), Zero),
                Answer(0x00e8_a2b0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x78),
                Region(3, 4),
                Set32(Member(0, 0x74), At(3)),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(3, 4, &[Sample(5)]),
                Answer(0x00e8_a2b0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x78),
                Set32(Member(0, 0x74), Bits(0x3433_0000)),
                Answer(0x00fd_f1c4, &[Bits(0x8000_0000)]),
                Answer(0x00e8_a2b0, &[Sample(6)]),
                Answer(0x00aa_1460, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e8_05b0, components::get_global_object(u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7)]), Region(8,4), Set32(Global(0x0126_f74c),At(8)), Slot(8,8, &[Sample(9)])]], false).run().assert_same();
    Diff::new(entry!(0x00ec_3451, components::fac_node_dtor(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(2, 4),
                    Answer(0x00ac_b770, &[At(2)]),
                    Slot(2, 0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Answer(0x00ac_b770, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ec_3487, components::delete_global_locale(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x00ac_b770, &[Zero]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Set32(Member(0, 0), Bits(0x8000_0000)),
                    Answer(0x00ac_b770, &[At(2)]),
                    Slot(2, 0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_33f0, components::initialize_globals_2()))
        .goes_by_address(&[0x0044_f570])
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(4, 4),
                Set32(Global(0x011f_3368), Sample(0)),
                Set32(Global(0x011f_3370), Sample(1)),
                Set32(Global(0x011f_336c), Sample(2)),
                Set32(Global(0x011f_96a0), At(4)),
                Answer(0x0044_f570, &[Sample(3)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00ec_658f, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00864050() {
    Diff::new(entry!(0x0086_4050, components::destruct(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0086_3d60, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0086_3d60, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_4080, components::destruct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0085_7350, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0085_7350, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_40b0, components::destruct_3(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0086_3f00, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0086_3f00, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_9c80, components::e_outofmemory_query_e_outofmemory(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(1)]),
                    Answer(0x009f_9c20, &[Sample(2)]),
                    Answer(0x009f_9bb0, &[Zero]),
                ],
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[Zero, Bits(1)]),
                    Answer(0x009f_9c20, &[Sample(2)]),
                    Answer(0x009f_9bb0, &[Bits(0x8000_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009f_9cd0, components::co_task_mem_alloc_query_co_task_mem_alloc(Ptr) -> Ptr),
    )
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x00fd_f460, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x00fd_f460, &[Bits(1)]),
                Answer(0x009f_9bb0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x00fd_f460, &[Bits(1)]),
                Answer(0x009f_9bb0, &[Bits(0x8000_0000)]),
                Answer(0x00fd_f45c, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_a260, components::query_interface_id(Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Zero, Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Zero, Zero]),
                    Answer(0x009f_cf10, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Bits(1), Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Zero, Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Zero, Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Bits(1), Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Zero, Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a800, components::c_media_sample_get(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 8)],
                &[Arguments(&[At(0), Zero]), Region(0, 8)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a840, components::c_media_sample_get_u32(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 8)],
                &[Arguments(&[At(0), Zero]), Region(0, 8)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a880, components::c_media_sample_get_u32_2(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 8)],
                &[Arguments(&[At(0), Zero]), Region(0, 8)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_a8d0, components::c_media_sample_update_argument(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 5),
                    Region(1, 4),
                    Set8(Member(0, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x40),
                    Region(1, 4),
                    Set8(Member(0, 4), Bits(8)),
                    Answer(0x009f_9cd0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x40),
                    Region(1, 4),
                    Set8(Member(0, 4), Bits(8)),
                    Answer(0x009f_9cd0, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009f_ac30, components::c_mem_allocator_query_interface_id(Ptr, Ptr, Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2)]),
                Answer(0x009f_9980, &[Bits(1)]),
                Answer(0x009f_ceb0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Zero, Sample(1), Sample(2)]),
                Answer(0x009f_9980, &[Zero, Zero]),
                Answer(0x009f_cf10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x60),
                Set32(Member(0, 0x5c), Zero),
                Answer(0x009f_9980, &[Zero, Bits(0x8000_0000)]),
                Answer(0x009f_cf10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x60),
                Set32(Member(0, 0x5c), Bits(1)),
                Answer(0x009f_9980, &[Zero, Bits(0x8000_0000)]),
                Answer(0x009f_ceb0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_b480, components::query_interface_id_2(Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Zero, Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Zero, Zero, Zero, Zero]),
                    Answer(0x009f_cf10, &[Sample(15)]),
                ],
                &[
                    Arguments(&[Bits(1), Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Zero, Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Zero, Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[Bits(1), Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Zero, Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Zero, Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Zero, Zero, Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(11)]),
                ],
                &[
                    Arguments(&[Bits(1), Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Zero, Zero, Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[Zero, Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Zero, Zero, Zero, Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(14)]),
                ],
                &[
                    Arguments(&[Bits(1), Sample(1), Sample(2)]),
                    Answer(0x009f_9980, &[Zero, Zero, Zero, Bits(1)]),
                    Answer(0x009f_ceb0, &[Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_c300, components::vfw_e_not_stopped_query_argument(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Region(3, 0x18),
                    Set32(Member(0, 0x1c), At(3)),
                    Set32(Member(3, 0x14), Bits(1)),
                    Answer(0x00fd_f05c, &[Sample(2)]),
                    Answer(0x00fd_f100, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Region(3, 0x18),
                    Set32(Member(0, 0x1c), At(3)),
                    Set32(Member(3, 0x14), Zero),
                    Answer(0x00fd_f05c, &[Sample(2)]),
                    Answer(0x009f_a380, &[Sample(6)]),
                    Answer(0x00fd_f100, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_c390, components::c_async_output_pin_query_e_pointer(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Answer(0x009f_9a30, &[Sample(7)]),
                    Answer(0x00fd_f100, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x00fd_f05c, &[Sample(3)]),
                    Answer(0x009f_9bb0, &[Sample(5)]),
                    Answer(0x00fd_f100, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_cab0, components::e_pointer_update_operator_new(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x009f_c780, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0040_1000, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0040_1000, &[Bits(0x2000_0000)]),
                    Answer(0x009f_c780, &[Bits(0x4000_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_cdc0, components::e_pointer_update_operator_new_2(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x009f_c600, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0040_1000, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0040_1000, &[Bits(0x2000_0000)]),
                    Answer(0x009f_c600, &[Bits(0x4000_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_009fd200() {
    Diff::new(entry!(0x009f_d200, components::update_operator_delete(Ptr, Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(0, 0x18),
                    Region(3, 4),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(1, 4), At(3)),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0xc), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(2, 8),
                    Region(3, 4),
                    Region(0, 0x18),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(1, 4), At(3)),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0xc), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(2, 8),
                    Region(0, 0x18),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(1, 4), Zero),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0xc), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(2, 8),
                    Region(0, 0x14),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(1, 4), Zero),
                    Set32(Member(0, 0x10), Bits(0x3400_0000)),
                    Set32(Member(0, 0xc), Bits(0x3000_0001)),
                    Answer(0x0040_1030, &[Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_e2a0, components::clear(Ptr) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x70),
                    Set32(Member(0, 0x58), Bits(1)),
                    Answer(0x00fd_f05c, &[Sample(1)]),
                    Answer(0x00fd_f0d0, &[Sample(5)]),
                    Answer(0x00fd_f100, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x70),
                    Set32(Member(0, 0x58), Bits(0x8000_0001)),
                    Answer(0x00fd_f05c, &[Sample(1)]),
                    Answer(0x00fd_f1cc, &[Sample(6)]),
                    Answer(0x00fd_f100, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_e2f0, components::query_reset_event(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x6c),
                    Set32(Member(0, 0x40), Zero),
                    Answer(0x00fd_f05c, &[Sample(1)]),
                    Answer(0x009f_d390, &[Sample(2)]),
                    Answer(0x00fd_f1cc, &[Sample(5)]),
                    Answer(0x00fd_f100, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(1)),
                    Answer(0x00fd_f05c, &[Sample(1)]),
                    Answer(0x009f_d390, &[Sample(2)]),
                    Answer(0x00fd_f100, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_e370, components::query_reset_event_2(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x70),
                    Set32(Member(0, 0x58), Zero),
                    Set32(Member(0, 0x34), Zero),
                    Answer(0x00fd_f05c, &[Sample(1)]),
                    Answer(0x009f_d390, &[Sample(2)]),
                    Answer(0x00fd_f1cc, &[Sample(7)]),
                    Answer(0x00fd_f100, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Set32(Member(0, 0x58), Bits(1)),
                    Answer(0x00fd_f05c, &[Sample(1)]),
                    Answer(0x009f_d390, &[Sample(2)]),
                    Answer(0x00fd_f100, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x78),
                    Set32(Member(0, 0x58), Zero),
                    Set32(Member(0, 0x34), Bits(1)),
                    Set32(Member(0, 0x74), Zero),
                    Answer(0x00fd_f05c, &[Sample(1)]),
                    Answer(0x009f_d390, &[Sample(2)]),
                    Answer(0x00fd_f100, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_3650, components::get_stride(Ptr, i32) -> i32))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x3f8f_01c4)]),
                    Region(0, 0x56c),
                    Set32(Member(0, 0x568), Bits(0x200)),
                ],
                &[
                    Arguments(&[At(0), Bits(0x3f8f_01c4)]),
                    Region(0, 0x56c),
                    Set32(Member(0, 0x568), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_5c20, components::update_offset(u32, u32)))
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)]), Answer(0x00a2_6010, &[Zero])],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x6c),
                    Set32(Member(0, 0x50), Bits(2)),
                    Answer(0x00a2_6010, &[Bits(0x10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_5c80, components::invoke_offset(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x6c),
                    Set32(Member(0, 0x68), Bits(0x10)),
                    Set8(Member(0, 0x10), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x6c),
                    Set32(Member(0, 0x68), Bits(0x10)),
                    Set8(Member(0, 0x10), Bits(1)),
                    Set8(Member(0, 4), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x6c),
                    Set32(Member(0, 0x68), Bits(0x10)),
                    Set8(Member(0, 0x10), Bits(1)),
                    Set8(Member(0, 4), Bits(1)),
                    Answer(0x00a2_6010, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x88),
                    Set32(Member(0, 0x68), Bits(0x10)),
                    Set8(Member(0, 0x10), Bits(1)),
                    Set8(Member(0, 4), Bits(1)),
                    Set32(Global(0x011f_63a8), Sample(5)),
                    Set8(Member(0, 0x87), Zero),
                    Set32(Global(0x011f_363c), Sample(7)),
                    Answer(0x00a2_6010, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x88),
                    Set32(Member(0, 0x68), Bits(0x10)),
                    Set8(Member(0, 0x10), Bits(1)),
                    Set8(Member(0, 4), Bits(1)),
                    Set32(Global(0x011f_63a8), Sample(5)),
                    Set8(Member(0, 0x87), Bits(1)),
                    Answer(0x00a2_6010, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_72a0, components::update_memcpy(u32)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Region(1, 0x18),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(1, 0x14), Bits(1)),
                    Set32(Member(0, 0x10), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Region(1, 0x18),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(1, 0x14), Bits(1)),
                    Set32(Member(0, 0x10), Bits(0x1000_0000)),
                    Answer(0x00ec_44d0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Region(1, 0x18),
                    Set32(Member(0, 0x1c), At(1)),
                    Set32(Member(1, 0x14), Bits(0x8000_0003)),
                    Set32(Member(0, 0x10), Bits(0x8000_0000)),
                    Answer(0x00ec_44d0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00b4_9020, components::query_malloc(u32, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1), Sample(1), Sample(2)]),
                    Answer(0x00ec_d1c7, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Zero, Sample(1), Sample(2)]),
                    Answer(0x00ec_d1c7, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_4a80, components::destruct_4(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00c0_48b0, &[Sample(2)]),
                    Answer(0x00aa_4060, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00c0_48b0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_5160, components::destruct_5(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00c0_4da0, &[Sample(2)]),
                    Answer(0x00aa_4060, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00c0_4da0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_54a0, components::destruct_6(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00c0_5250, &[Sample(2)]),
                    Answer(0x00aa_4060, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00c0_5250, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_5760, components::destruct_7(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00c0_56a0, &[Sample(2)]),
                    Answer(0x00aa_4060, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00c0_56a0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_56b0, components::attach_point_pair_dtor(Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Set32(Global(0x0109_b220), Zero),
                    Set32(Member(0, 0), Zero),
                    Answer(0x00fd_f1c4, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                    Set32(Global(0x0109_b220), Zero),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                    Set32(Global(0x0109_b220), Zero),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x00fd_f1c4, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_c4e0,
        components::update_referenced_object_add_reference(Ptr, Ptr, u32)
    ))
    .family(&DISPATCH)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(4)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x00c9_0510, &[Sample(3)]),
                Answer(0x00c9_05b0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(4)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00c9_0510, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e6_8760, components::test_pointer_assign(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x14),
                    Region(0, 0x84),
                    Set32(Member(1, 0x10), Zero),
                    Set32(Member(0, 0x80), Bits(1)),
                    Set32(Member(0, 0x74), Zero),
                    Answer(0x00a5_f860, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x14),
                    Region(0, 0x84),
                    Set32(Member(1, 0x10), Bits(1)),
                    Set32(Member(0, 0x80), Bits(1)),
                    Set32(Member(0, 0x74), Zero),
                    Answer(0x00a5_f860, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x14),
                    Region(0, 0x84),
                    Set32(Member(1, 0x10), Bits(1)),
                    Set32(Member(0, 0x80), Bits(0x41)),
                    Set32(Member(0, 0x74), Bits(0x3431_0000)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00e805f0() {
    Diff::new(entry!(0x00e8_05f0, components::ni_d3_d_render_state_group_query_restore_render_states(u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&DISPATCH).goes_by_address(&[0x00e7_ef40]).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7)]), Region(0,0x30), Set32(Member(0,0x2c),Bits(1)), Answer(0x00e7_ef40, &[Sample(9)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7)]), Region(0,0x30), Set32(Member(0,0x2c),Zero)]], false).run().assert_same();
    Diff::new(entry!(0x00ec_3740, components::locinfo_ctor(Ptr, Ptr)))
        .family(&DISPATCH)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x1c),
                    Set32(Member(1, 0x18), Bits(0x20)),
                    Set32(Member(1, 4), Zero),
                    Answer(0x00ed_036e, &[Zero]),
                    Answer(0x0044_a640, &[Sample(5), Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x1c),
                    Set32(Member(1, 0x18), Zero),
                    Answer(0x00ed_036e, &[Zero, Zero]),
                    Answer(0x0044_a640, &[Sample(5), Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x1c),
                    Set32(Member(1, 0x18), Zero),
                    Answer(0x00ed_036e, &[Bits(1), Zero]),
                    Answer(0x0044_a640, &[Sample(5), Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x1c),
                    Set32(Member(1, 0x18), Zero),
                    Answer(0x00ed_036e, &[Bits(1), Bits(1)]),
                    Answer(0x0044_a640, &[Sample(5), Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_009fa510() {
    Diff::new(entry!(0x009f_a510, components::c_async_output_pin_get_e_notimpl(u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7)])]], false).run().assert_same();
    Diff::new(entry!(0x00a2_3690, components::get_u32(Ptr, i32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[Arguments(&[At(0), Bits(0x28ba_2e8c)]), Region(0, 0x1774)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_36b0, components::get_u32_2(Ptr, i32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[Arguments(&[At(0), Bits(0x28ba_2e8c)]), Region(0, 0x1778)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_36d0, components::get_u32_3(Ptr, i32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[Arguments(&[At(0), Bits(0x28ba_2e8c)]), Region(0, 0x177c)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_4f10, components::get_gamepad_bindings(Ptr, i32) -> u32))
        .family(&DISPATCH)
        .with_paths(
            &[&[Arguments(&[At(0), Bits(0x10)]), Region(0, 0x1bf9)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00a2_5bf0, components::get_offset(u32, u32) -> u8))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x68), Bits(0x10)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_6e46, components::d3_dx_compile_shader_from_file_a_query_import_slot(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> i32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)]), Answer(0x00fd_f3e0, &[Sample(9)])]], false).run().assert_same();
    Diff::new(entry!(0x00ee_81fe, components::query_import_slot(u32, Ptr, u32, u32, u32, u32, u32, u32) -> i32)).family(&DISPATCH).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7)]), Answer(0x00fd_f438, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(0x00f3_8300, components::initialize()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 4),
                Region(1, 4),
                Region(4, 4),
                Region(6, 4),
                Answer(0x0043_d4d0, &[At(0), At(1), At(4), At(6)]),
                Answer(0x0045_cfe0, &[Sample(8)]),
                Answer(0x00ec_658f, &[Sample(9)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00f5_cb40, components::initialize_2()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Answer(0x0064_44e0, &[Sample(0), Sample(1), Sample(2), Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4b60, components::read_global()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0109_6b8c), Sample(0)),
                Answer(0x00a6_db50, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5530, components::read_global_2()))
        .family(&DISPATCH)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0101_5f5c), Sample(0)),
                Answer(0x00a6_db50, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}
