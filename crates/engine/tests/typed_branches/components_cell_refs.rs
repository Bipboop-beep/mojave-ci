use super::*;
use engine_typed::cell_refs::{components, CELL_REFS};

#[test]
fn slots_from_00426720() {
    Diff::new(entry!(
        0x0042_6720,
        components::tes_form_invoke_mask(Ptr, u32, u32, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, Sample(2), At(3)]),
                Region(3, 4),
                Slot(3, 0x100, &[Zero]),
            ],
            &[Arguments(&[Sample(0), Zero, Sample(2), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), At(3)]),
                Region(3, 4),
                Slot(3, 0x100, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0002_0000), Sample(2), At(3)]),
                Region(3, 4),
                Slot(3, 0x100, &[Zero]),
                Answer(0x0041_8460, &[Sample(5)]),
                Answer(0x0048_3710, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0042_67d0,
        components::tesobjectrefr_invoke_extra_remove_type(Ptr, u32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, At(2)]),
                Region(2, 4),
                Set32(Global(0x011d_e45c), Sample(7)),
                Slot(2, 0x100, &[Zero]),
                Answer(0x0055_f5b0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Zero]),
                Set32(Global(0x011d_e45c), Sample(7)),
                Answer(0x0055_f5b0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0002_0000), Zero]),
                Set32(Global(0x011d_e45c), Sample(7)),
                Answer(0x0041_8460, &[Zero]),
                Answer(0x0055_f5b0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0002_0000), Zero]),
                Set32(Global(0x011d_e45c), Sample(7)),
                Answer(0x0041_8460, &[Bits(1)]),
                Answer(0x0041_ae90, &[Sample(5)]),
                Answer(0x0055_f5b0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x1002_0000), Zero]),
                Set32(Global(0x011d_e45c), Sample(7)),
                Answer(0x0041_8460, &[Zero]),
                Answer(0x0042_2920, &[Sample(6)]),
                Answer(0x0055_f5b0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0002_0000), Zero]),
                Set32(Global(0x011d_e45c), Sample(7)),
                Answer(0x0041_8460, &[Bits(1)]),
                Answer(0x0041_ae90, &[Sample(5)]),
                Answer(0x0055_f5b0, &[Bits(1)]),
                Answer(0x0041_de00, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x1002_0000), At(2)]),
                Region(2, 4),
                Set32(Global(0x011d_e45c), Sample(7)),
                Slot(2, 0x100, &[Bits(1)]),
                Answer(0x0042_2920, &[Sample(6)]),
                Answer(0x0055_f5b0, &[Bits(1)]),
                Answer(0x0041_cc60, &[Sample(9)]),
                Answer(0x0041_d930, &[Sample(10)]),
                Answer(0x0041_b060, &[Sample(11)]),
                Answer(0x0042_2720, &[Sample(12)]),
                Answer(0x0042_2670, &[Sample(13)]),
                Answer(0x0041_0140, &[Sample(14)]),
                Answer(0x0041_9dc0, &[Sample(15)]),
                Answer(0x0041_aff0, &[Sample(16)]),
                Answer(0x0042_e040, &[Sample(17)]),
                Answer(0x0042_16b0, &[Sample(18)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x0002_0000), At(2)]),
                Region(2, 4),
                Set32(Global(0x011d_e45c), Sample(7)),
                Slot(2, 0x100, &[Zero]),
                Answer(0x0041_8460, &[Bits(1)]),
                Answer(0x0041_ae90, &[Sample(5)]),
                Answer(0x0055_f5b0, &[Bits(1)]),
                Answer(0x0041_de00, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(20)]),
                Answer(0x0041_e0d0, &[Sample(21)]),
                Answer(0x0041_de40, &[Sample(22)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0042_69c0,
        components::tesobjectrefr_invoke_extra_get_persistent_cell(Ptr, u32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Slot(2, 0x100, &[Zero]),
            ],
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Slot(2, 0x100, &[Bits(1)]),
                Answer(0x0041_d460, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Slot(2, 0x100, &[Bits(1)]),
                Answer(0x0041_d460, &[Bits(1)]),
                Answer(0x008d_6f30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 4),
                Slot(2, 0x100, &[Bits(1)]),
                Answer(0x0041_d460, &[Bits(1)]),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0041_d390, &[Sample(6)]),
                Answer(0x0054_ca90, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_6b20, components::extra_talking_actor_extra_talking_actor(Ptr, Ptr, Ptr) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), At(2)]), Region(0,0x10), Region(2,4), Answer(0x0040_ec80, &[Sample(3)]), Answer(0x0043_6780, &[Sample(5)]), Slot(2,0x1f4, &[Sample(7)]), Answer(0x0057_5830, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0043_c050,
        components::queued_texture_queue_me(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(8, 4),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Set32(Global(0x0120_2d98), At(8)),
                Answer(0x0055_b980, &[Bits(1), Sample(2)]),
                Answer(0x0044_8ed0, &[Sample(4)]),
                Answer(0x0043_c100, &[Sample(5)]),
                Answer(0x0043_c130, &[Zero]),
                Slot(8, 0x48, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(8, 4),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Set32(Global(0x0120_2d98), At(8)),
                Answer(0x0055_b980, &[Zero]),
                Answer(0x0043_c130, &[Zero]),
                Slot(8, 0x48, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(8, 4),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Set32(Global(0x0120_2d98), At(8)),
                Answer(0x0055_b980, &[Zero]),
                Answer(0x0043_c130, &[Bits(1)]),
                Answer(0x0043_c0d0, &[Sample(7)]),
                Slot(8, 0x48, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_cb10, components::queued_model_queue_me(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Set32(Member(0, 0x34), Bits(1)),
                    Answer(0x0048_d150, &[Sample(2)]),
                    Slot(0, 0x30, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Set32(Member(0, 0x34), Zero),
                    Slot(0, 0x30, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_8920,
        components::model_loader_try_and_remove_model(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, Sample(2)]),
                Answer(0x0044_3190, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 4),
                Region(7, 4),
                Set32(Global(0x011d_df38), Zero),
                Set32(Member(0, 0), At(7)),
                Answer(0x0044_3190, &[Zero]),
                Slot(7, 0x14, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x2d),
                Set32(Global(0x011d_df38), Bits(0x8000_0000)),
                Answer(0x0044_3190, &[Zero]),
                Answer(0x0042_ce10, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 4),
                Region(7, 4),
                Set32(Global(0x011d_df38), Zero),
                Set32(Member(0, 0), At(7)),
                Answer(0x0044_3190, &[Zero]),
                Slot(7, 0x14, &[Sample(8)]),
                Answer(0x0044_31f0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x004e_62e0, components::teswater_query_node_first_child(u32, u32, u32) -> u8),
    )
    .family(&CELL_REFS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Slot(1, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(8, 0xc),
                Slot(1, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x0043_b4a0, &[Sample(4), Sample(6)]),
                Answer(0x0045_bad0, &[Bits(1)]),
                Answer(0x0066_29f0, &[Sample(7)]),
                Answer(0x0043_b230, &[At(8)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Slot(1, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x0043_b4a0, &[Sample(4)]),
                Answer(0x0045_bad0, &[Zero]),
                Answer(0x004b_5fc0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004e_8030, components::teswater_update_node_first_child(Ptr, u32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[Zero, At(1)]),
                    Region(1, 4),
                    Slot(1, 0x1d0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x24),
                    Region(0, 8),
                    Set32(Member(1, 0x20), Bits(1)),
                    Slot(1, 0x1d0, &[Bits(0x8000_0000), Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x24),
                    Region(0, 8),
                    Region(6, 4),
                    Set32(Member(1, 0x20), Bits(1)),
                    Slot(1, 0x1d0, &[Bits(0x8000_0000), Bits(0x8000_0000), At(6)]),
                    Slot(6, 0xc, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x24),
                    Region(0, 8),
                    Region(6, 4),
                    Set32(Member(1, 0x20), Bits(1)),
                    Slot(
                        1,
                        0x1d0,
                        &[Bits(0x8000_0000), Bits(0x8000_0000), At(6), Sample(8)],
                    ),
                    Slot(6, 0xc, &[Bits(0x8000_0000)]),
                    Answer(0x0043_b4a0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x24),
                    Region(0, 8),
                    Region(6, 4),
                    Region(9, 4),
                    Set32(Member(1, 0x20), Bits(1)),
                    Slot(
                        1,
                        0x1d0,
                        &[Bits(0x8000_0000), Bits(0x8000_0000), At(6), Sample(8)],
                    ),
                    Slot(6, 0xc, &[Bits(0x8000_0000)]),
                    Answer(0x0043_b4a0, &[At(9)]),
                    Slot(9, 0xc, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x24),
                    Region(0, 8),
                    Region(6, 4),
                    Region(9, 4),
                    Set32(Member(1, 0x20), Bits(1)),
                    Slot(
                        1,
                        0x1d0,
                        &[Bits(0x8000_0000), Bits(0x8000_0000), At(6), Sample(8)],
                    ),
                    Slot(6, 0xc, &[Bits(0x8000_0000)]),
                    Answer(0x0043_b4a0, &[At(9), Zero]),
                    Slot(9, 0xc, &[Bits(0x8000_0000)]),
                    Answer(0x0045_2440, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x24),
                    Region(0, 8),
                    Region(6, 4),
                    Region(9, 4),
                    Set32(Member(1, 0x20), Zero),
                    Slot(
                        1,
                        0x1d0,
                        &[Bits(0x8000_0000), Bits(0x8000_0000), At(6), Sample(8)],
                    ),
                    Slot(6, 0xc, &[Bits(0x8000_0000)]),
                    Answer(0x0043_b4a0, &[At(9), Zero]),
                    Slot(9, 0xc, &[Bits(0x8000_0000)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x24),
                    Region(0, 8),
                    Region(6, 4),
                    Region(9, 4),
                    Region(11, 4),
                    Set32(Member(1, 0x20), Bits(0x8000_0000)),
                    Slot(
                        1,
                        0x1d0,
                        &[Bits(0x8000_0000), Bits(0x8000_0000), At(6), Sample(8)],
                    ),
                    Slot(6, 0xc, &[Bits(0x8000_0000)]),
                    Answer(0x0043_b4a0, &[At(9), At(11)]),
                    Slot(9, 0xc, &[Bits(0x8000_0000)]),
                    Answer(0x0045_2440, &[Bits(1)]),
                    Slot(11, 0xc, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x24),
                    Region(0, 8),
                    Region(6, 4),
                    Region(9, 4),
                    Region(11, 4),
                    Set32(Member(1, 0x20), Bits(0x8000_0000)),
                    Slot(
                        1,
                        0x1d0,
                        &[Bits(0x8000_0000), Bits(0x8000_0000), At(6), Sample(8)],
                    ),
                    Slot(6, 0xc, &[Bits(0x8000_0000)]),
                    Answer(0x0043_b4a0, &[At(9), At(11), Sample(14)]),
                    Slot(9, 0xc, &[Bits(0x8000_0000)]),
                    Answer(0x0045_2440, &[Bits(1)]),
                    Slot(11, 0xc, &[Bits(0x2000_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_6ca0, components::tesobjectcell_test_actor_base_get_faction_rank(Ptr, Ptr) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), Zero]), Answer(0x0054_6a40, &[Zero])], &[Arguments(&[Sample(0), At(1)]), Region(1,0x24), Answer(0x0054_6a40, &[Bits(0x8000_0000)]), Slot(1,0x218, &[Bits(1)]), Answer(0x00ec_43fb, &[Bits(1)])], &[Arguments(&[Sample(0), At(1)]), Region(1,4), Answer(0x0054_6a40, &[Bits(0x8000_0000)]), Slot(1,0x218, &[Zero])], &[Arguments(&[Sample(0), At(1)]), Region(1,0x24), Set32(Global(0x011d_ea3c),Sample(9)), Answer(0x0054_6a40, &[Bits(0x8000_0000)]), Slot(1,0x218, &[Bits(0x80)]), Answer(0x00ec_43fb, &[Zero, Bits(1), Sample(8)]), Answer(0x0054_6ac0, &[Sample(7)]), Answer(0x0047_d680, &[Sample(10)])], &[Arguments(&[Sample(0), At(1)]), Region(1,4), Answer(0x0054_6a40, &[Bits(0x8000_0000)]), Slot(1,0x218, &[Bits(0x80)]), Answer(0x00ec_43fb, &[Zero, Zero])]], false).run().assert_same();
    Diff::new(entry!(0x0054_6da0, components::tesobjectcell_test_actor_base_get_faction_rank_2(Ptr, Ptr) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), At(1)]), Region(1,4), Slot(1,0x304, &[Bits(1)])], &[Arguments(&[Sample(0), At(1)]), Region(1,4), Slot(1,0x304, &[Zero]), Answer(0x0054_6a40, &[Zero])], &[Arguments(&[Sample(0), At(1)]), Region(1,4), Slot(1,0x304, &[Zero]), Answer(0x0054_6a40, &[Bits(1)]), Answer(0x0054_43e0, &[Zero]), Answer(0x0054_6aa0, &[Zero]), Slot(1,0x218, &[Zero])], &[Arguments(&[Sample(0), At(1)]), Region(1,4), Slot(1,0x304, &[Zero]), Answer(0x0054_6a40, &[Bits(1)]), Answer(0x0054_43e0, &[Zero]), Answer(0x0054_6aa0, &[Bits(1)])], &[Arguments(&[Sample(0), At(1)]), Region(1,4), Slot(1,0x304, &[Zero]), Answer(0x0054_6a40, &[Bits(1)]), Answer(0x0054_43e0, &[Zero]), Answer(0x0054_6aa0, &[Zero]), Slot(1,0x218, &[Bits(1)]), Answer(0x00ec_43fb, &[Zero, Zero])], &[Arguments(&[Sample(0), At(1)]), Region(1,0x24), Slot(1,0x304, &[Zero]), Answer(0x0054_6a40, &[Bits(1)]), Answer(0x0054_43e0, &[Zero]), Answer(0x0054_6aa0, &[Zero]), Slot(1,0x218, &[Bits(1)]), Answer(0x00ec_43fb, &[Bits(1)])], &[Arguments(&[Sample(0), At(1)]), Region(1,0x24), Set32(Global(0x011d_ea3c),Sample(12)), Slot(1,0x304, &[Zero]), Answer(0x0054_6a40, &[Bits(1)]), Answer(0x0054_43e0, &[Zero]), Answer(0x0054_6aa0, &[Zero]), Slot(1,0x218, &[Bits(1)]), Answer(0x00ec_43fb, &[Zero, Bits(1), Sample(11)]), Answer(0x0054_6ac0, &[Sample(10)]), Answer(0x0047_d680, &[Sample(13)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0054_70a0,
        components::tes_object_cell_set_land(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero]), Answer(0x0042_5fd0, &[Bits(1)])],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x50),
                Set32(Member(0, 0x4c), Bits(4)),
                Answer(0x0042_5fd0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x50),
                Set32(Member(0, 0x4c), Zero),
                Answer(0x0042_5fd0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x50),
                Region(3, 4),
                Set32(Member(0, 0x4c), At(3)),
                Answer(0x0042_5fd0, &[Zero]),
                Slot(3, 0x10, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0055_ad20,
        components::tes_object_refr_clear_data(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Zero),
                Answer(0x0056_b0b0, &[Sample(3)]),
                Answer(0x0057_2a50, &[Sample(4)]),
                Answer(0x0041_d460, &[Bits(2)]),
                Answer(0x0041_21b0, &[Bits(1), Bits(1)]),
                Slot(0, 0x1d0, &[Bits(1)]),
                Answer(
                    0x005d_43c0,
                    &[Sample(8), Sample(10), Sample(15), Sample(20)],
                ),
                Answer(0x0041_0220, &[Bits(1)]),
                Answer(0x0041_0020, &[Sample(11), Sample(21)]),
                Answer(0x0057_b520, &[Sample(12)]),
                Answer(0x0040_fcb0, &[Sample(13)]),
                Answer(0x0040_ff60, &[Sample(16)]),
                Answer(0x0041_d390, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Bits(1)),
                Answer(0x0041_21b0, &[Bits(1), Bits(1), Bits(1)]),
                Answer(0x0057_2a50, &[Sample(4)]),
                Answer(0x0041_d460, &[Bits(2)]),
                Slot(0, 0x1d0, &[Bits(1)]),
                Answer(
                    0x005d_43c0,
                    &[Sample(8), Sample(10), Sample(15), Sample(20)],
                ),
                Answer(0x0041_0220, &[Bits(1)]),
                Answer(0x0041_0020, &[Sample(11), Sample(21)]),
                Answer(0x0057_b520, &[Sample(12)]),
                Answer(0x0040_fcb0, &[Sample(13)]),
                Answer(0x0040_ff60, &[Sample(16)]),
                Answer(0x0041_d390, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Bits(1)),
                Answer(0x0041_21b0, &[Bits(1), Bits(1), Bits(1)]),
                Answer(0x0057_2a50, &[Sample(4)]),
                Answer(0x0041_d460, &[Bits(2)]),
                Slot(0, 0x1d0, &[Zero]),
                Answer(0x0057_b520, &[Sample(12)]),
                Answer(0x0040_fcb0, &[Sample(13)]),
                Answer(0x0041_d390, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Bits(1)),
                Answer(0x0041_21b0, &[Bits(1), Bits(1), Bits(1)]),
                Answer(0x0057_2a50, &[Sample(4)]),
                Answer(0x0041_d460, &[Bits(2)]),
                Slot(0, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0041_0220, &[Zero]),
                Answer(0x0057_b520, &[Sample(12)]),
                Answer(0x0040_fcb0, &[Sample(13)]),
                Answer(0x0041_d390, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Bits(1)),
                Answer(0x0041_21b0, &[Bits(1), Zero, Bits(1)]),
                Answer(0x0057_2a50, &[Sample(4)]),
                Answer(0x0041_d460, &[Bits(2)]),
                Slot(0, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0041_0220, &[Zero]),
                Answer(0x0057_b520, &[Sample(12)]),
                Answer(0x0040_fae0, &[Sample(14)]),
                Answer(0x0041_d390, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Bits(1)),
                Answer(0x0041_21b0, &[Bits(1), Zero, Bits(1)]),
                Answer(0x0057_2a50, &[Sample(4)]),
                Answer(0x0041_d460, &[Zero]),
                Slot(0, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0041_0220, &[Zero]),
                Answer(0x0057_b520, &[Sample(12)]),
                Answer(0x0040_fae0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_df38), Bits(1)),
                Answer(0x0041_21b0, &[Bits(1), Zero, Zero]),
                Answer(0x0057_2a50, &[Sample(4)]),
                Answer(0x0041_d460, &[Zero]),
                Slot(0, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x005d_43c0, &[Sample(8)]),
                Answer(0x0041_0220, &[Zero]),
                Answer(0x0057_b520, &[Sample(12)]),
                Answer(0x0040_fae0, &[Sample(14)]),
                Slot(0, 0x1cc, &[Sample(19)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_2fc0,
        components::tes_object_refr_set_dismembered(Ptr, i32, u32, u32, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3), Sample(4), Sample(5)]),
                Region(0, 4),
                Answer(0x005d_43c0, &[Sample(6)]),
                Answer(0x0042_e820, &[Sample(7)]),
                Answer(0x0043_0410, &[Sample(8)]),
                Answer(0x0043_7730, &[Sample(9)]),
                Answer(0x0060_0ab0, &[Sample(10)]),
                Answer(0x0098_4f60, &[Sample(11)]),
                Slot(0, 0x48, &[Sample(12)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Bits(u32::MAX),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                ]),
                Region(0, 4),
                Answer(0x005d_43c0, &[Sample(6)]),
                Answer(0x0042_e820, &[Sample(7)]),
                Answer(0x0043_7730, &[Sample(9)]),
                Answer(0x0060_0ab0, &[Sample(10)]),
                Answer(0x0098_4f60, &[Sample(11)]),
                Slot(0, 0x48, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_5700,
        components::tesobjectrefr_angle(Ptr, u32, u32, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Slot(0, 0x100, &[Bits(1)]),
                Answer(0x004b_1480, &[Sample(8)]),
                Slot(0, 0x48, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x30),
                Slot(0, 0x100, &[Zero]),
                Slot(0, 0x48, &[Sample(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_57d0, components::z_angle(Ptr, f32)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x30),
                    Slot(0, 0x100, &[Bits(1)]),
                    Answer(0x004b_1480, &[Sample(4)]),
                    Slot(0, 0x48, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x30),
                    Slot(0, 0x100, &[Zero]),
                    Slot(0, 0x48, &[Sample(5)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_00576680() {
    Diff::new(entry!(0x0057_6680, components::tesobjectrefr_test_global_tes(Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Set32(Global(0x011d_ea10), Sample(1)),
                    Set32(Member(0, 0x64), Zero),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0045_3860, &[Sample(2), Sample(16)]),
                    Slot(0, 0x1d0, &[Bits(1)]),
                    Answer(0x0057_6760, &[Sample(4)]),
                    Answer(0x00c6_9ee0, &[Sample(5)]),
                    Answer(0x0040_1170, &[Zero]),
                    Answer(0x0056_c880, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Set32(Global(0x011d_ea10), Sample(1)),
                    Set32(Member(0, 0x64), Zero),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0045_3860, &[Sample(2), Sample(16)]),
                    Slot(0, 0x1d0, &[Zero]),
                    Answer(0x0040_1170, &[Zero]),
                    Answer(0x0056_c880, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Set32(Global(0x011d_ea10), Sample(1)),
                    Set32(Member(0, 0x64), Bits(1)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0045_3860, &[Sample(2), Sample(16)]),
                    Slot(0, 0x1d0, &[Zero]),
                    Answer(0x0066_b0d0, &[Sample(7)]),
                    Answer(0x0040_1170, &[Zero]),
                    Answer(0x0056_c880, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Set32(Global(0x011d_ea10), Sample(1)),
                    Set32(Member(0, 0x64), Zero),
                    Set32(Member(0, 0x20), Zero),
                    Answer(0x0045_3860, &[Sample(2), Sample(16)]),
                    Slot(0, 0x1d0, &[Zero]),
                    Answer(0x0056_c880, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x68),
                    Region(12, 0x2c),
                    Set32(Global(0x011d_ea10), Sample(1)),
                    Set32(Member(0, 0x64), Zero),
                    Set32(Member(0, 0x20), Bits(0x8000_0000)),
                    Answer(0x0045_3860, &[Sample(2), Sample(16)]),
                    Slot(0, 0x1d0, &[Zero]),
                    Answer(0x0040_1170, &[Bits(0xe)]),
                    Answer(0x008d_6f30, &[Bits(1), Sample(11)]),
                    Answer(0x0045_43c0, &[At(12)]),
                    Answer(0x0061_f890, &[Sample(14)]),
                    Answer(0x0056_c880, &[Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_90f0,
        components::tesobjectrefr_update_extra_get_say_to(u32, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_39c0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Answer(0x0048_39c0, &[At(2)]),
                Slot(2, 0xf0, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0042_ede0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Answer(0x0048_39c0, &[At(2)]),
                Slot(2, 0xf0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Region(5, 0x19),
                Answer(0x0048_39c0, &[At(2)]),
                Slot(2, 0xf0, &[Bits(0x80)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0042_ede0, &[At(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_ace0,
        components::tesobjectrefr_set_say_to_topic_info(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x005d_43c0, &[Sample(2)]),
            Answer(0x0042_ec70, &[Sample(3)]),
            Slot(0, 0x48, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_ad20,
        components::tesobjectrefr_set_say_to_topic(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x005d_43c0, &[Sample(2)]),
            Answer(0x0042_ee00, &[Sample(3)]),
            Slot(0, 0x48, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_ad60,
        components::tesobjectrefr_invoke_extra_set_say_to_other(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x005d_43c0, &[Sample(2)]),
            Answer(0x0042_eec0, &[Sample(3)]),
            Slot(0, 0x48, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_5e00,
        components::tes_world_space_un_load_cell(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Zero, Bits(0x2000_0000)]),
                Answer(0x0054_ddd0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Zero, Bits(0x2000_0000)]),
                Answer(0x0054_ddd0, &[Zero]),
                Answer(0x0048_4e60, &[Bits(1)]),
                Answer(0x0047_1c20, &[Zero]),
                Answer(0x0055_08b0, &[Sample(15)]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 0x10),
                Set32(Global(0x011d_e45c), Sample(6)),
                Set32(Global(0x011c_3f2c), Sample(9)),
                Answer(0x0054_ddd0, &[Zero]),
                Answer(0x0048_4e60, &[Zero]),
                Answer(0x0055_08b0, &[Sample(5)]),
                Answer(0x008d_0370, &[Sample(7)]),
                Answer(0x0046_9860, &[Bits(1)]),
                Answer(0x0058_7760, &[Sample(13)]),
                Slot(1, 0x10, &[Sample(14)]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 0x10),
                Set32(Global(0x011d_e45c), Sample(6)),
                Set32(Global(0x011c_3f2c), Sample(9)),
                Set32(Global(0x011d_df38), Sample(11)),
                Answer(0x0054_ddd0, &[Zero]),
                Answer(0x0048_4e60, &[Zero]),
                Answer(0x0055_08b0, &[Sample(5)]),
                Answer(0x008d_0370, &[Sample(7)]),
                Answer(0x0046_9860, &[Zero]),
                Answer(0x0084_9730, &[Sample(12)]),
                Answer(0x0058_7760, &[Sample(13)]),
                Slot(1, 0x10, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00435440() {
    Diff::new(entry!(0x0043_5440, components::extradataobjects_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x0040_ec80, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_5510, components::extradataobjects_construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x0040_ec80, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_5590, components::extradataobjects_construct_3(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x0040_ec80, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_5690, components::extradataobjects_construct_4(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_ec80, &[Sample(1)]),
                Answer(0x0063_3c90, &[Sample(3)]),
                Answer(0x0066_b0d0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_57a0, components::extradataobjects_construct_5(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_ec80, &[Sample(1)]),
                Answer(0x0063_3c90, &[Sample(3)]),
                Answer(0x0066_b0d0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_5820, components::extradataobjects_construct_6(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_ec80, &[Sample(1)]),
                Answer(0x0063_3c90, &[Sample(3)]),
                Answer(0x0066_b0d0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_58a0, components::extradataobjects_construct_7(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_ec80, &[Sample(1)]),
                Answer(0x0063_3c90, &[Sample(3)]),
                Answer(0x0066_b0d0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_5920, components::extradataobjects_construct_8(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x0040_ec80, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_5950, components::extradataobjects_construct_9(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_ec80, &[Sample(1)]),
                Answer(0x0096_a2d0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_59f0,
        components::extradataobjects_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0047_0470, &[Sample(2)]),
            Answer(0x0046_ffb0, &[Sample(3)]),
            Answer(0x0040_ecb0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0043_5a60, components::extradataobjects_construct_10(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x0040_ec80, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_5b50, components::extradataobjects_construct_11(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x0040_ec80, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_5c40, components::extra_friend_hits_extra_friend_hits(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_ec80, &[Sample(1)]),
                Answer(0x0043_85c0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_5ec0, components::extradataobjects_construct_12(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x0040_ec80, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_5f20, components::extradataobjects_construct_13(Ptr, f32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x0040_ec80, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_6090, components::extradataobjects_construct_14(Ptr, u8) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xd),
                Answer(0x0040_ec80, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00436ac0() {
    Diff::new(entry!(0x0043_6ac0, components::extradataobjects_construct_15(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x0040_ec80, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_7690, components::extradataobjects_construct_16(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x19),
                Answer(0x0040_ec80, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_76e0, components::extradataobjects_construct_17(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x19),
                Answer(0x0040_ec80, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_7750, components::extradataobjects_construct_18(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Answer(0x0040_ec80, &[Sample(1)]),
                Answer(0x0043_83b0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_7970, components::extradataobjects_construct_19(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_ec80, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_abf0, components::modelloader_construct(Ptr, u32, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Answer(0x0063_3c90, &[Sample(3)]),
                Answer(0x0044_a670, &[Sample(4)]),
                Answer(0x0040_1000, &[Sample(5)]),
                Answer(0x0040_6d30, &[Sample(6)]),
                Answer(0x0066_b0d0, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_cb70, components::modelloader_construct_2(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_cbb0, components::modelloader_construct_3(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_cc10, components::modelloader_construct_4(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_cc50, components::modelloader_construct_5(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_cc90, components::modelloader_construct_6(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_d770, components::modelloader_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x0044_e170, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(4)]),
                Answer(0x0044_b4b0, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_d840, components::modelloader_destruct_2(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x0044_e170, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(4)]),
                Answer(0x0044_b4b0, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_dda0,
        components::bipedanim_set_step(Ptr, u32, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(4), Sample(2)]),
            Region(0, 0x18),
            Region(3, 0x14),
            Set32(Member(0, 0x14), At(3)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_ff30, components::bipedanim_construct(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(0x004b_0030, components::bipedanim_construct_2(Ptr, u32) -> Ptr))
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
fn writes_from_004ed960() {
    Diff::new(entry!(0x004e_d960, components::teswater_construct(u32, u32) -> u32))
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
    Diff::new(entry!(0x004e_da60, components::teswater_install_table_and_call(u32, u32) -> u32))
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
    Diff::new(entry!(0x004e_db60, components::teswater_construct_2(u32, u32) -> u32))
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
    Diff::new(entry!(0x0054_1b00, components::tesobjectcell_clear(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xe0),
                Answer(0x0041_20b0, &[Sample(1)]),
                Answer(0x0042_5fd0, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(4)]),
                Answer(0x0055_8b60, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_8eb0, components::tesobjectcell_construct(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(
        0x0055_8f20,
        components::tesobjectcell_destruct_3(Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0055_8f80, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_8fb0, components::tesobjectcell_construct_2(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(
        0x0055_9020,
        components::tesobjectcell_destruct_4(Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0055_9080, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_90b0, components::tesobjectcell_construct_3(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(
        0x0055_91d0,
        components::tesobjectcell_destruct_5(Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0055_9230, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_9d20, components::tesobjectcell_construct_4(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(
        0x0055_9d90,
        components::tesobjectcell_destruct_13(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0055_9df0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0055_9eb0, components::tesobjectcell_construct_5(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(0x0056_e2d0, components::bhk_simple_shape_phantom_bhk_simple_shape_phantom(Ptr, Ptr) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4), Set32(Global(0x0126_822c),Sample(5)), Answer(0x0056_e370, &[Sample(2)]), Answer(0x00c9_f050, &[Sample(4)]), Answer(0x0056_e350, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(0x0056_e370, components::tesobjectrefr_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x0126_8208), Sample(3)),
                Answer(0x0056_e3e0, &[Sample(1)]),
                Answer(0x0056_e350, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e3e0, components::tesobjectrefr_construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x0126_8238), Sample(3)),
                Answer(0x0056_d440, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_0056e550() {
    Diff::new(entry!(0x0056_e550, components::bhk_aabb_phantom_new(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Global(0x0126_8244), Sample(5)),
                Answer(0x0056_e3e0, &[Sample(2)]),
                Answer(0x00c9_f890, &[Sample(4)]),
                Answer(0x0056_e350, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_e610, components::bhk_box_shape_bhk_box_shape(Ptr, Ptr) -> Ptr))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Global(0x0126_825c), Sample(4)),
                Answer(0x0056_e690, &[Sample(2)]),
                Answer(0x0056_e810, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_90c0, components::ni_t_map_base_construct(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(0x0058_9190, components::ni_t_map_base_destruct(Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x00aa_10f0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_91c0, components::ni_t_map_base_construct_2(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(
        0x0058_9290,
        components::ni_t_map_base_destruct_2(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x00aa_10f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_92c0, components::ni_t_map_base_construct_3(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(
        0x0058_9390,
        components::ni_t_map_base_destruct_3(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x00aa_10f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00435470() {
    Diff::new(entry!(0x0043_5470, components::extradataobjects_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0043_54a0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0043_54a0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_55c0, components::extra_multi_bound_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0043_55f0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0043_55f0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0043_5710, components::extra_multi_bound_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0043_5740, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0043_5740, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0043_59c0, components::extra_dropped_item_list_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0043_59f0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0043_59f0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0043_5a90, components::extra_saved_animation_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0043_5ac0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0043_5ac0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0043_5b80, components::extra_saved_havok_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0043_5bb0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0043_5bb0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0043_5cb0, components::extra_friend_hits_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0043_5ce0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0043_5ce0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0043_5f50, components::extradataobjects_destruct_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0043_5f80, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0043_5f80, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_6150, components::extradataobjects_destruct_4(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0043_6180, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0043_6180, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_6270, components::extradataobjects_destruct_5(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0043_62a0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0043_62a0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_6390, components::extradataobjects_destruct_6(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0043_63c0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0043_63c0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_64b0, components::extradataobjects_destruct_7(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0043_64e0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0043_64e0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_65d0, components::extradataobjects_destruct_8(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0043_6600, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0043_6600, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_66f0, components::extradataobjects_destruct_9(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0043_6720, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0043_6720, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_6af0, components::extradataobjects_destruct_10(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0043_6bb0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0043_6bb0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_6d50, components::extra_faction_changes_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0043_6d80, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0043_6d80, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn conditions_from_004374e0() {
    Diff::new(entry!(0x0043_74e0, components::extra_say_topic_info_once_a_day_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0043_75c0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0043_75c0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0043_77c0, components::extra_water_zone_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0043_77f0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0043_77f0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0043_79a0, components::extradataobjects_construct_20(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Answer(0x0040_ec80, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x10),
                    Region(1, 0x10),
                    Answer(0x0040_ec80, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_7a60, components::extradataobjects_destruct_11(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0043_7a90, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0043_7a90, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_7ce0, components::extra_follower_swim_breadcrumbs_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0043_7d10, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0043_7d10, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0043_b640, components::kf_model_kf_model(Ptr, u32, Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x14),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x0063_3c90, &[Sample(3), Sample(4)]),
                    Answer(0x0066_b0d0, &[Sample(7)]),
                    Answer(0x0044_a670, &[Sample(8)]),
                    Answer(0x0040_1000, &[Sample(9)]),
                    Answer(0x0040_6d30, &[Sample(10)]),
                    Answer(0x004e_eb60, &[Sample(12)]),
                    Answer(0x0043_b7e0, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x14),
                    Set32(Member(0, 4), Zero),
                    Answer(0x0063_3c90, &[Sample(3), Sample(4)]),
                    Answer(0x0066_b0d0, &[Sample(7)]),
                    Answer(0x0044_a670, &[Sample(8)]),
                    Answer(0x0040_1000, &[Sample(9)]),
                    Answer(0x0040_6d30, &[Sample(10)]),
                    Answer(0x004e_eb60, &[Sample(12)]),
                    Answer(0x005b_5e40, &[Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_bfe0, components::queued_texture_get_file_index(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0055_b980, &[Bits(1), Sample(2)]),
                    Answer(0x00af_6910, &[Zero]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x0055_b980, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0055_b980, &[Bits(1), Sample(2)]),
                    Answer(0x00af_6910, &[Bits(1)]),
                    Answer(0x0043_c030, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0043_c650,
        components::queued_texture_cancel(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00c3_cb70, &[Sample(3)]),
                Answer(0x0055_b980, &[Bits(1)]),
                Answer(0x0043_c630, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00c3_cb70, &[Sample(3)]),
                Answer(0x0055_b980, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Set32(Global(0x011c_3b3c), Sample(8)),
                Answer(0x00c3_cb70, &[Sample(3)]),
                Answer(0x0055_b980, &[Bits(1), Sample(7)]),
                Answer(0x0043_c630, &[Bits(1)]),
                Answer(0x0043_c100, &[Sample(6)]),
                Answer(0x0044_8f50, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0044_6a60, components::modelloader_query_reference_get_tes_model(Ptr, Ptr, Ptr) -> Ptr)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), Zero, At(2)]), Region(2,0x24), Set32(Member(2,0x20),Zero), Answer(0x0057_1630, &[Sample(4)])], &[Arguments(&[Sample(0), Zero, Zero]), Answer(0x00ec_43fb, &[Zero, Zero])], &[Arguments(&[Sample(0), Bits(4), Zero]), Answer(0x0040_1170, &[Zero]), Answer(0x00ec_43fb, &[Zero, Zero])], &[Arguments(&[Sample(0), Bits(1), Zero]), Answer(0x0040_1170, &[Bits(0x28)]), Answer(0x0052_2d80, &[Sample(6)])], &[Arguments(&[Sample(0), Bits(1), Zero]), Answer(0x0040_1170, &[Zero]), Answer(0x00ec_43fb, &[Bits(1)])], &[Arguments(&[Sample(0), Bits(1), Zero]), Answer(0x0040_1170, &[Zero]), Answer(0x00ec_43fb, &[Zero, Bits(1)]), Answer(0x0048_1110, &[Sample(12)])], &[Arguments(&[Sample(0), Bits(1), At(2)]), Region(2,0x24), Set32(Member(2,0x20),Zero), Answer(0x0040_1170, &[Zero]), Answer(0x00ec_43fb, &[Zero, Bits(1)]), Answer(0x0056_7790, &[Zero]), Answer(0x0048_1110, &[Sample(12)])], &[Arguments(&[Sample(0), Zero, At(2)]), Region(2,0x24), Set32(Member(2,0x20),Bits(1)), Answer(0x00ec_43fb, &[Zero, Bits(1)]), Answer(0x0056_7790, &[Bits(1)]), Answer(0x0040_1170, &[Zero]), Answer(0x0048_1110, &[Sample(12)])], &[Arguments(&[Sample(0), Bits(1), At(2)]), Region(2,0x24), Set32(Member(2,0x20),Zero), Answer(0x0040_1170, &[Zero, Bits(0x2a)]), Answer(0x00ec_43fb, &[Zero, Bits(1)]), Answer(0x0056_7790, &[Bits(1)]), Answer(0x005f_0cc0, &[Sample(11)]), Answer(0x0048_1110, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(0x0044_ae20, components::modelloader_clear(u8, Ptr)))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[Arguments(&[Bits(1), At(1)]), Region(1, 1)],
                &[Arguments(&[Zero, At(1)]), Region(1, 1)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0044_ae60,
        components::modelloader_clear_2(u8, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Bits(1), At(1)]), Region(1, 1)],
            &[Arguments(&[Zero, At(1)]), Region(1, 1)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_aea0,
        components::modelloader_clear_3(u8, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Bits(1), At(1)]), Region(1, 1)],
            &[Arguments(&[Zero, At(1)]), Region(1, 1)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_af30,
        components::modelloader_clear_4(u8, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Bits(1), At(1)]), Region(1, 1)],
            &[Arguments(&[Zero, At(1)]), Region(1, 1)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_af70,
        components::modelloader_clear_5(u8, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Bits(1), At(1)]), Region(1, 1)],
            &[Arguments(&[Zero, At(1)]), Region(1, 1)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_afb0,
        components::modelloader_clear_6(u8, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[Bits(1), At(1)]), Region(1, 1)],
            &[Arguments(&[Zero, At(1)]), Region(1, 1)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0044_de40,
        components::map_marker_data_set_visible(Ptr, bool)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0xd)],
            &[Arguments(&[At(0), Zero]), Region(0, 0xd)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_0044de80() {
    Diff::new(entry!(
        0x0044_de80,
        components::map_marker_data_set_travel_loc(Ptr, bool)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0xd)],
            &[Arguments(&[At(0), Zero]), Region(0, 0xd)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0045_1110, components::tes_test_get_interior_cell(Ptr, Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Zero]),
                    Answer(0x005f_36f0, &[Bits(0x200)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 8),
                    Region(7, 4),
                    Region(0, 0x2c),
                    Region(10, 4),
                    Set32(Member(7, 0), Bits(0xefff_fffa)),
                    Set32(Member(0, 0x24), Bits(0x77f8_0000)),
                    Set32(Member(10, 0), Bits(0xffff_fffa)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Answer(0x005f_36f0, &[Zero]),
                    Answer(0x0040_6d90, &[Bits(0x8000_0000), Zero]),
                    Answer(0x0043_d4d0, &[At(7), At(10)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 8),
                    Region(7, 4),
                    Region(0, 0x2c),
                    Region(10, 4),
                    Region(13, 4),
                    Set32(Member(7, 0), Bits(0xefff_fffa)),
                    Set32(Member(0, 0x24), Bits(0x77f8_0000)),
                    Set32(Member(10, 0), Bits(0xffff_fffa)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(13, 0), Bits(0x8000_0000)),
                    Answer(0x005f_36f0, &[Zero]),
                    Answer(0x0040_6d90, &[Zero, Zero]),
                    Answer(0x0043_d4d0, &[At(7), At(10), At(13)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 8),
                    Region(7, 4),
                    Region(0, 0x2c),
                    Region(10, 4),
                    Region(13, 4),
                    Set32(Member(7, 0), Bits(0xefff_fffa)),
                    Set32(Member(0, 0x24), Bits(0x77f8_0000)),
                    Set32(Member(10, 0), Bits(0xffff_fffa)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(13, 0), Zero),
                    Answer(0x005f_36f0, &[Zero]),
                    Answer(0x0040_6d90, &[Zero, Zero]),
                    Answer(0x0043_d4d0, &[At(7), At(10), At(13)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 8),
                    Region(7, 4),
                    Region(0, 0x2c),
                    Region(10, 4),
                    Region(13, 4),
                    Region(15, 4),
                    Set32(Member(7, 0), Bits(0xefff_fffa)),
                    Set32(Member(0, 0x24), Bits(0x37f8_0000)),
                    Set32(Member(10, 0), Bits(0xffff_fffa)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(13, 0), Bits(0x4000_0000)),
                    Answer(0x005f_36f0, &[Zero]),
                    Answer(0x0040_6d90, &[Bits(0x8000_0000), Bits(0x4000_0000)]),
                    Answer(0x0043_d4d0, &[At(7), At(10), At(13), At(15)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_1900, components::tes_query_grid_cell_array_get(Ptr, i32, i32) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Zero]),
                    Region(3, 4),
                    Region(0, 0x2c),
                    Region(6, 4),
                    Region(9, 4),
                    Region(11, 4),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(0, 0x24), Bits(0x7fff_fffe)),
                    Set32(Member(6, 0), Bits(4)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(9, 0), Bits(0x8000_0003)),
                    Set32(Member(11, 0), Bits(3)),
                    Answer(0x0043_d4d0, &[At(3), At(6), At(9), At(11)]),
                    Answer(0x004f_d3e0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x4000_0000), Zero]),
                    Region(3, 4),
                    Region(0, 0x2c),
                    Region(6, 4),
                    Region(9, 4),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(0, 0x24), Bits(0x7fff_fffe)),
                    Set32(Member(6, 0), Bits(4)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(9, 0), Bits(0x8000_0003)),
                    Answer(0x0043_d4d0, &[At(3), At(6), At(9)]),
                    Answer(0x004f_d3e0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x4000_0000), Zero]),
                    Region(3, 4),
                    Region(0, 0x2c),
                    Region(6, 4),
                    Region(9, 4),
                    Region(11, 4),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(0, 0x24), Bits(0x7fff_fffe)),
                    Set32(Member(6, 0), Bits(4)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(9, 0), Bits(0xc000_0003)),
                    Set32(Member(11, 0), Bits(0x8000_0003)),
                    Answer(0x0043_d4d0, &[At(3), At(6), At(9), At(11)]),
                    Answer(0x004f_d3e0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xc000_0000), Zero]),
                    Region(3, 4),
                    Region(0, 0x2c),
                    Region(6, 4),
                    Region(9, 4),
                    Region(11, 4),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(0, 0x24), Bits(0x7fff_fffe)),
                    Set32(Member(6, 0), Bits(4)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(9, 0), Bits(0xc000_0003)),
                    Set32(Member(11, 0), Bits(0x8000_0003)),
                    Answer(0x0043_d4d0, &[At(3), At(6), At(9), At(11)]),
                    Answer(0x004f_d3e0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xc000_0000), Bits(0x8000_0000)]),
                    Region(3, 4),
                    Region(0, 0x2c),
                    Region(6, 4),
                    Region(9, 4),
                    Region(11, 4),
                    Region(14, 4),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(0, 0x24), Bits(0x7fff_fffe)),
                    Set32(Member(6, 0), Bits(4)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(9, 0), Bits(0xc000_0003)),
                    Set32(Member(11, 0), Bits(0x8000_0003)),
                    Set32(Member(14, 0), Zero),
                    Answer(0x0043_d4d0, &[At(3), At(6), At(9), At(11)]),
                    Answer(0x004b_a490, &[At(14)]),
                    Answer(0x004f_d3e0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xc000_0000), Bits(0x8000_0000)]),
                    Region(3, 4),
                    Region(0, 0x2c),
                    Region(6, 4),
                    Region(9, 4),
                    Region(11, 4),
                    Region(14, 4),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(0, 0x24), Bits(0x7fff_fffe)),
                    Set32(Member(6, 0), Bits(4)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(9, 0), Bits(0xc000_0003)),
                    Set32(Member(11, 0), Bits(0x8000_0003)),
                    Set32(Member(14, 0), Bits(0x800)),
                    Answer(0x0043_d4d0, &[At(3), At(6), At(9), At(11)]),
                    Answer(0x004b_a490, &[At(14)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xc000_0000), Zero]),
                    Region(3, 4),
                    Region(0, 0x2c),
                    Region(6, 4),
                    Region(9, 4),
                    Region(11, 4),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(0, 0x24), Bits(0x7fff_fffe)),
                    Set32(Member(6, 0), Bits(4)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(9, 0), Bits(0xc000_0003)),
                    Set32(Member(11, 0), Bits(0x8000_0003)),
                    Set32(Global(0x011c_3f2c), Sample(18)),
                    Answer(0x0043_d4d0, &[At(3), At(6), At(9), At(11)]),
                    Answer(0x004f_d3e0, &[Bits(0x800), Sample(17)]),
                    Answer(0x0046_1c20, &[Sample(19)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_aca0, components::biped_anim_biped_anim(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Bits(1)]),
                    Region(0, 0x2b4),
                    Answer(0x0040_3d30, &[Sample(3), Sample(4)]),
                    Answer(0x004a_ad00, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0x2b4),
                    Answer(0x0040_3d30, &[Sample(3), Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_bfa0, components::bipedanim_test_setting_pair_first() -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 1),
                    Region(2, 1),
                    Set8(Member(0, 0), Bits(1)),
                    Answer(0x0040_8d60, &[At(0), At(2)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 1),
                    Set8(Member(0, 0), Zero),
                    Answer(0x0040_8d60, &[At(0)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_e8a0, components::bipedanim_test_p_part(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(1)),
                    Answer(0x004a_e8f0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_ee60,
        components::ni_pointer_invoke_queued_file_assign(Ptr, u32, u32, Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2), At(3), Zero]),
                Region(3, 4),
                Set32(Member(3, 0), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Bits(1)]),
                Region(3, 4),
                Region(0, 0x44),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x40), Zero),
                Answer(0x006f_74f0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Bits(1)]),
                Region(3, 4),
                Region(0, 0x44),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x40), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(8)),
                Answer(0x0044_50c0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004d_c5c0,
        components::renderer_invoke_menu_scene_graph()
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x0087_8610, &[Sample(1)]),
                Answer(0x0066_b0d0, &[Sample(2)]),
            ],
            &[
                Arguments(&[]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004d_c650,
        components::renderer_invoke_menu_3d_scene_graph()
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x0087_8610, &[Sample(1)]),
                Answer(0x0066_b0d0, &[Sample(2)]),
            ],
            &[
                Arguments(&[]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_cdf0, components::renderer_query_array_count(Ptr, u32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(0xc000_0000)]),
                    Answer(0x0065_8930, &[Bits(0x8000_0001)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x4000_0004)]),
                    Region(0, 0xc),
                    Region(3, 0x14),
                    Set32(Member(0, 8), At(3)),
                    Answer(0x0065_8930, &[Bits(0x8000_0005)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_65d0, components::tes_water_system_enable_water_system(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 1),
                    Set8(Global(0x011a_d86e), Sample(1)),
                    Set8(Global(0x0118_9624), Zero),
                    Set8(Member(3, 0), Zero),
                    Answer(0x0040_8d60, &[At(3)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set8(Global(0x011a_d86e), Sample(1)),
                    Set8(Global(0x0118_9624), Bits(0x80)),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 1),
                    Set8(Global(0x011a_d86e), Sample(1)),
                    Set8(Global(0x0118_9624), Zero),
                    Set8(Member(3, 0), Bits(1)),
                    Answer(0x0040_8d60, &[At(3)]),
                    Answer(0x004e_6370, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_8000, components::teswater_read_global()))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_7c28), Bits(1)),
                    Answer(0x004d_ef90, &[Sample(1)]),
                    Answer(0x0066_b0d0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_7c28), Zero),
                    Answer(0x0066_b0d0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_9630, components::image_space_modifier_instance_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0052_95c0, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0052_95c0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0052_9660, components::image_space_modifier_instance_form_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0052_9690, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0052_9690, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0052_a010, components::image_space_modifier_instance_dof_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0052_a650, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0052_a650, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0052_a300, components::image_space_modifier_instance_rb_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0052_a650, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0052_a650, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn conditions_from_0052a620() {
    Diff::new(entry!(0x0052_a620, components::image_space_modifier_instance_drb_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0052_a650, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0052_a650, &[Sample(2)])]], false).run().assert_same();
    Diff::new(
        entry!(0x0052_a8f0, components::imagespacemodifierinstance_destruct(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0052_a040, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0052_a040, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0053_a550, components::tesland_query_cell_get_world_space(Ptr) -> f32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Global(0x0102_dcc4), Sample(1)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0054_ddd0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Global(0x0102_dcc4), Sample(1)),
                    Set32(Member(0, 0x20), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Global(0x0102_dcc4), Sample(1)),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x0054_ddd0, &[Bits(1)]),
                    Answer(0x009a_1260, &[Sample(4)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0053_f120, components::tesland_query_node_first_geometry(Ptr, Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x2c),
                    Set32(Member(0, 0x28), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x2c),
                    Region(2, 4),
                    Region(1, 0x1c),
                    Region(3, 0x14),
                    Set32(Member(0, 0x28), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(1, 0x18), Bits(4)),
                    Set32(Member(3, 0x10), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x3431_0000)]),
                    Region(0, 0x2c),
                    Region(2, 4),
                    Set32(Member(0, 0x28), At(2)),
                    Set32(Member(2, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x2c),
                    Region(2, 4),
                    Region(1, 0x1c),
                    Region(3, 0x14),
                    Set32(Member(0, 0x28), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(1, 0x18), Bits(4)),
                    Set32(Member(3, 0x10), Bits(0x4000_0000)),
                    Answer(0x0045_bc00, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0054_44c0, components::tesobjectcell_query_world_space_flag_80000(Ptr) -> u8),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Answer(0x0042_5fd0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_ddd0, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_ddd0, &[Bits(1)]),
                Answer(0x0058_6230, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0054_4520, components::tesobjectcell_query_world_space_flag_4_c_2(Ptr) -> u8),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Zero),
                Answer(0x0042_5fd0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Zero),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_ddd0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Zero),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_ddd0, &[Bits(1)]),
                Answer(0x0058_6210, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_4600, components::tesobjectcell_query_p_cell_data(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4c),
                    Answer(0x0042_5fd0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x0042_5fd0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0054_4c90,
        components::tes_object_cell_set_data_coord(Ptr, i32, i32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0042_5fd0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(4, 8),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_45d0, &[At(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_45d0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_5b30, components::tesobjectcell_query_node_allocate(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xd8),
                    Set32(Member(0, 0xd4), Zero),
                    Answer(0x0042_5fd0, &[Zero]),
                    Answer(0x0054_ddd0, &[Sample(6)]),
                    Answer(0x0058_31d0, &[Sample(7)]),
                    Answer(0x0066_b0d0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xd8),
                    Set32(Member(0, 0xd4), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xd8),
                    Set32(Member(0, 0xd4), Zero),
                    Answer(0x0042_5fd0, &[Bits(1)]),
                    Answer(0x00aa_13e0, &[Zero]),
                    Answer(0x0066_b0d0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xd8),
                    Set32(Member(0, 0xd4), Zero),
                    Answer(0x0042_5fd0, &[Bits(1)]),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x00c5_a9d0, &[Sample(4)]),
                    Answer(0x0066_b0d0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0054_5c10,
        components::tesobjectcell_call_member_global_table_entry(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd8),
                Set32(Member(0, 0xd4), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd8),
                Set32(Member(0, 0xd4), Bits(1)),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(7)]),
                Answer(0x0054_ddd0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd8),
                Set32(Member(0, 0xd4), Bits(1)),
                Answer(0x0042_5fd0, &[Bits(1)]),
                Answer(0x0045_0b80, &[Sample(3)]),
                Answer(0x0045_4b30, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(7)]),
                Answer(0x0054_ddd0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd8),
                Set32(Member(0, 0xd4), Bits(1)),
                Answer(0x0042_5fd0, &[Bits(1)]),
                Answer(0x0045_0b80, &[Sample(3), Sample(5)]),
                Answer(0x0045_4b30, &[Bits(1)]),
                Answer(0x00b5_ddf0, &[Sample(6)]),
                Answer(0x0066_b0d0, &[Sample(7)]),
                Answer(0x0054_ddd0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd8),
                Set32(Member(0, 0xd4), Bits(1)),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(7)]),
                Answer(0x0054_ddd0, &[Bits(1), Sample(9)]),
                Answer(0x0058_3270, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_6a40, components::tes_object_cell_get_owner(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0046_10d0, &[Sample(1)]),
                    Answer(0x0041_8660, &[Zero]),
                    Answer(0x0054_6c20, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0046_10d0, &[Sample(1)]),
                    Answer(0x0041_8660, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0046_10d0, &[Sample(1)]),
                    Answer(0x0041_8660, &[Zero]),
                    Answer(0x0054_6c20, &[Bits(1)]),
                    Answer(0x0054_6a90, &[Zero]),
                    Answer(0x0096_11e0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0054_6c20, components::tesobjectcell_query_cell_extra_data_list(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0046_10d0, &[Sample(1)]),
                Answer(0x0042_1c30, &[Zero]),
                Answer(0x0054_ddd0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0046_10d0, &[Sample(1)]),
                Answer(0x0042_1c30, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0046_10d0, &[Sample(1)]),
                Answer(0x0042_1c30, &[Zero]),
                Answer(0x0054_ddd0, &[Bits(1), Sample(4)]),
                Answer(0x0045_8400, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_6ee0, components::tesobjectcell_test_actor_base_get_faction_rank_3(Ptr, Ptr) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x0054_6a40, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x0054_6a40, &[Bits(1)]), Answer(0x00ec_43fb, &[Zero, Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x0054_6a40, &[Bits(1)]), Answer(0x00ec_43fb, &[Bits(1)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x0054_6a40, &[Bits(1)]), Answer(0x00ec_43fb, &[Zero, Bits(1), Zero]), Answer(0x0054_6ac0, &[Sample(5)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x0054_6a40, &[Bits(1)]), Answer(0x00ec_43fb, &[Zero, Bits(1), Bits(1)]), Answer(0x0054_6ac0, &[Sample(5)]), Answer(0x0047_d680, &[Sample(7)])]], false).run().assert_same();
    Diff::new(entry!(0x0054_7110, components::tes_object_cell_get_region_list(Ptr, bool) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0042_5fd0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0042_5fd0, &[Zero]),
                    Answer(0x0041_bce0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0042_5fd0, &[Zero]),
                    Answer(0x0041_bce0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0042_5fd0, &[Zero]),
                    Answer(0x0041_bce0, &[Zero]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x0041_bbd0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0042_5fd0, &[Zero]),
                    Answer(0x0041_bce0, &[Zero]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x004f_6320, &[Sample(5)]),
                    Answer(0x0041_bbd0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0054_7440,
        components::tesobjectcell_update_world_space_water_height(Ptr, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x54),
                Set32(Global(0x0101_7d00), Sample(4)),
                Answer(0x0054_ddd0, &[Bits(1)]),
                Answer(0x0045_36e0, &[Sample(3)]),
                Answer(0x0040_eb10, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x54),
                Answer(0x0054_ddd0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x54),
                Set32(Global(0x0101_7d00), Sample(4)),
                Set32(Global(0x0101_6970), Sample(6)),
                Answer(0x0054_ddd0, &[Bits(0x8000_0000)]),
                Answer(0x0045_36e0, &[Sample(3)]),
                Answer(0x0040_eb10, &[Bits(0x80)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_75b0, components::tesobjectcell_query_cell_flag_80(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0042_5fd0, &[Bits(1)]),
                    Answer(0x0045_4b10, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0042_5fd0, &[Zero]),
                    Answer(0x0054_ddd0, &[Sample(5)]),
                    Answer(0x0058_5fe0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0042_5fd0, &[Bits(1)]),
                    Answer(0x0045_4b10, &[Bits(1)]),
                    Answer(0x0046_10d0, &[Sample(3)]),
                    Answer(0x0041_c260, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00547610() {
    Diff::new(
        entry!(0x0054_7610, components::tesobjectcell_query_cell_extra_data_list_2(Ptr) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0042_5fd0, &[Bits(1)]),
                Answer(0x0046_10d0, &[Sample(2)]),
                Answer(0x0041_c460, &[Sample(3)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x0042_5fd0, &[Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0054_7680, components::tesobjectcell_query_world_space_get_cell_form(Ptr) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0054_7650, &[Zero]),
                Answer(0x0042_5fd0, &[Zero, Zero]),
                Answer(0x0054_ddd0, &[Zero]),
                Answer(0x0048_39c0, &[Sample(10)]),
                Answer(0x00ec_43fb, &[Sample(11)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x0054_7650, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0054_7650, &[Zero]),
                Answer(0x0042_5fd0, &[Zero, Zero]),
                Answer(0x0054_ddd0, &[Bits(1), Sample(4)]),
                Answer(0x0058_6020, &[Zero]),
                Answer(0x0048_39c0, &[Sample(10)]),
                Answer(0x00ec_43fb, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0054_7650, &[Zero]),
                Answer(0x0042_5fd0, &[Bits(1), Bits(1)]),
                Answer(0x0045_4b10, &[Zero]),
                Answer(0x0048_39c0, &[Sample(8)]),
                Answer(0x00ec_43fb, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_7770, components::tes_object_cell_get_water_type(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011c_a53c), Zero),
                    Answer(0x0046_10d0, &[Sample(1)]),
                    Answer(0x0041_e130, &[Zero]),
                    Answer(0x0054_ddd0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0046_10d0, &[Sample(1)]),
                    Answer(0x0041_e130, &[Bits(1)]),
                    Answer(0x0040_13e0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011c_a53c), Zero),
                    Answer(0x0046_10d0, &[Sample(1)]),
                    Answer(0x0041_e130, &[Zero]),
                    Answer(0x0054_ddd0, &[Bits(1)]),
                    Answer(0x0058_6070, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0046_10d0, &[Sample(1)]),
                    Answer(0x0041_e130, &[Bits(1)]),
                    Answer(0x0040_13e0, &[Bits(1)]),
                    Answer(0x004f_b070, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0046_10d0, &[Sample(1)]),
                    Answer(0x0041_e130, &[Bits(1)]),
                    Answer(0x0040_13e0, &[Bits(1)]),
                    Answer(0x004f_b070, &[Bits(1), Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_77f0, components::tesobjectcell_query_extra_list_get_canopy_mask(Ptr, Ptr, Ptr) -> u32)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0042_5fd0, &[Bits(1)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0042_5fd0, &[Zero]), Answer(0x0046_10d0, &[Sample(4)]), Answer(0x0041_c580, &[Sample(5)])]], false).run().assert_same();
    Diff::new(entry!(0x0055_8e20, components::tesobjectcell_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_9020, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_9020, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_8e50, components::tesobjectcell_destruct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_91d0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_91d0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_9870, components::tesobjectcell_destruct_6(Ptr, u32) -> Ptr))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_8f80, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_8f80, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_98a0, components::tesobjectcell_destruct_7(Ptr, u32) -> Ptr))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_9080, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_9080, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_98d0, components::tesobjectcell_destruct_8(Ptr, u32) -> Ptr))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_9230, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_9230, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_9940, components::ni_t_array_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_9460, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_9460, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_9970, components::tesobjectcell_destruct_9(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0054_22b0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0054_22b0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_99a0, components::tesobjectcell_destruct_10(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_96a0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_96a0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_99d0, components::tesobjectcell_destruct_11(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_96e0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_96e0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_9cf0, components::tesobjectcell_destruct_12(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_9d90, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_9d90, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_9e20, components::tesobjectcell_destruct_14(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_9df0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_9df0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_9e80, components::tesobjectcell_destruct_15(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_9f90, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_9f90, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_0055a130() {
    Diff::new(entry!(0x0055_a130, components::tesobjectcell_destruct_16(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0055_9ff0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0055_9ff0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_d3b0, components::tesobjectrefr_test_in_order(Ptr, Ptr) -> bool))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                    Answer(0x005d_43c0, &[Sample(2), Sample(4)]),
                    Answer(0x0042_16f0, &[Sample(3)]),
                    Answer(0x0042_1720, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(1)),
                    Answer(0x005d_43c0, &[Sample(2), Sample(4)]),
                    Answer(0x0042_16f0, &[Zero]),
                    Answer(0x0042_1720, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                    Answer(0x005d_43c0, &[Sample(2), Sample(4)]),
                    Answer(0x0042_16f0, &[Zero]),
                    Answer(0x0042_1720, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_f880, components::tesobjectrefr_query_in_order_2(Ptr) -> u16))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0043_fcd0, &[Bits(1)]),
                    Answer(0x0043_b230, &[Zero]),
                    Answer(0x0055_fdb0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0043_fcd0, &[Zero]),
                    Answer(0x0055_fdb0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0043_fcd0, &[Bits(1)]),
                    Answer(0x0043_b230, &[Bits(1), Sample(3)]),
                    Answer(0x0065_3270, &[Sample(4)]),
                    Answer(0x0055_fdb0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0055_f900,
        components::tesobjectrefr_invoke_minus_one_float(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0101_2054), Sample(5)),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x0043_b230, &[Zero]),
                Answer(0x0055_fe70, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0101_2054), Sample(5)),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x0055_fe70, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0101_2054), Sample(5)),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x0043_b230, &[Bits(1), Sample(3)]),
                Answer(0x0065_3270, &[Sample(4)]),
                Answer(0x0055_fe70, &[Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0056_3650,
        components::tes_object_refr_save_animation(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x0101_2054), Sample(9)),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x0043_b230, &[Zero]),
                Answer(0x005d_43c0, &[Sample(6)]),
                Answer(0x0042_28f0, &[Sample(7)]),
                Answer(0x0086_5e70, &[Sample(8)]),
                Answer(0x0056_3f30, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x0101_2054), Sample(9)),
                Answer(0x0043_fcd0, &[Zero]),
                Answer(0x005d_43c0, &[Sample(6)]),
                Answer(0x0042_28f0, &[Sample(7)]),
                Answer(0x0086_5e70, &[Sample(8)]),
                Answer(0x0056_3f30, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x0101_2054), Sample(9)),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x0043_b230, &[Bits(1), Sample(4)]),
                Answer(0x0065_3270, &[Sample(5)]),
                Answer(0x005d_43c0, &[Sample(6)]),
                Answer(0x0042_28f0, &[Sample(7)]),
                Answer(0x0086_5e70, &[Sample(8)]),
                Answer(0x0056_3f30, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_9160, components::tes_object_refr_get_lock(Ptr) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(2, 4),
                    Set32(Member(2, 0), Bits(1)),
                    Answer(0x0056_9140, &[Zero, Sample(4)]),
                    Answer(0x0056_8e50, &[At(2)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x0056_9140, &[Bits(1)])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0056_9140, &[Zero]),
                    Answer(0x0056_8e50, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0056_e420, components::bhk_phantom_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00c9_f3b0, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00c9_f3b0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_e460, components::bhk_shape_phantom_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00c9_eb30, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00c9_eb30, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0056_e4b0, components::bhk_simple_shape_phantom_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00c9_eec0, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00c9_eec0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0056_e5e0, components::bhk_aabb_phantom_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00c9_f530, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00c9_f530, &[Sample(2)])]], false).run().assert_same();
    Diff::new(
        entry!(0x0056_e740, components::bhk_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00c8_4c50, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00c8_4c50, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0056_e780, components::bhk_sphere_rep_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00ca_0540, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00ca_0540, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0056_e7c0, components::bhk_convex_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00c9_fb00, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00c9_fb00, &[Sample(2)])]], false).run().assert_same();
    Diff::new(
        entry!(0x0056_e920, components::bhk_box_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00c9_fd70, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00c9_fd70, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0056_e950, components::bhk_sphere_shape_bhk_sphere_shape(Ptr, f32, u8) -> Ptr),
    )
    .family_with_doubles(&engine_typed::forms::FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 4),
                Set32(Global(0x0126_8280), Sample(5)),
                Answer(0x0056_e690, &[Sample(3)]),
                Answer(0x004a_3e90, &[Sample(6)]),
                Answer(0x0056_ea00, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 4),
                Set32(Global(0x0126_8280), Sample(5)),
                Answer(0x0056_e690, &[Sample(3)]),
                Answer(0x0056_ea00, &[Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0057_3050,
        components::tesobjectrefr_invoke_in_order_2(Ptr, u32, u8)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_e8c0, &[Bits(1)]),
                Answer(0x0043_05f0, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0042_e8c0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00573090() {
    Diff::new(entry!(0x0057_3090, components::tes_object_refr_get_dismembered(Ptr, u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x005d_43c0, &[Sample(2)]),
                    Answer(0x0042_e8c0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x005d_43c0, &[Sample(2)]),
                    Answer(0x0042_e8c0, &[Bits(1)]),
                    Answer(0x0043_03e0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_30d0, components::tesobjectrefr_query_in_order_4(Ptr) -> i32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x005d_43c0, &[Sample(1)]),
                    Answer(0x0042_e8c0, &[Bits(1)]),
                    Answer(0x0044_edb0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x005d_43c0, &[Sample(1)]),
                    Answer(0x0042_e8c0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_3110, components::tes_object_refr_get_last_hit_limb(Ptr) -> i32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x005d_43c0, &[Sample(1)]),
                    Answer(0x0042_e8c0, &[Bits(1)]),
                    Answer(0x0096_11e0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x005d_43c0, &[Sample(1)]),
                    Answer(0x0042_e8c0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_5ca0, components::tes_object_refr_get_space(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(1)),
                    Answer(0x0054_ddd0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Zero),
                    Answer(0x005d_43c0, &[Sample(3)]),
                    Answer(0x0041_d460, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(1)),
                    Answer(0x0054_ddd0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Zero),
                    Answer(0x005d_43c0, &[Sample(3)]),
                    Answer(0x0041_d460, &[Bits(1)]),
                    Answer(0x0054_ddd0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_6070, components::tesobjectrefr_query_in_order_5(Ptr) -> u8))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0045_2370, &[Bits(1)]),
                    Answer(0x0047_5400, &[Zero]),
                    Answer(0x0057_60e0, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x0045_2370, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0045_2370, &[Bits(0x80)]),
                    Answer(0x0047_5400, &[Bits(1)]),
                    Answer(0x0057_6100, &[Sample(4)]),
                    Answer(0x0057_60e0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0045_2370, &[Bits(0x80)]),
                    Answer(0x0047_5400, &[Bits(1)]),
                    Answer(0x0057_6100, &[Sample(4)]),
                    Answer(0x0057_60e0, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0057_6260, components::tes_object_refr_get_inventory_item(Ptr, u32, u32) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_8520, &[Bits(1)]),
                Answer(0x004d_0650, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_8520, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_7d50, components::tesobjectrefr_query_get_extra_list(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0055_d310, &[Bits(1)]),
                    Answer(0x004b_f220, &[Sample(2)]),
                    Answer(0x0048_39c0, &[Zero]),
                    Answer(0x0042_cde0, &[Zero]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x0055_d310, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0055_d310, &[Bits(1)]),
                    Answer(0x004b_f220, &[Sample(2)]),
                    Answer(0x0048_39c0, &[Bits(1)]),
                    Answer(0x004c_8f30, &[Sample(4)]),
                    Answer(0x0042_cde0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0055_d310, &[Bits(1)]),
                    Answer(0x004b_f220, &[Sample(2)]),
                    Answer(0x0048_39c0, &[Zero]),
                    Answer(0x0042_cde0, &[Bits(1)]),
                    Answer(0x005d_43c0, &[Sample(6)]),
                    Answer(0x0041_aeb0, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_8970, components::tes_object_refr_get_mobile_object_extra(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(4, 0x10),
                    Answer(0x005d_43c0, &[Sample(1), Sample(3)]),
                    Answer(0x0042_e110, &[Bits(1), At(4)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x005d_43c0, &[Sample(1)]),
                    Answer(0x0042_e110, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_9160,
        components::tes_object_refr_update_sound_call_back(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_ede0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x19),
                Set8(Member(2, 0x18), Zero),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_ede0, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x19),
                Set8(Member(2, 0x18), Bits(0x80)),
                Set32(Member(2, 0xc), Bits(1)),
                Set32(Member(2, 0x10), Zero),
                Answer(0x005d_43c0, &[Sample(1), Sample(10)]),
                Answer(0x0042_ede0, &[At(2)]),
                Answer(0x0057_9200, &[Zero]),
                Answer(0x0061_f170, &[Sample(6)]),
                Answer(0x0042_edb0, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x19),
                Set8(Member(2, 0x18), Bits(0x80)),
                Set32(Member(2, 0xc), Zero),
                Set32(Member(2, 0x10), Zero),
                Answer(0x005d_43c0, &[Sample(1), Sample(10)]),
                Answer(0x0042_ede0, &[At(2)]),
                Answer(0x0042_edb0, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x19),
                Set8(Member(2, 0x18), Bits(0x80)),
                Set32(Member(2, 0xc), Zero),
                Set32(Member(2, 0x10), Bits(1)),
                Answer(0x005d_43c0, &[Sample(1), Sample(8), Sample(10)]),
                Answer(0x0042_ede0, &[At(2)]),
                Answer(0x005a_c750, &[Sample(9)]),
                Answer(0x0042_edb0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_a370, components::tesobjectrefr_test_limit(Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0043_7b90, &[Bits(1)])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0043_7b90, &[Zero]),
                    Answer(0x0040_1170, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Answer(0x0043_7b90, &[Zero]),
                    Answer(0x0040_1170, &[Bits(0x1c)]),
                    Answer(0x0047_7ba0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_c370, components::tesobjectrefr_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0057_c3a0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0057_c3a0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_c4a0, components::bs_map_refr_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0057_c780, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0057_c780, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0057_c4d0, components::ni_t_pointer_map_refr_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0057_c8d0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0057_c8d0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0057_c500, components::ni_t_pointer_map_uint_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0057_c9d0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0057_c9d0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0057_ca60, components::tesobjectrefr_destruct_2(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x004b_05b0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x004b_05b0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0057_ca90, components::ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0057_c930, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0057_c930, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_005858b0() {
    Diff::new(entry!(0x0058_58b0, components::tesworldspace_find_in_file_fast(Ptr, Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(1)]),
                    Answer(0x0058_8a90, &[Bits(1)]),
                    Answer(0x0047_1c20, &[Zero]),
                ],
                &[Arguments(&[Zero, Zero]), Answer(0x0058_8a90, &[Bits(1)])],
                &[
                    Arguments(&[Zero, Bits(1)]),
                    Region(2, 0x18),
                    Set32(Member(2, 0x14), Zero),
                    Answer(0x0058_8a90, &[At(2)]),
                    Answer(0x0047_1c20, &[Bits(0x80)]),
                ],
                &[
                    Arguments(&[Zero, Bits(1)]),
                    Region(2, 0x18),
                    Set32(Member(2, 0x14), Bits(0x4000_0000)),
                    Answer(0x0058_8a90, &[At(2)]),
                    Answer(0x0047_1c20, &[Bits(0x80)]),
                    Answer(0x0047_23a0, &[Zero]),
                ],
                &[
                    Arguments(&[Zero, Bits(1)]),
                    Region(2, 0x18),
                    Set32(Member(2, 0x14), Bits(0x4000_0000)),
                    Set8(Global(0x0118_730c), Zero),
                    Answer(0x0058_8a90, &[At(2)]),
                    Answer(0x0047_1c20, &[Bits(0x80)]),
                    Answer(0x0047_23a0, &[Bits(0x80)]),
                    Answer(0x0047_2660, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(2, 0x18),
                    Region(0, 0x10),
                    Set32(Member(2, 0x14), Bits(0x4000_0000)),
                    Set8(Global(0x0118_730c), Zero),
                    Answer(0x0058_8a90, &[At(2)]),
                    Answer(0x0047_1c20, &[Bits(0x80)]),
                    Answer(0x0047_23a0, &[Bits(0x80)]),
                    Answer(0x0047_2660, &[Zero]),
                    Answer(0x008d_8ac0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_9030, components::tesworldspace_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0058_9130, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0058_9130, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_9060, components::tesworldspace_destruct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0058_9230, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0058_9230, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_9090, components::tesworldspace_destruct_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0058_9330, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0058_9330, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_93c0, components::tesworldspace_destruct_4(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0058_9190, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0058_9190, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_93f0, components::tesworldspace_destruct_5(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0058_9290, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0058_9290, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_9420, components::tesworldspace_destruct_6(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0058_9390, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0058_9390, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00435740() {
    Diff::new(entry!(0x0043_5740, components::ni_pointer_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0045_cec0, &[Sample(1)]),
                Answer(0x0040_ecb0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_5ce0, components::hits_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0043_85f0, &[Sample(1)]),
                Answer(0x0040_ecb0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_7dd0, components::extradataobjects_get_offset(Ptr) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x24)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_b200, components::modelloader_get_offset(Ptr, u32) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x224),
                Region(2, 0x14),
                Set32(Member(0, 0x220), At(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_71d0,
        components::bgs_primitive_sphere_set_radii(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 4),
            Answer(0x004a_78e0, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_ddc0,
        components::ni_pointer_call_member_offset(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0066_b0d0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004a_dde0,
        components::ni_pointer_call_member_offset_2(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0066_b0d0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_c210, components::renderer_query_i_adapter() -> i32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x0045_03f0, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_c2b0, components::renderer_query_i_n_patches() -> i32))
        .with_paths(
            &[&[Arguments(&[]), Answer(0x0045_03f0, &[Sample(0)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_cd00, components::renderer_get_step(Ptr, u32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x458),
                Region(2, 0x14),
                Set32(Member(0, 0x454), At(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_3280, components::teswater_test_form_flag_0200(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_32a0, components::teswater_test_form_flag_0800(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_32c0, components::teswater_test_form_flag_8000000(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_32e0, components::teswater_test_form_flag_10000000(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_3300, components::teswater_test_form_flag_40000(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_3c50, components::teswater_test(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_004e3c70() {
    Diff::new(entry!(0x004e_3c70, components::teswater_test_form_flag_80000000(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_3ca0, components::teswater_test_form_flag_20000000(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004e_69e0,
        components::ni_pointer_invoke_offset(u32, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0066_b0d0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004e_6a00,
        components::ni_pointer_invoke_offset_2(u32, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0066_b0d0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004e_6a20,
        components::ni_pointer_invoke_offset_3(u32, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0066_b0d0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004e_6a40,
        components::ni_pointer_invoke_offset_4(u32, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0066_b0d0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x004e_7600, components::teswater_query_setting_near_water_radius(u32) -> u32),
    )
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
    Diff::new(
        entry!(0x004e_7620, components::teswater_query_setting_near_water_points(u32) -> u32),
    )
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
    Diff::new(entry!(0x004e_7640, components::teswater_query_setting_near_water_indoor_tolerance(u32) -> f32)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Sample(0)]), Region(1,4), Answer(0x0040_3e20, &[At(1)])]], true).run().assert_same();
    Diff::new(entry!(0x004e_7660, components::teswater_query_setting_near_water_outdoor_tolerance(u32) -> f32)).family(&CELL_REFS).with_paths(&[&[Arguments(&[Sample(0)]), Region(1,4), Answer(0x0040_3e20, &[At(1)])]], true).run().assert_same();
    Diff::new(entry!(0x004e_a8b0, components::teswater_test_form_flag_0004(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_a8d0, components::teswater_test_form_flag_0008(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_a8f0, components::teswater_test_form_flag_0010(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_a910, components::teswater_test_form_flag_0020(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_a930, components::teswater_test_form_flag_0040(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_bbc0, components::teswater_get_offset(u32, u32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0xc),
                Region(2, 0x14),
                Set32(Member(0, 8), At(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_004ec7e0() {
    Diff::new(entry!(0x004e_c7e0, components::teswater_test_form_flag_0400(u32) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_2460, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0053_e260, components::tesland_get_p_loaded_data(Ptr, i32, i32) -> u8))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4), Bits(0x20)]),
                Region(0, 0x2c),
                Region(3, 0x14),
                Region(4, 0x14),
                Region(5, 0x21),
                Set32(Member(0, 0x28), At(3)),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(4, 0x10), At(5)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_0540, components::tesland_get_offset(Ptr, i32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0xb0),
                Region(2, 0x14),
                Set32(Member(0, 0xac), At(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_0570, components::tesland_get_offset_2(Ptr, i32) -> u32))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0xb4),
                Region(2, 0x14),
                Set32(Member(0, 0xb0), At(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0054_6910,
        components::tesobjectcell_call_member_offset(Ptr, Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0066_b0d0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0054_7650, components::extra_data_list_query_extra_list_get_cell_form(Ptr) -> u32),
    )
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0046_10d0, &[Sample(1)]),
            Answer(0x0041_c360, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_7750,
        components::tesobjectcell_invoke_extra_list_set_cell_form(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0046_10d0, &[Sample(2)]),
            Answer(0x0041_c290, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_97a0, components::tesobjectcell_query_argument(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_6fc0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_a050, components::tesobjectcell_query(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_6fc0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0054_aa60, components::tesobjectcell_query_argument_2(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0045_6fc0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0054_af40,
        components::tesobjectcell_invoke_cell_reference_list(Ptr, u8)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0054_1ac0, &[Sample(2)]),
            Answer(0x0096_04f0, &[Sample(3)]),
            Answer(0x0096_e150, &[Sample(4)]),
            Answer(0x0054_1ae0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_af80,
        components::tesobjectcell_invoke_cell_reference_list_2(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0054_1ac0, &[Sample(1)]),
            Answer(0x0096_04f0, &[Sample(2)]),
            Answer(0x0096_dcb0, &[Sample(3)]),
            Answer(0x0054_1ae0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0054_cee0, components::tes_object_cell_get_first_refr(Ptr) -> Ptr))
        .family(&CELL_REFS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Answer(0x0054_1ac0, &[Sample(1)]),
                Answer(0x0096_04f0, &[At(2)]),
                Answer(0x0054_1ae0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0055_a3b0, components::tesobjectrefr_query_in_order(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0041_8220, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_2d10, components::tesobjectrefr_query_in_order_3(Ptr) -> u8))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0041_b370, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0057_2e10,
        components::tesobjectrefr_invoke_in_order(Ptr, u32)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x005d_43c0, &[Sample(2)]),
            Answer(0x0041_b4b0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_00572e30() {
    Diff::new(entry!(0x0057_2e30, components::tes_object_refr_get_action_ref(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0041_b520, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_b500, components::tesobjectrefr_test_in_order_2(Ptr) -> bool))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_f2d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0057_bd40, components::tesobjectrefr_query_in_order_6(Ptr) -> u32))
        .family(&CELL_REFS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0042_ed30, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_40b0,
        components::tesworldspace_invoke_offset(Ptr)
    ))
    .family(&CELL_REFS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0040_1080, &[Sample(1), Sample(2)]),
            Answer(0x0040_7a90, &[Sample(3), Sample(4), Sample(5), Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0058_7550, components::tes_world_space_get_cell_from_world_coord(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 8),
            Answer(0x0040_6d90, &[Sample(3), Sample(5)]),
            Answer(0x0058_75a0, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}
