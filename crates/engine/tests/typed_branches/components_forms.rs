use super::*;
use engine_typed::forms::{components, FORMS};

#[test]
fn conditions_from_00401930() {
    Diff::new(entry!(0x0040_1930, components::get_sorted_form_count(u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(4)]),
                    Region(2, 0x14),
                    Set32(Global(0x011c_3180), Bits(5)),
                    Set32(Global(0x011c_3184), At(2)),
                ],
                &[
                    Arguments(&[Bits(0x8000_0004)]),
                    Set32(Global(0x011c_3180), Bits(5)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_17e0, components::tes_data_handler_get_addon_node(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(4)]),
                    Region(0, 0x1f4),
                    Region(3, 0x14),
                    Set32(Member(0, 0x1f0), At(3)),
                    Answer(0x0065_8930, &[Bits(5)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(0x4000_0004)]),
                    Answer(0x0065_8930, &[Bits(0x4000_0004)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_1c20, components::tesdatahandler_query_log_message(Ptr, i32, i32, Ptr, u8) -> Ptr)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Zero, Zero, Zero, Zero]), Region(0,0x14), Set32(Member(0,0x10),Zero)], &[Arguments(&[Bits(0x3430_0000), Zero, Zero, Bits(0x8000_0000), Zero]), Answer(0x0058_75a0, &[Zero]), Answer(0x0045_16b0, &[Zero])], &[Arguments(&[At(0), Zero, Zero, Zero, Zero]), Region(0,0x14), Set32(Member(0,0x10),Bits(1)), Answer(0x0058_75a0, &[Zero]), Answer(0x0045_16b0, &[Zero])], &[Arguments(&[At(0), Bits(0x8000), Sample(2), Zero, Zero]), Region(0,0x14), Set32(Member(0,0x10),Bits(1)), Answer(0x005b_5e40, &[Sample(6)])], &[Arguments(&[At(0), Bits(0xffff_8000), Zero, Zero, Zero]), Region(0,0x14), Set32(Member(0,0x10),Bits(1)), Answer(0x0058_75a0, &[Bits(1)])], &[Arguments(&[At(0), Bits(0xffff_8000), Bits(0xffff_8000), Zero, Sample(4)]), Region(0,0x14), Set32(Member(0,0x10),Bits(1)), Answer(0x0058_75a0, &[Zero]), Answer(0x0045_16b0, &[Bits(1)])], &[Arguments(&[At(0), Bits(0xffff_8000), Bits(0xffff_8000), Zero, Bits(1)]), Region(0,0x14), Set32(Member(0,0x10),Bits(1)), Answer(0x0058_75a0, &[Zero]), Answer(0x0045_16b0, &[Zero]), Answer(0x0046_1330, &[Sample(9)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0046_f280,
        components::tes_data_handler_enum_references_close_to_point(
            Ptr, u32, u32, f32, u32, f32, u32, u32
        )
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[
                Sample(0),
                Zero,
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
                Sample(6),
                Sample(7),
            ])],
            &[Arguments(&[
                Sample(0),
                Bits(1),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
                Zero,
                Sample(7),
            ])],
            &[
                Arguments(&[
                    Sample(0),
                    Bits(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Bits(1),
                    Sample(7),
                ]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_ddd0, &[Zero]),
            ],
            &[
                Arguments(&[
                    Sample(0),
                    Bits(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Bits(1),
                    Sample(7),
                ]),
                Answer(0x0042_5fd0, &[Bits(1)]),
                Answer(0x0054_da20, &[Sample(11)]),
            ],
            &[
                Arguments(&[
                    Sample(0),
                    Bits(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Bits(1),
                    Sample(7),
                ]),
                Answer(0x0042_5fd0, &[Zero]),
                Answer(0x0054_ddd0, &[Bits(1)]),
                Answer(0x0058_85f0, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_1c50, components::tesfile_clear(Ptr, bool)))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x3ec)],
                &[Arguments(&[At(0), Zero]), Region(0, 0x3ec)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_1d00,
        components::tesfile_clear_flag_bit_4(Ptr, bool)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x3ec)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x3ec)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_1d90,
        components::tesfile_clear_flag_active(Ptr, bool)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x3ec)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x3ec)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_1e10,
        components::tesfile_clear_flag_bit_40(Ptr, bool)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x3ec)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x3ec)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_2bc0, components::tes_file_read_form_header(Ptr) -> bool))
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
                    Set32(Member(0, 0x10), Bits(1)),
                    Answer(0x00b0_0650, &[Zero]),
                    Answer(0x0040_3d30, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x244),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set32(Member(0, 0x240), Zero),
                    Set32(Global(0x0118_7020), Zero),
                    Answer(0x00b0_0650, &[Bits(0x18)]),
                    Answer(0x0040_1680, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x244),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set32(Member(0, 0x240), Zero),
                    Set32(Global(0x0118_7020), Zero),
                    Answer(0x00b0_0650, &[Bits(0x18)]),
                    Answer(0x0040_1680, &[Bits(1)]),
                    Answer(0x0047_0650, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40d),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set32(Member(0, 0x240), Bits(1)),
                    Set32(Global(0x0118_7020), Zero),
                    Set32(Global(0x0118_73c8), Zero),
                    Set32(Member(0, 0x400), Zero),
                    Answer(0x00b0_0650, &[Bits(0x18)]),
                    Answer(0x0040_1680, &[Zero]),
                    Answer(0x0048_4b40, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40d),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set32(Member(0, 0x240), Bits(1)),
                    Set32(Global(0x0118_7020), Zero),
                    Set32(Global(0x0118_73c8), Zero),
                    Set32(Member(0, 0x400), Bits(1)),
                    Answer(0x00b0_0650, &[Bits(0x18)]),
                    Answer(0x0040_1680, &[Zero]),
                    Answer(0x0047_1a10, &[Zero]),
                    Answer(0x0048_4b40, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x404),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set32(Member(0, 0x240), Bits(1)),
                    Set32(Global(0x0118_7020), Zero),
                    Set32(Global(0x0118_73c8), Zero),
                    Set32(Member(0, 0x400), Bits(1)),
                    Answer(0x00b0_0650, &[Bits(0x18)]),
                    Answer(0x0040_1680, &[Zero]),
                    Answer(0x0047_1a10, &[Bits(1)]),
                    Answer(0x0047_3250, &[Sample(12)]),
                    Answer(0x0048_4b40, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x404),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set32(Member(0, 0x240), Bits(1)),
                    Set32(Global(0x0118_7020), Zero),
                    Set32(Global(0x0118_73c8), Zero),
                    Set32(Member(0, 0x400), Bits(1)),
                    Answer(0x00b0_0650, &[Bits(0x18)]),
                    Answer(0x0040_1680, &[Zero]),
                    Answer(0x0047_1a10, &[Bits(1)]),
                    Answer(0x0047_3250, &[Sample(12)]),
                    Answer(0x0048_4b40, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_3490,
        components::tesfile_call_member_list_remove_head(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0047_32d0, &[Bits(1)]),
                Answer(0x0063_f7b0, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[Arguments(&[Sample(0)]), Answer(0x0047_32d0, &[Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_3d20,
        components::tesfile_clear_flag_registered(Ptr, bool)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x3ec)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x3ec)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_4500, components::ni_t_pointer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0047_45d0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0047_45d0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(
        entry!(0x0047_4530, components::ni_t_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0047_46d0, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0047_46d0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_47c0, components::ni_t_map_base_pointer_allocator_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0047_4630, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0047_4630, &[Sample(2)])]], false).run().assert_same();
    Diff::new(
        entry!(0x0047_47f0, components::ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0047_4730, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0047_4730, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_59a0, components::bgsdestructibleobjectform_query_c_num_stages(Ptr, i32) -> u32)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), Zero]), Answer(0x0047_5400, &[Zero])], &[Arguments(&[Sample(0), Bits(u32::MAX)]), Answer(0x0047_5400, &[Bits(0x8000_0000)])], &[Arguments(&[Sample(0), Bits(0x7fff_ffff)]), Region(2,8), Region(3,5), Set32(Member(2,4),At(3)), Set8(Member(3,4),Bits(0xff)), Answer(0x0047_5400, &[At(2)])], &[Arguments(&[Sample(0), Bits(0x7fff_ffff)]), Region(2,8), Set32(Member(2,4),Zero), Answer(0x0047_5400, &[At(2)])], &[Arguments(&[Sample(0), Bits(0xc000_0004)]), Region(2,8), Region(3,0xc), Region(5,0x14), Region(6,0x18), Set32(Member(2,4),At(3)), Set8(Member(3,4),Bits(4)), Set32(Member(3,8),At(5)), Set32(Member(5,0x10),At(6)), Answer(0x0047_5400, &[At(2)])]], false).run().assert_same();
}

#[test]
fn conditions_from_00476a40() {
    Diff::new(
        entry!(0x0047_6a40, components::bgsdestructibleobjectform_get_p_data(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x100)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x100)]),
                Region(0, 8),
                Region(2, 5),
                Set32(Member(0, 4), At(2)),
                Set8(Member(2, 4), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 8),
                Region(2, 0xc),
                Region(4, 0x14),
                Set32(Member(0, 4), At(2)),
                Set8(Member(2, 4), Bits(9)),
                Set32(Member(2, 8), At(4)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_a2b0,
        components::bgs_message_icon_copy_component(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0047_a300, &[Sample(3)]),
                Answer(0x0047_a380, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0047_a320, components::bgs_message_icon_compare_component(Ptr, Ptr) -> bool),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0047_a300, &[Sample(3), Sample(4)]),
                Answer(0x0040_4dc0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_b5d0,
        components::bgs_pickup_putdown_sounds_copy_component(Ptr, Ptr)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0xc),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x006e_cd40, &[Sample(4)]),
                Answer(0x0040_3550, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_b630, components::bgs_pickup_putdown_sounds_compare_component(Ptr, Ptr) -> bool)).family(&FORMS).family(&LEAVES).with_paths(&[&[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[At(0), Sample(1)]), Region(0,8), Region(2,8), Set32(Member(0,4),Bits(1)), Set32(Member(2,4),Zero), Answer(0x00ec_43fb, &[At(2)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0xc), Region(2,0xc), Set32(Member(0,4),Bits(1)), Set32(Member(2,4),Bits(1)), Answer(0x00ec_43fb, &[At(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0047_b9d0,
        components::bgs_repair_item_list_copy_component(Ptr, Ptr)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 8),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x006e_cd40, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0047_ba20, components::bgs_repair_item_list_compare_component(Ptr, Ptr) -> bool),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 8),
                Region(0, 8),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0048_1010, components::tes_biped_model_form_get_world_tes_model(u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00ec_43fb, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_7790, &[Zero]),
                Answer(0x0048_1110, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_7790, &[Bits(1)]),
                Answer(0x0040_1170, &[Zero]),
                Answer(0x0048_1110, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_7790, &[Bits(1)]),
                Answer(0x0040_1170, &[Bits(0x2a)]),
                Answer(0x005f_0cc0, &[Sample(5)]),
                Answer(0x0048_1110, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_1110, components::tes_biped_model_form_get_world_tes_model_ov2(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Zero]), Answer(0x0048_cee0, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x0048_cee0, &[Bits(1)])], &[Arguments(&[Sample(0), Bits(1)]), Answer(0x0048_cee0, &[Zero])]], false).run().assert_same();
    Diff::new(entry!(0x0048_1150, components::tes_biped_model_form_get_biped_tes_model_ov2(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Zero]), Answer(0x0048_cee0, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x0048_cee0, &[Bits(1)])], &[Arguments(&[Sample(0), Bits(1)]), Answer(0x0048_cee0, &[Zero])]], false).run().assert_same();
    Diff::new(
        entry!(0x0048_1470, components::tescontainer_test_extra_is_default(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(1, 0), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 8),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(1, 4), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0xc),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(1, 4), Bits(1)),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(1, 8), Zero),
                Answer(0x0040_e9c0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0xc),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(1, 4), Bits(1)),
                Set32(Member(0, 8), Zero),
                Set32(Member(1, 8), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0xc),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(1, 4), Bits(1)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Set32(Member(1, 8), Bits(0x8000_0000)),
                Answer(0x0040_e9c0, &[Zero]),
                Answer(0x0040_e920, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0xc),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(1, 4), Bits(1)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Set32(Member(1, 8), Zero),
                Answer(0x0040_e9c0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0xc),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(1, 4), Bits(1)),
                Set32(Member(0, 8), Zero),
                Set32(Member(1, 8), Bits(0x8000_0000)),
                Answer(0x0040_e9c0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0xc),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(1, 0), Bits(1)),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(1, 4), Bits(1)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Set32(Member(1, 8), Bits(0x8000_0000)),
                Answer(0x0040_e9c0, &[Bits(8)]),
                Answer(0x0040_e920, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0048_2e90, components::tes_description_get_description(Ptr, Ptr, u32) -> Ptr),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Set32(Global(0x011c_5498), Zero),
                Answer(0x0048_2f20, &[Zero]),
                Answer(0x00ec_43fb, &[Sample(5)]),
                Answer(0x0048_2f40, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Set32(Global(0x011c_5498), Zero),
                Answer(0x0048_2f20, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2)]),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Set32(Global(0x011c_5498), Zero),
                Answer(0x0048_2f20, &[Zero]),
                Answer(0x0048_2f40, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Set32(Global(0x011c_5498), Bits(1)),
                Answer(0x0048_2f20, &[Zero]),
                Answer(0x00ec_43fb, &[Sample(5)]),
                Answer(0x0048_2f40, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_7570,
        components::tes_image_space_modifiable_form_copy_component(Ptr, Ptr)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 8),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x006e_cd40, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_75c0, components::tes_image_space_modifiable_form_compare_component(Ptr, Ptr) -> bool)).family(&FORMS).family(&LEAVES).with_paths(&[&[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[At(0), Sample(1)]), Region(0,8), Region(2,8), Answer(0x00ec_43fb, &[At(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0048_9190,
        components::tes_model_get_distant_model_name_ov2(u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_9120, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_9620, components::tesmodel_clear(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x0040_1030, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_0048b310() {
    Diff::new(
        entry!(0x0048_b310, components::tes_model_texture_swap_has_texture_swap(u32, u32) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_1010, &[Zero]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 8),
                Answer(0x0048_1010, &[Bits(0x8000_0000)]),
                Answer(0x0050_0940, &[At(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_b610,
        components::tes_produce_form_copy_component(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 8),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x006e_cd40, &[Sample(4)]),
                Answer(0x0048_b670, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0048_b6a0, components::tes_produce_form_compare_component(Ptr, u32) -> bool),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 8),
                Set32(Member(0, 4), Zero),
                Set32(Member(2, 4), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x00ec_4835, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 8),
                Set32(Member(0, 4), Bits(0x0020_0000)),
                Set32(Member(2, 4), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_e7f0,
        components::tes_value_form_copy_component(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 8),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_e960, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_e840, components::tes_value_form_compare_component(Ptr, u32) -> bool))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Region(2, 8),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_e9b0, components::tes_value_form_get_save_size(Ptr, u32) -> u16))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Bits(2)])],
                &[Arguments(&[Sample(0), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004a_7ca0, components::bgs_scene_info_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x004a_7cd0, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x004a_7cd0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_9630, components::ni_t_map_ni_texture_p_tex_user_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_9850, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_9850, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x004a_9660, components::ni_t_map_tes_object_cell_p_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_9970, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_9970, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x004a_9a00, components::ni_t_map_base_ni_texture_p_tex_user_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_98b0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_98b0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x004a_9a30, components::ni_t_map_base_tes_object_cell_p_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_99d0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_99d0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x004a_9c20, components::ni_t_map_ni_texture_p_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_9cc0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_9cc0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x004a_9d50, components::ni_t_map_base_ni_texture_p_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_9d20, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_9d20, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x004a_9db0, components::bs_simple_array_scene_info_data_struct_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_9de0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_9de0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x004a_9ec0, components::ni_t_map_tes_actor_base_p_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_9f60, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_9f60, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x004a_9ff0, components::ni_t_map_base_tes_actor_base_p_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_9fc0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_9fc0, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn conditions_from_004aa050() {
    Diff::new(entry!(0x004a_a050, components::ni_t_map_int_int_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_a0f0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_a0f0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x004a_a180, components::ni_t_map_base_int_int_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_a150, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_a150, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x004a_a1e0, components::ni_t_map_shadow_scene_light_p_int_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_a280, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_a280, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x004a_a310, components::ni_t_map_base_shadow_scene_light_p_int_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x004a_a2e0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x004a_a2e0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x004b_6740,
        components::globalfunc_update_is_of_class(Ptr, Ptr)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 0x1c),
                Set32(Member(1, 0x18), Bits(1)),
                Answer(0x0043_b300, &[Bits(1)]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 0x1c),
                Set32(Member(1, 0x18), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x1c),
                Region(0, 0xc),
                Set32(Member(1, 0x18), Bits(2)),
                Set32(Member(0, 8), Zero),
                Answer(0x0043_b300, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x1c),
                Region(0, 0xc),
                Set32(Member(1, 0x18), Bits(2)),
                Set32(Member(0, 8), Zero),
                Answer(0x0043_b300, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x1c),
                Region(0, 0xc),
                Set32(Member(1, 0x18), Bits(2)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x0043_b300, &[Zero]),
                Answer(0x0041_3f40, &[Sample(6), Sample(8)]),
                Answer(0x0043_b1b0, &[Bits(1), Sample(9)]),
                Answer(0x0040_8b20, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x1c),
                Region(0, 0xc),
                Set32(Member(1, 0x18), Bits(2)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x0043_b300, &[Zero]),
                Answer(0x0041_3f40, &[Sample(6)]),
                Answer(0x0043_b1b0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x1c),
                Region(0, 0xc),
                Set32(Member(1, 0x18), Bits(2)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x0043_b300, &[Zero]),
                Answer(0x0041_3f40, &[Sample(6), Sample(8)]),
                Answer(0x0043_b1b0, &[Bits(0x8000_0000), Sample(9)]),
                Answer(0x0040_8b20, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004b_c240, components::query_offset(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Region(1, 4),
                    Set32(Member(0, 0x20), At(1)),
                    Set32(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Region(1, 4),
                    Set32(Member(0, 0x20), At(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Answer(0x0055_85e0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_61b0, components::construct(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Bits(1), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)]), Region(0,0x30), Answer(0x004d_8fa0, &[Sample(9)]), Answer(0x0044_a670, &[Sample(13)]), Answer(0x0040_1000, &[Sample(14)]), Answer(0x0046_4f30, &[Sample(16)]), Answer(0x0040_46f0, &[Sample(17)]), Answer(0x004d_6340, &[Sample(18)]), Answer(0x004d_6490, &[Sample(19)]), Answer(0x004d_64c0, &[Sample(20)])], &[Arguments(&[At(0), Sample(1), Sample(2), Zero, Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)]), Region(0,0x30), Answer(0x004d_8fa0, &[Sample(9)]), Answer(0x0044_a670, &[Sample(13)]), Answer(0x0040_1000, &[Sample(14)]), Answer(0x0046_4f30, &[Sample(16)]), Answer(0x0040_46f0, &[Sample(17)]), Answer(0x004d_6340, &[Sample(18)]), Answer(0x004d_6490, &[Sample(19)])]], false).run().assert_same();
    Diff::new(entry!(0x004e_ddb0, components::destruct(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x004e_dc60, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x004e_dc60, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_dde0, components::destruct_2(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x004e_bb30, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x004e_bb30, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_de10, components::destruct_3(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x004e_dcc0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x004e_dcc0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_de40, components::destruct_4(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x004e_bb50, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x004e_bb50, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_df70, components::construct_2(Ptr, u16, u16) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x10),
                    Answer(0x0096_afc0, &[Sample(8)]),
                ],
                &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_dfe0, components::construct_3(Ptr, u16, u16) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x10),
                    Answer(0x0096_afc0, &[Sample(8)]),
                ],
                &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_90a0,
        components::bgs_addon_node_copy(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x58),
                Region(0, 0x58),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0040_1460, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_9110, components::bgs_addon_node_compare(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x2000_0000)]),
                    Answer(0x0048_5270, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x54),
                    Region(2, 0x54),
                    Set32(Member(0, 0x50), Bits(1)),
                    Set32(Member(2, 0x50), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0048_5270, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x58),
                    Region(2, 0x58),
                    Set32(Member(0, 0x50), Zero),
                    Set32(Member(2, 0x50), Zero),
                    Set32(Member(0, 0x54), Zero),
                    Set32(Member(2, 0x54), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x00ec_4835, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x58),
                    Region(2, 0x58),
                    Set32(Member(0, 0x50), Zero),
                    Set32(Member(2, 0x50), Zero),
                    Set32(Member(0, 0x54), Bits(1)),
                    Set32(Member(2, 0x54), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0048_5270, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_ecf0,
        components::bgstalkingactivator_invoke_activator_copy(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0051_1120, &[Sample(3)]),
                Answer(0x0091_85e0, &[Sample(4)]),
                Answer(0x004f_ebf0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_004fed50() {
    Diff::new(entry!(0x004f_ed50, components::bgstalkingactivator_test_activator_differs(Ptr, Ptr) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0051_11e0, &[Zero]), Answer(0x0091_85e0, &[Sample(4), Sample(5)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0051_11e0, &[Bits(1)])]], false).run().assert_same();
    Diff::new(entry!(0x0050_1a30, components::bgs_terminal_get_raw_difficulty(Ptr, u32) -> i32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Bits(2)]),
                    Answer(0x005d_43c0, &[Sample(2)]),
                    Answer(0x0041_c060, &[Zero]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0xa5)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_4340,
        components::tescasinochips_invoke_form_copy_all_components(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x98),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0040_1170, &[Sample(4)]),
                Answer(0x004f_15a0, &[Sample(5)]),
                Answer(0x0040_37f0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_43b0, components::tescasinochips_test_form_compare_all_components(Ptr, Ptr) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Zero]), Answer(0x0050_1c90, &[Sample(4)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Bits(1)])]], false).run().assert_same();
    Diff::new(entry!(0x0050_85b0, components::tes_flora_init_item(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
                &[
                    Arguments(&[Zero]),
                    Answer(0x0040_13e0, &[Zero]),
                    Answer(0x0051_0770, &[Sample(2)]),
                    Answer(0x0048_b720, &[Sample(3)]),
                    Answer(0x0048_4ab0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Bits(0xc)]),
                    Answer(0x0040_13e0, &[Zero]),
                    Answer(0x0051_0770, &[Sample(2)]),
                    Answer(0x0048_b720, &[Sample(3)]),
                    Answer(0x0048_4ab0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_8990,
        components::tesflora_invoke_form_copy_all_components(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_51b0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0050_9540, components::tesfurniture_test_compare_all_components(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0048_5270, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x94),
                Region(2, 0x94),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_5270, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_9b60, components::clear(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x65)],
                &[Arguments(&[At(0), Zero]), Region(0, 0x65)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9bd0, components::clear_2(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x65)],
                &[Arguments(&[At(0), Zero]), Region(0, 0x65)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9c40, components::clear_3(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x65)],
                &[Arguments(&[At(0), Zero]), Region(0, 0x65)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_b2e0, components::invoke_record(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_51b0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_b800, components::invoke_record_2(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_51b0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_bcd0, components::invoke_record_3(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_51b0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_1d70,
        components::tes_object_anio_update_copy_all_components(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x3c),
                Region(0, 0x3c),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_1dc0, components::tes_object_anio_test_compare_all_components(Ptr, u32) -> bool)).with_paths(&[&[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Bits(0x8000_0000)]), Answer(0x0048_5270, &[Bits(1)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x3c), Region(2,0x3c), Answer(0x00ec_43fb, &[At(2)]), Answer(0x0048_5270, &[Zero])]], false).run().assert_same();
    Diff::new(entry!(
        0x0051_4ed0,
        components::tesobjectbook_update_copy_all_components(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(4, 2),
                Region(0, 0xc2),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0051_4f30, &[At(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00514f50() {
    Diff::new(entry!(0x0051_4f50, components::tesobjectbook_test_compare_all_components(Ptr, u32) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Zero]), Answer(0x0051_4f30, &[Sample(4)]), Answer(0x00ec_4835, &[Sample(5)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Bits(1)])]], false).run().assert_same();
    Diff::new(entry!(0x0051_5220, components::query_step_3(Ptr, u32) -> u16))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(0x20)]),
                    Answer(0x0048_4bf0, &[Sample(2)]),
                    Answer(0x0048_e9b0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0048_4bf0, &[Sample(2)]),
                    Answer(0x0048_e9b0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_5fb0,
        components::tes_object_clot_invoke_copy_all_components(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_51b0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_5ff0, components::tes_object_clot_test_compare_all_components(Ptr, u32) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0051_6b60,
        components::tesobjectcont_update_copy_all_components(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(4, 1),
                Region(0, 0x99),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0046_1150, &[At(4)]),
                Answer(0x008c_e390, &[Sample(7)]),
                Answer(0x008c_c6d0, &[Sample(8)]),
                Answer(0x0051_6bf0, &[Sample(9)]),
                Answer(0x004f_b0b0, &[Sample(10)]),
                Answer(0x0091_85e0, &[Sample(11)]),
                Answer(0x004f_ebf0, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_6c10, components::tesobjectcont_test_compare_all_components(Ptr, u32) -> bool)).with_paths(&[&[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Bits(0x8000_0000)]), Answer(0x0048_5270, &[Bits(1)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x99), Region(5,1), Set8(Member(0,0x98),Zero), Set8(Member(5,0),Zero), Answer(0x00ec_43fb, &[Bits(0x8000_0000)]), Answer(0x0048_5270, &[Zero]), Answer(0x0046_1150, &[At(5)]), Answer(0x008c_e390, &[Zero, Zero]), Answer(0x0051_6bf0, &[Zero, Zero]), Answer(0x0091_85e0, &[Sample(11), Sample(12)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x99), Region(5,1), Set8(Member(0,0x98),Bits(0x80)), Set8(Member(5,0),Zero), Answer(0x00ec_43fb, &[Bits(0x8000_0000)]), Answer(0x0048_5270, &[Zero]), Answer(0x0046_1150, &[At(5)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x99), Region(5,1), Set8(Member(0,0x98),Zero), Set8(Member(5,0),Zero), Answer(0x00ec_43fb, &[Bits(0x8000_0000)]), Answer(0x0048_5270, &[Zero]), Answer(0x0046_1150, &[At(5)]), Answer(0x008c_e390, &[Bits(1), Zero])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x99), Region(5,1), Set8(Member(0,0x98),Zero), Set8(Member(5,0),Zero), Answer(0x00ec_43fb, &[Bits(0x8000_0000)]), Answer(0x0048_5270, &[Zero]), Answer(0x0046_1150, &[At(5)]), Answer(0x008c_e390, &[Zero, Zero]), Answer(0x0051_6bf0, &[Bits(1), Zero])]], false).run().assert_same();
    Diff::new(entry!(
        0x0051_a4c0,
        components::tes_object_imod_invoke_copy_all_components(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_51b0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_a500, components::tes_object_imod_test_compare_all_components(Ptr, u32) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0051_af50,
        components::tes_object_misc_invoke_get(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x008c_dd90, &[Sample(3)]),
                Answer(0x009d_b930, &[Sample(4)]),
                Answer(0x0048_51b0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_afb0, components::tes_object_misc_test_get(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x008c_dd90, &[Zero, Zero]),
                    Answer(0x0048_5270, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x008c_dd90, &[Bits(1), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_5700, components::tes_object_weap_get_fire_node(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0052_56b0, &[Sample(2)]),
                    Answer(0x004a_ae30, &[Zero, Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0052_56b0, &[Sample(2)]),
                    Answer(0x004a_ae30, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_f740,
        components::bgsimpactdataset_update_allocate(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(4), Zero, Bits(2)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0058_f820, &[Sample(6)]),
                Answer(0x006f_9a80, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), Zero, Bits(2)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(0x1000_0000)),
                Answer(0x006f_9a80, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), Zero, Bits(2)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x006f_9a80, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_f7f0, components::bgsimpactdataset_get_stride(Ptr, i32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x7777_7778)]),
                    Region(0, 0x41),
                    Set8(Member(0, 0x40), Bits(0x80)),
                ],
                &[
                    Arguments(&[At(0), Bits(0x7777_7778)]),
                    Region(0, 0x41),
                    Set8(Member(0, 0x40), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0059_04a0,
        components::bgs_menu_icon_invoke_copy_all_components(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_51b0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0059_04e0, components::bgs_menu_icon_test_compare_all_components(Ptr, u32) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(0x0059_22a0, components::bgsradiation_get_stage_count(u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(4)]),
                    Region(2, 0x14),
                    Set32(Global(0x011c_a87c), Bits(5)),
                    Set32(Global(0x011c_a880), At(2)),
                ],
                &[
                    Arguments(&[Bits(0x4000_0004)]),
                    Set32(Global(0x011c_a87c), Bits(5)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_0059ac20() {
    Diff::new(entry!(
        0x0059_ac20,
        components::tescaravan_update_form_copy_all_components(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(10, 8),
                Region(0, 0xbc),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0050_d100, &[Sample(4)]),
                Answer(0x0040_8da0, &[Sample(5), Sample(8)]),
                Answer(0x0048_9100, &[Sample(6), Sample(9)]),
                Answer(0x0050_3650, &[Sample(7)]),
                Answer(0x006a_b360, &[At(10)]),
                Answer(0x0040_1170, &[Sample(15)]),
                Answer(0x004f_15a0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_9100, components::bgsnote_query(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x70),
                    Answer(0x005e_8d40, &[Zero]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x005e_8d40, &[Bits(0x8000_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_9160, components::bgsnote_query_argument(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x70),
                    Answer(0x005e_8d40, &[Bits(2)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x005e_8d40, &[Bits(0x8000_0002)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_91d0, components::bgsnote_query_2(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x70),
                    Answer(0x005e_8d40, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x005e_8d40, &[Bits(0x8000_0001)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_9240, components::bgsnote_query_argument_2(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x70),
                    Answer(0x005e_8d40, &[Bits(3)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x005e_8d40, &[Bits(0x8000_0003)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_99f0, components::bgs_quest_perk_entry_compare(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x2000_0000)]),
                    Answer(0x005e_95e0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Set32(Member(2, 8), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x005e_95e0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xd),
                    Region(2, 0xd),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(2, 8), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x005e_95e0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_9d60, components::bgs_ability_perk_entry_compare(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x005e_95e0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x005e_95e0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_6000, components::clear_4(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x74),
                    Answer(0x005f_5800, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x74),
                    Answer(0x005f_5800, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_6060, components::clear_5(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x74),
                    Answer(0x005f_5800, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x74),
                    Answer(0x005f_5800, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_6570, components::clear_6(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x74),
                    Answer(0x005f_5800, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x74),
                    Answer(0x005f_5800, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_6cf0, components::tesclass_test_form_compare_all_components(Ptr, Ptr) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Zero]), Answer(0x005d_43c0, &[Sample(4)]), Answer(0x00ec_4835, &[Sample(5)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00ec_43fb, &[Bits(1)]), Answer(0x0048_5270, &[Bits(1)])]], false).run().assert_same();
    Diff::new(entry!(
        0x005f_6d70,
        components::tesclass_invoke_form_copy_all_components(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0040_1460, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005f_b180, components::tescreature_query_base_changed_size(Ptr, u32) -> u16),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(0x200)]),
                Answer(0x005f_16f0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x005f_16f0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_c4f0, components::tes_eyes_set(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x31)],
                &[Arguments(&[At(0), Zero]), Region(0, 0x31)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_c550, components::tes_eyes_clear(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero]), Region(0, 0x31)],
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x31)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_c5b0, components::tes_eyes_clear_2(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero]), Region(0, 0x31)],
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x31)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_005fd550() {
    Diff::new(entry!(0x005f_d550, components::tesfaction_query_form_changed_size(Ptr, u32) -> u16))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(2)]),
                    Answer(0x0048_4bf0, &[Sample(2)]),
                    Answer(0x0048_c2e0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0048_4bf0, &[Sample(2)]),
                    Answer(0x0048_c2e0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_0d40, components::bst_case_insensitive_string_map_idle_anim_root_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0060_0b00, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0060_0b00, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0060_0ee0, components::ni_t_map_base_idle_anim_root_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0060_0eb0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0060_0eb0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0060_0f10, components::ni_t_map_idle_anim_root_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0060_0e50, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0060_0e50, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0060_0f40, components::ni_t_string_template_map_idle_anim_root_p_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0060_0d90, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0060_0d90, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0060_0f70, components::destruct_5(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0060_0b90, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0060_0b90, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_0fa0, components::destruct_6(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005f_fbd0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005f_fbd0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_1070, components::destruct_7(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0060_0d70, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0060_0d70, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_3b50, components::tesnpc_query_get_sex(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1f0),
                    Region(3, 0x24),
                    Set32(Member(0, 0x1ec), Bits(1)),
                    Set32(Global(0x011d_ea3c), At(3)),
                    Set32(Member(3, 0x20), Zero),
                    Answer(0x005f_0cc0, &[Sample(5)]),
                    Answer(0x0061_3870, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1f0),
                    Set32(Member(0, 0x1ec), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1f0),
                    Region(3, 0x24),
                    Set32(Member(0, 0x1ec), Bits(0x8000_0000)),
                    Set32(Global(0x011d_ea3c), At(3)),
                    Set32(Member(3, 0x20), Bits(0x3430_0000)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_8da0, components::npc_data_query_mask(Ptr, u32) -> u16))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(0x200)]),
                    Answer(0x005f_16f0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005f_16f0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_b900, components::tesnpc_initialize(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x0488_1088)]),
                    Region(0, 8),
                    Region(5, 0x14),
                    Set32(Member(0, 4), Bits(0xd)),
                    Set32(Member(5, 0x10), Zero),
                    Answer(0x005c_a4f0, &[Zero]),
                    Answer(0x00ec_7c56, &[Sample(3), Sample(9)]),
                    Answer(0x0060_b980, &[At(5)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0488_1088)]),
                    Region(0, 8),
                    Region(5, 0x14),
                    Set32(Member(0, 4), Bits(0xd)),
                    Set32(Member(5, 0x10), Zero),
                    Answer(0x005c_a4f0, &[Bits(2)]),
                    Answer(0x0060_b980, &[At(5)]),
                    Answer(0x00ec_7c56, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0488_1088)]),
                    Region(0, 8),
                    Region(5, 0x14),
                    Region(7, 0x10),
                    Set32(Member(0, 4), Bits(0xd)),
                    Set32(Member(5, 0x10), Bits(0x8000_0000)),
                    Set32(Member(7, 0xc), Zero),
                    Answer(0x005c_a4f0, &[Zero]),
                    Answer(0x00ec_7c56, &[Sample(3)]),
                    Answer(0x0060_b980, &[At(5), At(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0061_6500,
        components::tesreputation_update_memcpy(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x4c),
                Region(0, 0x4c),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0040_1460, &[Sample(7)]),
                Answer(0x0048_51b0, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0061_6570, components::tesreputation_test_data_address(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0087_eaa0, &[Sample(3)]),
                    Answer(0x00ec_4835, &[Zero]),
                    Answer(0x0048_5270, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0087_eaa0, &[Sample(3)]),
                    Answer(0x00ec_4835, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0061_d8c0,
        components::testopicinfo_update(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Bits(1)])],
            &[
                Arguments(&[Sample(0), At(1), At(2)]),
                Region(1, 4),
                Region(2, 0x10),
                Set32(Member(2, 0xc), Bits(1)),
            ],
            &[Arguments(&[Sample(0), At(1), Zero]), Region(1, 4)],
            &[
                Arguments(&[Sample(0), At(1), At(2)]),
                Region(1, 4),
                Region(2, 0x10),
                Set32(Member(2, 0xc), Zero),
                Set32(Member(2, 8), Bits(1)),
                Set32(Global(0x0118_7344), Zero),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2)]),
                Region(1, 4),
                Region(2, 0x10),
                Set32(Member(2, 0xc), Zero),
                Set32(Member(2, 8), Zero),
                Set32(Global(0x0118_7344), Zero),
                Answer(0x0061_a310, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1), At(2)]),
                Region(1, 0x14),
                Region(2, 0x10),
                Region(7, 0x10),
                Set32(Member(2, 0xc), Zero),
                Set32(Member(2, 8), Zero),
                Set32(Global(0x0118_7344), Zero),
                Set32(Global(0x0118_7020), Sample(8)),
                Answer(0x0061_a310, &[At(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0067_0540, components::actor_value_info_test_offset(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_5270, &[Zero]),
                    Answer(0x0050_1c30, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_5270, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0067_c4b0,
        components::tes_patrol_package_data_copy(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 6),
                Region(0, 6),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_0067c500() {
    Diff::new(entry!(0x0067_c500, components::tes_patrol_package_data_compare(Ptr, Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 5),
                    Region(2, 5),
                    Set8(Member(0, 4), Bits(1)),
                    Set8(Member(2, 4), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 6),
                    Region(2, 6),
                    Set8(Member(0, 4), Zero),
                    Set8(Member(2, 4), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_c960, components::tes_use_item_package_data_compare(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Region(2, 8),
                    Set32(Member(0, 4), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Region(2, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0067_f600, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0067_d1c0,
        components::tes_use_weapon_package_data_init_item(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Member(0, 4), Zero),
                Answer(0x0055_b980, &[Bits(1)]),
                Answer(0x0067_8ca0, &[Bits(1)]),
                Answer(0x0048_39c0, &[Sample(17)]),
                Answer(0x00ec_43fb, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Answer(0x0055_b980, &[Bits(1)]),
                Answer(0x0068_03b0, &[Sample(15)]),
                Answer(0x0048_39c0, &[Sample(17)]),
                Answer(0x00ec_43fb, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Member(0, 4), Zero),
                Answer(0x0055_b980, &[Bits(1)]),
                Answer(0x0067_8ca0, &[Zero]),
                Answer(0x0067_f390, &[Zero]),
                Answer(0x0048_39c0, &[Sample(17)]),
                Answer(0x00ec_43fb, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(5, 0x24),
                Set32(Member(0, 4), Zero),
                Set32(Member(5, 0x20), Zero),
                Set32(Global(0x011c_a244), Zero),
                Answer(0x0055_b980, &[Bits(1)]),
                Answer(0x0067_8ca0, &[Zero]),
                Answer(0x0067_f390, &[At(5)]),
                Answer(0x005d_43c0, &[Zero]),
                Answer(0x0048_39c0, &[Sample(17)]),
                Answer(0x00ec_43fb, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(5, 0x24),
                Set32(Member(0, 4), Zero),
                Set32(Member(5, 0x20), Bits(1)),
                Set32(Global(0x011c_a244), Zero),
                Set32(Global(0x011c_a248), Zero),
                Answer(0x0055_b980, &[Bits(1)]),
                Answer(0x0067_8ca0, &[Zero]),
                Answer(0x0067_f390, &[At(5)]),
                Answer(0x0048_39c0, &[Sample(17)]),
                Answer(0x00ec_43fb, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(5, 0x24),
                Set32(Member(0, 4), Zero),
                Set32(Member(5, 0x20), Bits(1)),
                Set32(Global(0x011c_a244), Bits(1)),
                Answer(0x0055_b980, &[Bits(1)]),
                Answer(0x0067_8ca0, &[Zero]),
                Answer(0x0067_f390, &[At(5)]),
                Answer(0x005d_43c0, &[Bits(1)]),
                Answer(0x0042_1b40, &[Zero]),
                Answer(0x0048_39c0, &[Sample(17)]),
                Answer(0x00ec_43fb, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(5, 0x24),
                Set32(Member(0, 4), Zero),
                Set32(Member(5, 0x20), Bits(1)),
                Set32(Global(0x011c_a244), Bits(1)),
                Answer(0x0055_b980, &[Bits(1)]),
                Answer(0x0067_8ca0, &[Zero]),
                Answer(0x0067_f390, &[At(5)]),
                Answer(0x005d_43c0, &[Bits(1)]),
                Answer(0x0042_1b40, &[Bits(1)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0068_00b0, &[Sample(13)]),
                Answer(0x0068_0110, &[Sample(14)]),
                Answer(0x0048_39c0, &[Sample(17)]),
                Answer(0x00ec_43fb, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Region(5, 0x24),
                Set32(Member(0, 4), Zero),
                Set32(Member(5, 0x20), Zero),
                Set32(Global(0x011c_a244), Bits(1)),
                Set32(Global(0x011c_a248), Zero),
                Answer(0x0055_b980, &[Bits(1)]),
                Answer(0x0067_8ca0, &[Zero]),
                Answer(0x0067_f390, &[At(5)]),
                Answer(0x005d_43c0, &[Bits(1)]),
                Answer(0x0042_1b40, &[Bits(1)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0067_ff70, &[Zero]),
                Answer(0x0068_00b0, &[Sample(13)]),
                Answer(0x0068_0110, &[Sample(14)]),
                Answer(0x0048_39c0, &[Sample(17)]),
                Answer(0x00ec_43fb, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0067_f600, components::package_location_compare(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[Zero, Bits(0x8000_0000)]),
                    Answer(0x0067_8ca0, &[Zero, Bits(1)]),
                ],
                &[
                    Arguments(&[Zero, Bits(0x8000_0000)]),
                    Answer(0x0067_8ca0, &[Bits(1), Bits(1)]),
                    Answer(0x0067_f1c0, &[Zero, Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 1),
                    Region(1, 1),
                    Set8(Member(0, 0), Bits(0x80)),
                    Set8(Member(1, 0), Bits(0x80)),
                    Answer(0x0067_8ca0, &[Bits(1), Bits(1)]),
                    Answer(0x0067_f1c0, &[Zero, Zero]),
                    Answer(0x0067_f3e0, &[Zero, Zero]),
                    Answer(0x0067_f430, &[Zero, Zero]),
                    Answer(0x0067_f480, &[Sample(14), Sample(15)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 1),
                    Set8(Member(0, 0), Zero),
                    Set32(Member(0, 8), Zero),
                    Set8(Member(1, 0), Bits(0x80)),
                    Answer(0x0067_8ca0, &[Bits(1), Bits(1)]),
                    Answer(0x0067_f1c0, &[Zero, Zero]),
                    Answer(0x0067_f3e0, &[Zero, Zero]),
                    Answer(0x0067_f430, &[Zero, Zero]),
                    Answer(0x0067_f480, &[Sample(14), Sample(15)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set8(Member(0, 0), Zero),
                    Set32(Member(0, 8), Zero),
                    Set8(Member(1, 0), Zero),
                    Set32(Member(1, 8), Zero),
                    Answer(0x0067_8ca0, &[Bits(1), Bits(1)]),
                    Answer(0x0067_f1c0, &[Zero, Zero]),
                    Answer(0x0067_f3e0, &[Zero, Zero]),
                    Answer(0x0067_f430, &[Zero, Zero]),
                    Answer(0x0067_f480, &[Sample(14), Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_23d0, components::script_for_parameter(u32, Ptr) -> Ptr))
        .goes_by_address(&[0x0068_22a0])
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero]), Answer(0x0068_22a0, &[Zero])],
                &[
                    Arguments(&[Bits(4), At(1)]),
                    Region(1, 0x18),
                    Region(4, 8),
                    Answer(0x0068_22a0, &[Bits(0x80)]),
                    Answer(0x00ec_43fb, &[At(4)]),
                ],
                &[
                    Arguments(&[Bits(4), At(1)]),
                    Region(1, 0x18),
                    Answer(0x0068_22a0, &[Bits(0x80)]),
                    Answer(0x00ec_43fb, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[Bits(4), At(1)]),
                    Region(1, 0x18),
                    Region(6, 0x24),
                    Answer(0x0068_22a0, &[Bits(0x80)]),
                    Answer(0x00ec_43fb, &[Zero, At(6)]),
                    Answer(0x0048_26d0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0085_4e10,
        components::tessaveloadgame_destruct(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0040_1030, &[Sample(2)]),
            ],
            &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0085_4ed0, components::changes_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0085_4f00, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0085_4f00, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0085_4fe0, components::tessaveloadgame_destruct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0085_4e10, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0085_4e10, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_52e0, components::interior_cell_new_references_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).goes_by_address(&[0x0085_5310]).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0085_5310, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0085_5310, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0085_5410, components::exterior_cell_new_references_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).goes_by_address(&[0x0085_5440]).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0085_5440, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0085_5440, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0085_5580, components::numeric_id_buffer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).goes_by_address(&[0x0085_55b0]).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0085_55b0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0085_55b0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0085_7250, components::tessaveloadgame_destruct_3(Ptr, u32) -> Ptr))
        .goes_by_address(&[0x0085_5730])
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0085_5730, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0085_5730, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_7b50, components::tessaveloadgame_update_file_write(Ptr, Ptr, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0x98), Answer(0x0047_c850, &[Bits(1)])], &[Arguments(&[Bits(0x3430_0000), Sample(1), Sample(2), Sample(3)]), Answer(0x0047_c850, &[Zero]), Answer(0x0047_3180, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(0x0085_a450, components::tes_save_load_game_get_initial_data_save_size(Ptr, Ptr, u32) -> u16)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Zero]), Answer(0x00ec_43fb, &[Zero, Sample(4)])], &[Arguments(&[Sample(0), Sample(1), Zero]), Answer(0x00ec_43fb, &[Bits(1)])], &[Arguments(&[Sample(0), Sample(1), Bits(2)]), Answer(0x00ec_43fb, &[Bits(1)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0085_f850,
        components::tessaveloadgame_invoke_process_lists_fn(Ptr, bool)
    ))
    .goes_by_address(&[0x0085_f070, 0x0085_f2e0, 0x0085_f450, 0x0085_f5d0])
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero]), Answer(0x0047_c850, &[Zero])],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0047_c850, &[Bits(1)]),
                Answer(0x0085_f070, &[Sample(3)]),
                Answer(0x0085_f2e0, &[Sample(4)]),
                Answer(0x0085_f450, &[Sample(5)]),
                Answer(0x0085_f5d0, &[Sample(13)]),
                Answer(0x0085_f750, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(Global(0x011d_ea10), Sample(7)),
                Set32(Global(0x011d_ea3c), Sample(9)),
                Answer(0x0047_c850, &[Bits(1)]),
                Answer(0x0085_f070, &[Sample(3)]),
                Answer(0x0085_f2e0, &[Sample(4)]),
                Answer(0x0085_f450, &[Sample(5)]),
                Answer(0x0097_8420, &[Sample(6)]),
                Answer(0x0045_3550, &[Sample(8)]),
                Answer(0x008d_6f30, &[Zero]),
                Answer(0x0085_f5d0, &[Sample(13)]),
                Answer(0x0085_f750, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(Global(0x011d_ea10), Sample(7)),
                Set32(Global(0x011d_ea3c), Sample(9)),
                Answer(0x0047_c850, &[Bits(1)]),
                Answer(0x0085_f070, &[Sample(3)]),
                Answer(0x0085_f2e0, &[Sample(4)]),
                Answer(0x0085_f450, &[Sample(5)]),
                Answer(0x0097_8420, &[Sample(6)]),
                Answer(0x0045_3550, &[Sample(8)]),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0045_43c0, &[Zero]),
                Answer(0x0085_f5d0, &[Sample(13)]),
                Answer(0x0085_f750, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(Global(0x011d_ea10), Sample(7)),
                Set32(Global(0x011d_ea3c), Sample(9)),
                Answer(0x0047_c850, &[Bits(1)]),
                Answer(0x0085_f070, &[Sample(3)]),
                Answer(0x0085_f2e0, &[Sample(4)]),
                Answer(0x0085_f450, &[Sample(5)]),
                Answer(0x0097_8420, &[Sample(6)]),
                Answer(0x0045_3550, &[Sample(8)]),
                Answer(0x008d_6f30, &[Bits(1)]),
                Answer(0x0045_43c0, &[Bits(1)]),
                Answer(0x00c6_a870, &[Sample(12)]),
                Answer(0x0085_f5d0, &[Sample(13)]),
                Answer(0x0085_f750, &[Sample(14)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0085_fb80, components::tessaveloadgame_destruct_4(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0085_fbb0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0085_fbb0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00861cd0() {
    Diff::new(
        entry!(0x0086_1cd0, components::tessaveloadgame_get_worldspace_id_array(Ptr, u16) -> u32),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x80),
                Region(2, 0x10),
                Set32(Member(0, 0x7c), At(2)),
                Set32(Member(2, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x80),
                Region(2, 0x10),
                Region(4, 0x14),
                Set32(Member(0, 0x7c), At(2)),
                Set32(Member(2, 0xc), Bits(0x2000)),
                Set32(Member(2, 4), At(4)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0086_4160, components::tessaveloadgame_construct(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x18),
                    Answer(0x0096_afc0, &[Sample(8)]),
                ],
                &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_41d0, components::tessaveloadgame_construct_2(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x18),
                    Answer(0x0096_afc0, &[Sample(8)]),
                ],
                &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_004615a0() {
    Diff::new(entry!(0x0046_15a0, components::tesdatahandler_query_class_type_descriptor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x0048_39c0, &[Sample(2)]), Answer(0x00ec_43fb, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(0x0046_15d0, components::tes_data_handler_get_sound(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_1600, components::tes_data_handler_get_faction(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_1630, components::tes_data_handler_get_reputation(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_1660, components::tesdatahandler_query_load_screen_type_type_descriptor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x0048_39c0, &[Sample(2)]), Answer(0x00ec_43fb, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(0x0046_1690, components::tes_data_handler_get_topic(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0046_1980, components::tesdatahandler_query_cell_array_compact(Ptr, u32) -> u32),
    )
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(4)]),
            Region(0, 0x1e4),
            Region(3, 0x14),
            Set32(Member(0, 0x1e0), At(3)),
            Answer(0x0060_0bc0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0046_2d40, components::tesdatahandler_query_split_path_s(Ptr, Ptr, u32, Ptr, u32, Ptr, u32, Ptr, u32) -> i32)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)]), Answer(0x00ec_7f1e, &[Sample(9)])]], false).run().assert_same();
    Diff::new(entry!(0x0046_eb00, components::tesdatahandler_get(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(1, 8),
                Set32(Member(0, 0x20), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_eb20, components::tesdatahandler_get_u32(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(1, 0xc),
                Set32(Member(0, 0x20), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_eb40, components::tesdatahandler_get_u32_2(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(1, 0x10),
                Set32(Member(0, 0x20), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_eb60, components::tesdatahandler_get_u32_3(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(1, 0x14),
                Set32(Member(0, 0x20), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_eb80, components::tesdatahandler_get_u32_4(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(1, 0x18),
                Set32(Member(0, 0x20), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_eba0, components::tesdatahandler_get_step(Ptr, u32) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x24),
                Region(2, 0x34),
                Set32(Member(0, 0x20), At(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_32d0, components::tesfile_get_m_grouplist(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x294)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_aab0,
        components::bgsopencloseform_invoke_sequence_activate(Ptr, u32, u8, u8, f32, f32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[
                Sample(0),
                Sample(1),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
                Sample(6),
            ]),
            Answer(0x00a3_4f20, &[Sample(7)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_004937a0() {
    Diff::new(entry!(0x0049_37a0, components::get_shift(Ptr, u32) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x18),
                Region(2, 0x14),
                Set32(Member(0, 0x14), At(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004a_9100, components::bgssceneinfo_query_setting_actor_memory_budget() -> u32),
    )
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[]), Region(0, 4), Answer(0x0043_d4d0, &[At(0)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004c_e340, components::inventorychanges_query(Ptr, u32, u32, u8, u8, u8, u8, i32, i32) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)]), Answer(0x004c_e380, &[Sample(9)])]], true).run().assert_same();
    Diff::new(entry!(
        0x004d_7490,
        components::tvm_deleteitem_invoke_offset(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x10),
            Answer(0x00fd_f28c, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_39f0, components::tesammo_query_offset(Ptr, u32) -> u16))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_4bf0, &[Sample(2)]),
                Answer(0x0048_e9b0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_8d90, components::get_step(Ptr, u32) -> u8))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[At(0), Bits(0x10)]), Region(0, 0x19)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_ad90, components::query_lev_creature_static(Ptr) -> u32))
        .family(&FORMS)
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
    Diff::new(entry!(0x0050_b370, components::query_lev_item_static(Ptr) -> u32))
        .family(&FORMS)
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
    Diff::new(entry!(0x0050_b8d0, components::query_lev_spell_static(Ptr) -> u32))
        .family(&FORMS)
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
    Diff::new(entry!(0x0050_e4f0, components::query_step(Ptr, u32) -> u16))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_4bf0, &[Sample(2)]),
                Answer(0x0048_e9b0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_4470, components::query_step_2(Ptr, u32) -> u16))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_4bf0, &[Sample(2)]),
                Answer(0x0048_e9b0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_a550, components::query_step_4(Ptr, u32) -> u16))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_4bf0, &[Sample(2)]),
                Answer(0x0048_e9b0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_b020, components::query_step_5(Ptr, u32) -> u16))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_4bf0, &[Sample(2)]),
                Answer(0x0048_e9b0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_22a0, components::copy_component_get_stride(Ptr, u32) -> u32))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x18)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_4780, components::tesnpc_get_step(Ptr, i32) -> Ptr))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x510)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_3100, components::tesrace_get_step(Ptr, i32) -> u8))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[At(0), Bits(0x10)]), Region(0, 0xad)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00613870() {
    Diff::new(entry!(0x0061_3870, components::tesrace_get_stride(Ptr, i32) -> u32))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0xa8)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_a790, components::testopic_get_matching_info(Ptr, Ptr, u32, u32, u8, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Answer(0x0061_a7d0, &[Sample(7)])]], false).run().assert_same();
    Diff::new(entry!(0x0064_4520, components::combat_formulas_get_power_attack_damage_multiplier(u32, u32) -> f32)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Region(2,4), Answer(0x0040_3e20, &[At(2)])]], true).run().assert_same();
}

#[test]
fn slots_from_00471f80() {
    Diff::new(entry!(
        0x0047_1f80,
        components::tes_file_tes_rewind(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x270),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Set32(Global(0x010a_2480), Sample(3)),
                Slot(2, 0x14, &[Sample(4)]),
                Answer(0x0040_3d30, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x270),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0040_3d30, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x270),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0040_3d30, &[Sample(8)]),
                Answer(0x0047_2660, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_2000,
        components::tesfile_update_form_header_size(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x270),
                Region(6, 4),
                Set32(Member(0, 0x10), At(6)),
                Set32(Global(0x010a_2480), Sample(7)),
                Answer(0x0047_1840, &[Sample(3)]),
                Answer(0x0047_2100, &[Zero]),
                Slot(6, 0x14, &[Sample(8)]),
                Answer(0x0047_20a0, &[Sample(9)]),
                Answer(0x0047_20d0, &[Sample(10)]),
                Answer(0x0047_26b0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x270),
                Answer(0x0047_1840, &[Sample(3)]),
                Answer(0x0047_2100, &[Bits(0x80)]),
                Answer(0x0047_20d0, &[Sample(10)]),
                Answer(0x0047_26b0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_26f0, components::tes_file_next_chunk(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x270),
                    Set32(Member(0, 0x244), Zero),
                    Set32(Member(0, 0x25c), Bits(0x850)),
                    Set32(Member(0, 0x268), Bits(0xffff_f7aa)),
                    Answer(0x0047_2100, &[Bits(1), Bits(1)]),
                    Answer(0x0047_27d0, &[Bits(1)]),
                    Answer(0x0047_1840, &[Sample(7)]),
                    Answer(0x0047_20d0, &[Sample(14)]),
                    Answer(0x0047_26b0, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x270),
                    Set32(Member(0, 0x244), Bits(1)),
                    Set32(Member(0, 0x25c), Bits(0x850)),
                    Set32(Member(0, 0x268), Bits(0xffff_f7aa)),
                    Answer(0x0047_2100, &[Zero, Bits(1)]),
                    Answer(0x0047_1840, &[Sample(7)]),
                    Answer(0x0047_20d0, &[Sample(14)]),
                    Answer(0x0047_26b0, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x26c),
                    Set32(Member(0, 0x244), Bits(1)),
                    Set32(Member(0, 0x25c), Bits(0x850)),
                    Set32(Member(0, 0x268), Bits(0x7fff_f7aa)),
                    Answer(0x0047_2100, &[Zero]),
                    Answer(0x0047_20d0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x270),
                    Region(11, 4),
                    Set32(Member(0, 0x244), Bits(1)),
                    Set32(Member(0, 0x25c), Bits(0x850)),
                    Set32(Member(0, 0x268), Bits(0x7fff_f7aa)),
                    Set32(Global(0x010a_2480), Sample(10)),
                    Set32(Member(0, 0x10), At(11)),
                    Answer(0x0047_2100, &[Bits(4), Zero]),
                    Answer(0x0047_27d0, &[Bits(0x8000_0001)]),
                    Answer(0x0047_1840, &[Sample(7)]),
                    Slot(11, 0x14, &[Sample(12)]),
                    Answer(0x0047_20d0, &[Sample(14)]),
                    Answer(0x0047_26b0, &[Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_2fe0, components::tes_file_add_tes_form(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x14),
                    Region(3, 4),
                    Set32(Member(0, 0x10), At(3)),
                    Set32(Global(0x010a_2488), Sample(4)),
                    Answer(0x0047_36c0, &[Sample(2)]),
                    Slot(3, 0x14, &[Sample(5)]),
                    Answer(0x0047_3080, &[Sample(6), Zero]),
                    Answer(0x0047_3070, &[Sample(7), Bits(1)]),
                    Answer(0x0047_3110, &[Sample(8)]),
                    Answer(0x0048_5b30, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x14),
                    Region(3, 4),
                    Set32(Member(0, 0x10), At(3)),
                    Set32(Global(0x010a_2488), Sample(4)),
                    Answer(0x0047_36c0, &[Sample(2)]),
                    Slot(3, 0x14, &[Sample(5)]),
                    Answer(0x0047_3080, &[Sample(6)]),
                    Answer(0x0047_3070, &[Sample(7), Zero]),
                    Answer(0x0047_3110, &[Sample(8)]),
                    Answer(0x0048_5b30, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x3e4),
                    Region(3, 4),
                    Set32(Member(0, 0x10), At(3)),
                    Set32(Global(0x010a_2488), Sample(4)),
                    Answer(0x0047_36c0, &[Sample(2)]),
                    Slot(3, 0x14, &[Sample(5)]),
                    Answer(0x0047_3080, &[Sample(6), Bits(1)]),
                    Answer(0x0047_3070, &[Sample(7), Bits(1)]),
                    Answer(0x0047_3110, &[Sample(8)]),
                    Answer(0x0048_5b30, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_3090, components::tesfile_update_m_saveform(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x3e4),
                Region(4, 4),
                Set32(Member(0, 0x10), At(4)),
                Set32(Global(0x010a_2480), Sample(6)),
                Slot(4, 0x14, &[Sample(7)]),
                Answer(0x0047_3110, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_3310,
        components::tes_file_start_group(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0047_3440, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x3e4),
                Region(3, 4),
                Region(4, 0x1c),
                Set32(Member(0, 0x10), At(3)),
                Set32(Global(0x010a_2488), Sample(5)),
                Answer(0x0047_3440, &[Sample(2)]),
                Answer(0x0047_32d0, &[At(4)]),
                Slot(3, 0x14, &[Sample(6)]),
                Answer(0x0047_20a0, &[Sample(7)]),
                Answer(0x0047_3110, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_33a0, components::tes_file_end_group(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0047_32d0, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x0047_32d0, &[Bits(0x8000_0000)]),
                    Answer(0x0047_3490, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(2, 4),
                    Region(1, 0x1c),
                    Set32(Member(0, 0x10), At(2)),
                    Set32(Global(0x010a_2488), Sample(3)),
                    Set32(Global(0x010a_2480), Sample(8)),
                    Answer(0x0047_32d0, &[At(1)]),
                    Slot(2, 0x14, &[Sample(4), Sample(9)]),
                    Answer(0x0047_20a0, &[Sample(5)]),
                    Answer(0x0047_3110, &[Sample(10)]),
                    Answer(0x0047_3490, &[Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_91d0,
        components::tes_model_save(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(1), Bits(1)]),
                Answer(0x0048_cee0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 4),
                Answer(0x0048_cee0, &[Bits(0x8000_0000), Sample(4)]),
                Slot(0, 0x14, &[Sample(5), Sample(7)]),
                Answer(0x0048_56f0, &[Sample(6)]),
                Answer(0x008d_0600, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 4),
                Answer(0x0048_cee0, &[Bits(0x8000_0000)]),
                Slot(0, 0x14, &[Sample(7)]),
                Answer(0x008d_0600, &[Sample(8)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero, Zero]),
                Answer(0x0048_cee0, &[Bits(0x8000_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_93e0,
        components::tes_model_load_model_texture_chunk(u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Slot(0, 0x14, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Sample(3)]),
                Answer(0x0048_9940, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_9430,
        components::tes_model_copy_component(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 4),
                Region(0, 4),
                Answer(0x00ec_43fb, &[At(2)]),
                Slot(2, 0x14, &[Sample(3)]),
                Slot(0, 0x18, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_f070, components::bgs_talking_activator_add_mobile_object_extra(Ptr, Ptr) -> u32)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), At(1)]), Region(1,4), Answer(0x005d_43c0, &[Sample(2), Sample(5)]), Answer(0x0042_e060, &[Sample(3)]), Slot(1,0x48, &[Sample(4)]), Answer(0x0042_e110, &[Zero])], &[Arguments(&[Sample(0), At(1)]), Region(1,4), Region(8,0x10), Answer(0x005d_43c0, &[Sample(2), Sample(5), Sample(7)]), Answer(0x0042_e060, &[Sample(3)]), Slot(1,0x48, &[Sample(4)]), Answer(0x0042_e110, &[Bits(0x8000_0000), At(8)])]], false).run().assert_same();
    Diff::new(entry!(
        0x005f_6e80,
        components::tes_class_set_tag_skill(Ptr, i32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(4), Zero]),
                Region(0, 0x58),
                Answer(0x0047_f060, &[Bits(1)]),
                Slot(0, 0x48, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), Bits(u32::MAX)]),
                Region(0, 0x58),
                Answer(0x0047_f060, &[Zero]),
                Slot(0, 0x48, &[Sample(5)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(4), Bits(0x7fff_ffff)]),
                Answer(0x0047_f060, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_da00,
        components::update_argument_4(Ptr, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x4c),
                Set32(Member(0, 0x38), Bits(1)),
                Slot(0, 0x48, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x38), Zero),
                Slot(0, 0x48, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x38), Bits(1)),
                Answer(0x0061_6c20, &[Sample(5)]),
                Slot(0, 0x48, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_da50,
        components::update_argument_5(Ptr, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x48),
                Set32(Member(0, 0x38), Bits(1)),
                Slot(0, 0x48, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x48),
                Set32(Member(0, 0x38), Zero),
                Slot(0, 0x48, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0x48),
                Set32(Member(0, 0x38), Bits(1)),
                Answer(0x0061_6c20, &[Sample(5)]),
                Slot(0, 0x48, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0060_78e0,
        components::tesnpc_update_argument(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x125),
                Answer(0x0047_f060, &[Bits(1)]),
                Answer(0x0066_ec80, &[Bits(0x10)]),
                Slot(0, 0x48, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1), Sample(2)]),
                Answer(0x0047_f060, &[Zero]),
                Answer(0x005f_12d0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0061_d6a0,
        components::testopicinfo_invoke_form(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0040_13e0, &[Bits(1)]),
                Answer(0x0061_a310, &[Zero]),
                Answer(0x0048_4730, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0040_77c0, &[Bits(0x80)]),
                Answer(0x0048_4730, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Region(4, 4),
                Answer(0x0040_77c0, &[Zero]),
                Answer(0x0040_13e0, &[Bits(1)]),
                Answer(0x0061_a310, &[At(4)]),
                Slot(4, 0xc8, &[Sample(5)]),
                Answer(0x0048_4730, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_0085a2e0() {
    Diff::new(entry!(
        0x0085_a2e0,
        components::tes_save_load_game_delete_form(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x005b_5e40, &[Sample(3)]),
                Answer(0x0085_51f0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0040_77c0, &[Zero]),
                Slot(1, 0x128, &[Sample(11)]),
                Answer(0x0048_3c70, &[Sample(12)]),
                Slot(1, 0x134, &[Sample(13)]),
                Answer(0x0085_a3d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Answer(0x0047_c850, &[Bits(1)]),
                Answer(0x0085_51f0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0040_77c0, &[Zero]),
                Slot(1, 0x128, &[Sample(11)]),
                Answer(0x0048_3c70, &[Sample(12)]),
                Slot(1, 0x134, &[Sample(13)]),
                Answer(0x0085_a3d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Global(0x011c_3f2c), Sample(8)),
                Answer(0x0047_c850, &[Zero]),
                Answer(0x005b_5e40, &[Sample(3)]),
                Answer(0x0085_51f0, &[Sample(5)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0040_77c0, &[Bits(0x80)]),
                Answer(0x0046_9800, &[Sample(9)]),
                Slot(1, 0x128, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00474560() {
    Diff::new(entry!(0x0047_4560, components::tesfile_construct(Ptr, u32) -> Ptr))
        .family(&FORMS)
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
    Diff::new(entry!(0x0047_4660, components::tesfile_construct_2(Ptr, u32) -> Ptr))
        .family(&FORMS)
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
    Diff::new(entry!(0x0047_a110, components::object_set(Ptr, u32, Ptr)))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4), At(2)]),
                Region(0, 8),
                Region(2, 4),
                Region(3, 0x14),
                Set32(Member(0, 4), At(3)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_9fc0, components::bgssceneinfo_destruct(Ptr)))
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
    Diff::new(entry!(
        0x004a_a150,
        components::bgssceneinfo_destruct_2(Ptr)
    ))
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
    Diff::new(entry!(
        0x004a_a2e0,
        components::bgssceneinfo_destruct_3(Ptr)
    ))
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
    Diff::new(entry!(0x0050_c630, components::update_argument(Ptr, f32)))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xf4),
                Answer(0x004b_c2c0, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_c660, components::update_argument_2(Ptr, f32)))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xf8),
                Answer(0x004b_c2c0, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_c690, components::update_argument_3(Ptr, f32)))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xfc),
                Answer(0x004b_c2c0, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_1fb0,
        components::tesweather_set_stride(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x18)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_fb00,
        components::bgslistform_update_list_remove_all(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x24),
            Answer(0x0050_0940, &[Sample(1)]),
            Answer(0x0047_0470, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0059_3240, components::construct_4(Ptr) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x0102_918c), Sample(1)),
                Set32(Global(0x0101_e340), Sample(3)),
                Set32(Global(0x0101_e570), Sample(10)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_da60, components::clear_offset(Ptr) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x0101_e2bc), Sample(7)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0061_1e30,
        components::tesrace_set_step(Ptr, i32, u8)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[At(0), Bits(0x10), Sample(2)]), Region(0, 0xad)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0061_3890,
        components::tesrace_set_stride(Ptr, i32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0xa8)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0067_b210, components::packagedatadialogue_construct(Ptr, f32, Ptr, u32, f32, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6)]), Region(0,0x20), Answer(0x0067_ad20, &[Sample(7)])]], true).run().assert_same();
}

#[test]
fn writes_from_00858700() {
    Diff::new(entry!(
        0x0085_8700,
        components::tessaveloadgame_clear(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x18),
            Answer(0x0040_1030, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}
