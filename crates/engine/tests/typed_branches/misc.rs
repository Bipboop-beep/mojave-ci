use super::*;
use engine_typed::main_unit::{methods, MAIN};

#[test]
fn queries_from_006db9b0() {
    Diff::new(entry!(0x006d_b9b0, methods::bs_scrap_array_offset_data_allocate(Ptr, u32) -> u32))
        .family(&MAIN)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Global(0x010a_2720), Sample(2)),
                Answer(0x00aa_54a0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0070_c3f0, methods::player_character_cached1st_person_camera_pos(Ptr) -> Ptr),
    )
    .family(&MAIN)
    .with_paths(&[&[Arguments(&[Sample(0)])]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_d6e0, methods::falloutaudio_address_of_i_time_constraints(Ptr) -> u32))
        .family(&MAIN)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Set16(Member(0, 0x4e), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0082_d700, methods::falloutaudio_address_of_i_time_constraints_2(Ptr) -> u32),
    )
    .family(&MAIN)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x50),
            Set16(Member(0, 0x4e), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_d720, methods::falloutaudio_address_of_i_priority(Ptr) -> u32))
        .family(&MAIN)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x60)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_eaa0, methods::falloutaudio_address_of_offset(Ptr) -> Ptr))
        .family(&MAIN)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_ec40, methods::fallout_audio_save_game(Ptr)))
        .family(&MAIN)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_cfa8), Sample(1)),
                Answer(0x0086_5df0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_1e00, methods::get_step(Ptr) -> u32))
        .family(&MAIN)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_8750, methods::impactmixer_query_flags_test(Ptr) -> u32))
        .family(&MAIN)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0062_1270, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0084_3bb0, methods::bgsreconstructformsinallfilesmap_get_offset(Ptr) -> u32),
    )
    .family(&MAIN)
    .family(&LEAVES)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x1c)]], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0084_5050, methods::bs_scrap_array_offset_data_reallocate(Ptr, u32, u32) -> u32),
    )
    .family(&MAIN)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x14),
            Set32(Global(0x010a_2720), Sample(3)),
            Answer(0x00aa_54a0, &[Sample(5)]),
            Answer(0x0040_1460, &[Sample(7)]),
            Answer(0x00aa_5610, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0086_73e0, methods::bgs_movie_player_is_renderer_inside_frame(Ptr) -> bool))
        .family(&MAIN)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x004b_c3f0, &[Sample(1)]),
                Answer(0x004e_9530, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_0076b660() {
    Diff::new(entry!(
        0x0076_b660,
        methods::ni_t_pointer_list_base_add_head(Ptr, Ptr)
    ))
    .family(&MAIN)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 4),
            Region(2, 0xc),
            Answer(0x0049_fa80, &[At(2)]),
            Answer(0x0049_fa20, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x007b_5330, methods::ni_t_pointer_list_base_insert_before(Ptr, u32, Ptr) -> u32),
    )
    .family(&MAIN)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), At(2)]),
            Region(2, 4),
            Region(3, 0xc),
            Answer(0x0049_fa80, &[At(3)]),
            Answer(0x004e_de90, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0080_2b80, methods::ni_t_map_base_construct(Ptr, u32) -> Ptr))
        .family(&MAIN)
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
    Diff::new(entry!(0x0082_ec60, methods::fallout_audio_load_game(Ptr)))
        .family(&MAIN)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_cfa8), Sample(4)),
                Answer(0x0086_48a0, &[Sample(1)]),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_eee0, methods::falloutaudio_construct(Ptr, u32) -> Ptr))
        .family(&MAIN)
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
    Diff::new(entry!(0x0083_b640, methods::impactmixer_construct(Ptr, u32) -> Ptr))
        .family(&MAIN)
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
    Diff::new(entry!(
        0x0084_1320,
        methods::bgs_reconstruct_forms_map_set_offset(Ptr, u32)
    ))
    .family(&MAIN)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x14)]], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0084_4db0, methods::bgsreconstructformsinallfilesmap_construct(Ptr, u32) -> Ptr),
    )
    .family(&MAIN)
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
fn conditions_from_0082ec10() {
    Diff::new(entry!(0x0082_ec10, methods::fallout_audio_get_no_activation_sound() -> u32))
        .family(&MAIN)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_cfa8), Zero),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Answer(0x0046_16c0, &[Sample(2)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_cfa8), Bits(1))],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_f160, methods::destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0082_f140, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0082_f140, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0083_9dc0,
        methods::impactmixer_clear_mixer_flags(u8)
    ))
    .family(&MAIN)
    .with_paths(
        &[
            &[Arguments(&[Bits(1)]), Set32(Global(0x011d_d878), Sample(1))],
            &[Arguments(&[Zero]), Set32(Global(0x011d_d878), Sample(1))],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0084_3380, methods::bgsreconstructformsinallfilesmap_test_array_remove(Ptr, u32) -> bool)).family(&MAIN).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0xc), Set32(Member(0,8),Bits(2)), Answer(0x0084_4c90, &[Sample(3)])], &[Arguments(&[At(0), Bits(0x4a80_0000)]), Region(0,0xc), Set32(Member(0,8),Bits(0x4a00_0001)), Answer(0x0084_4c90, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x0084_3fe0, methods::bgs_reconstruct_forms_in_all_files_map_get_file_for_form_id(Ptr, u32, u32) -> u32)).family(&MAIN).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0048_39c0, &[Bits(1)]), Answer(0x0048_4e60, &[Sample(4)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x011c_3f2c),Sample(6)), Answer(0x0048_39c0, &[Zero]), Answer(0x0047_4060, &[Sample(5)]), Answer(0x0046_5010, &[Sample(7)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0048_39c0, &[Zero]), Answer(0x0047_4060, &[Bits(1)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0084_4c20,
        methods::bgsreconstructformsinallfilesmap_update_array_destroy(Ptr, u32)
    ))
    .family(&MAIN)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Answer(0x006a_2770, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0072_ba80, &[Sample(5)]),
                Answer(0x006a_2770, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0086_7220,
        methods::bgs_movie_player_unmute_audio(Ptr)
    ))
    .family(&MAIN)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set8(Global(0x011d_e714), Bits(1)),
                Answer(0x0045_3a70, &[Sample(2), Sample(6)]),
                Answer(0x005b_b4d0, &[Sample(3)]),
                Answer(0x007e_c380, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set8(Global(0x011d_e714), Zero),
                Answer(0x0045_3a70, &[Sample(6)]),
                Answer(0x007e_c380, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set8(Global(0x011d_e714), Bits(0x40)),
                Answer(0x0045_3a70, &[Sample(2), Sample(4), Sample(6)]),
                Answer(0x005b_b4d0, &[Bits(1)]),
                Answer(0x00ad_7230, &[Sample(5)]),
                Answer(0x007e_c380, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0086_7410, methods::bgs_movie_player_get_main_thread_id(Ptr) -> u32))
        .family(&MAIN)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Set32(Global(0x011d_ea0c), Zero)],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011d_ea0c), Bits(1)),
                    Answer(0x0044_edb0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_0082f260() {
    Diff::new(entry!(0x0082_f260, methods::destruct_2(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10c),
                    Region(2, 4),
                    Set32(Member(0, 0x108), At(2)),
                    Slot(2, 0, &[Sample(3)]),
                    Answer(0x0044_fb00, &[Sample(4)]),
                    Answer(0x0082_f140, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10c),
                    Set32(Member(0, 0x108), Zero),
                    Answer(0x0044_fb00, &[Sample(4)]),
                    Answer(0x0082_f140, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0086_7440, methods::bgs_movie_player_check_continue_playing(Ptr, u8) -> bool),
    )
    .family(&MAIN)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)]), Answer(0x00ec_1840, &[Zero])],
            &[
                Arguments(&[Zero, Bits(1)]),
                Region(4, 4),
                Answer(0x00ec_1840, &[Bits(0x80)]),
                Answer(0x0043_c4b0, &[Sample(3)]),
                Answer(0x004d_c020, &[At(4)]),
                Slot(4, 0xc, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[Zero, Bits(1)]),
                Region(4, 4),
                Set32(Global(0x011d_ea0c), Sample(7)),
                Answer(0x00ec_1840, &[Bits(0x80)]),
                Answer(0x0043_c4b0, &[Sample(3)]),
                Answer(0x004d_c020, &[At(4)]),
                Slot(4, 0xc, &[Zero]),
                Answer(0x0087_7720, &[Sample(8)]),
                Answer(0x00a2_3010, &[Sample(9)]),
                Answer(0x00a2_4660, &[Sample(10), Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(4, 4),
                Region(0, 0x21),
                Set8(Member(0, 0x20), Zero),
                Answer(0x00ec_1840, &[Bits(0x80)]),
                Answer(0x0043_c4b0, &[Sample(3)]),
                Answer(0x004d_c020, &[At(4)]),
                Slot(4, 0xc, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x80)]),
                Region(4, 4),
                Set32(Global(0x011d_ea0c), Sample(7)),
                Answer(0x00ec_1840, &[Bits(0x80)]),
                Answer(0x0043_c4b0, &[Sample(3)]),
                Answer(0x004d_c020, &[At(4)]),
                Slot(4, 0xc, &[Zero]),
                Answer(0x0087_7720, &[Sample(8)]),
                Answer(0x00a2_3010, &[Sample(9), Sample(14)]),
                Answer(0x00a2_4660, &[Bits(1)]),
                Answer(0x00ec_17c0, &[Sample(12)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x80)]),
                Region(4, 4),
                Set32(Global(0x011d_ea0c), Sample(7)),
                Answer(0x00ec_1840, &[Bits(0x80)]),
                Answer(0x0043_c4b0, &[Sample(3)]),
                Answer(0x004d_c020, &[At(4)]),
                Slot(4, 0xc, &[Zero]),
                Answer(0x0087_7720, &[Sample(8)]),
                Answer(0x00a2_3010, &[Sample(9), Sample(14)]),
                Answer(0x00a2_4660, &[Zero, Bits(1)]),
                Answer(0x00ec_17c0, &[Bits(1)]),
                Answer(0x00ec_29b0, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_98e0, methods::query_running_package(Ptr) -> u8))
        .family(&MAIN)
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0071_7e50, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0071_7e50, &[Bits(0x8000_0000)]),
                    Answer(0x005e_0830, &[Bits(1)]),
                    Slot(0, 0x20, &[Sample(3)]),
                    Slot(0, 0x1c, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x0071_7e50, &[Bits(0x8000_0000)]),
                    Answer(0x005e_0830, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}
