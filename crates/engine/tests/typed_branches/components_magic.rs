use super::*;
use engine_typed::magic::{components, MAGIC};

#[test]
fn queries_from_0040df50() {
    Diff::new(entry!(0x0040_df50, components::query_float_setting() -> f32))
        .family(&MAGIC)
        .with_paths(
            &[&[Arguments(&[]), Region(0, 4), Answer(0x0040_3e20, &[At(0)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_df70, components::query_float_setting_2() -> f32))
        .family(&MAGIC)
        .with_paths(
            &[&[Arguments(&[]), Region(0, 4), Answer(0x0040_3e20, &[At(0)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0068_7d40,
        components::pack_skinned_positions(Ptr, u32, u32, u32, u32, u32, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[
                Sample(0),
                At(1),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
                Sample(6),
            ]),
            Region(1, 0x24),
            Answer(0x004a_8ae0, &[Sample(7)]),
            Answer(0x0059_bb30, &[Sample(8)]),
            Answer(0x00a8_55f0, &[Sample(10)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_0040dfa0() {
    Diff::new(entry!(0x0040_dfa0, components::associated_items_match(u32, u32) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)])],
                &[Arguments(&[Bits(1), Zero])],
                &[
                    Arguments(&[Bits(1), Bits(1)]),
                    Answer(0x0082_5c00, &[Sample(2), Sample(13)]),
                    Answer(0x0040_3e60, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[Bits(1), Bits(1)]),
                    Answer(0x0082_5c00, &[Sample(2), Sample(4), Sample(13)]),
                    Answer(0x0040_3e60, &[Bits(1), Zero, Zero]),
                ],
                &[
                    Arguments(&[Bits(1), Bits(1)]),
                    Answer(
                        0x0082_5c00,
                        &[Sample(2), Sample(4), Sample(6), Sample(8), Sample(13)],
                    ),
                    Answer(0x0040_3e60, &[Bits(1), Bits(1), Zero]),
                    Answer(0x005f_5f80, &[Sample(7), Sample(9)]),
                    Answer(0x00ec_43fb, &[Zero, Sample(11)]),
                ],
                &[
                    Arguments(&[Bits(1), Bits(1)]),
                    Answer(
                        0x0082_5c00,
                        &[Sample(2), Sample(4), Sample(6), Sample(8), Sample(13)],
                    ),
                    Answer(0x0040_3e60, &[Bits(1), Bits(1), Zero]),
                    Answer(0x005f_5f80, &[Sample(7), Sample(9)]),
                    Answer(0x00ec_43fb, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Bits(1), Bits(1)]),
                    Answer(0x0082_5c00, &[Sample(2), Sample(4), Sample(6), Sample(8)]),
                    Answer(0x0040_3e60, &[Bits(1), Bits(1)]),
                    Answer(0x005f_5f80, &[Sample(7), Sample(9)]),
                    Answer(0x00ec_43fb, &[Bits(1), Bits(1)]),
                    Answer(0x0048_0ad0, &[Sample(12)]),
                ],
                &[
                    Arguments(&[Bits(1), Bits(1)]),
                    Answer(
                        0x0082_5c00,
                        &[
                            Sample(2),
                            Sample(4),
                            Sample(6),
                            Sample(8),
                            Sample(13),
                            Sample(15),
                        ],
                    ),
                    Answer(0x0040_3e60, &[Bits(1), Bits(1), Bits(1), Sample(16)]),
                    Answer(0x005f_5f80, &[Sample(7), Sample(9)]),
                    Answer(0x00ec_43fb, &[Zero, Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0081_bd30, components::magic_hit_effect_get_save_size(Ptr, u32, u32) -> u16),
    )
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Set32(Global(0x011d_e45c), Sample(3)),
                Answer(0x008d_f040, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Set32(Global(0x011d_e45c), Sample(3)),
                Answer(0x008d_f040, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0081_e830, components::magicprojectile_query_mobile_object_save_size(Ptr, u32) -> u16)).family(&MAGIC).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Set32(Global(0x011d_e45c),Sample(3)), Answer(0x0093_1ff0, &[Sample(2)]), Answer(0x008d_f040, &[Bits(0x80), Zero])], &[Arguments(&[Sample(0), Sample(1)]), Set32(Global(0x011d_e45c),Sample(3)), Answer(0x0093_1ff0, &[Sample(2)]), Answer(0x008d_f040, &[Zero, Zero])], &[Arguments(&[Sample(0), Sample(1)]), Set32(Global(0x011d_e45c),Sample(3)), Answer(0x0093_1ff0, &[Sample(2)]), Answer(0x008d_f040, &[Zero, Bits(0x80)])]], false).run().assert_same();
    Diff::new(entry!(0x0082_1dd0, components::magic_shader_hit_effect_get_save_size(Ptr, u32, u32) -> u16)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x011d_e45c),Sample(4)), Answer(0x0081_bd30, &[Sample(3)]), Answer(0x008d_f040, &[Bits(0x40)])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Set32(Global(0x011d_e45c),Sample(4)), Answer(0x0081_bd30, &[Sample(3)]), Answer(0x008d_f040, &[Zero])]], false).run().assert_same();
    Diff::new(entry!(0x0082_26f0, components::bs_simple_array_particle_shader_property_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0082_2560, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0082_2560, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0082_2720, components::bs_simple_array_ni_av_object_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0082_25b0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0082_25b0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0082_2750, components::bs_simple_array_char_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0082_2630, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0082_2630, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0082_6b40,
        components::reanimateeffect_set(Ptr, bool)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x20)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x20)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_6b90,
        components::reanimateeffect_set_2(Ptr, bool)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x20)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x20)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00685e20() {
    Diff::new(entry!(
        0x0068_5e20,
        components::bstempeffectgeometrydecal_update(Ptr, u32, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(0x2fc0_25f0), At(2)]),
            Region(0, 8),
            Region(5, 0x14),
            Region(2, 4),
            Set32(Member(0, 4), Bits(0x0b88_d99f)),
            Set32(Member(0, 0), At(5)),
            Answer(0x0045_34f0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00825810() {
    Diff::new(entry!(0x0082_5810, components::night_eye_effect_start(Ptr)))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 4),
                    Set32(Global(0x011d_ea3c), Zero),
                    Answer(0x0080_4cb0, &[Sample(1)]),
                    Answer(0x0082_c000, &[Sample(2)]),
                    Answer(0x0059_bb30, &[At(3)]),
                    Slot(3, 4, &[Zero]),
                    Answer(0x0082_5990, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 4),
                    Set32(Global(0x011d_ea3c), Zero),
                    Answer(0x0080_4cb0, &[Sample(1)]),
                    Answer(0x0082_c000, &[Sample(2)]),
                    Answer(0x0059_bb30, &[At(3)]),
                    Slot(3, 4, &[Bits(1)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0082_5860,
        components::night_eye_effect_finish(Ptr)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0082_c810, &[Sample(1)]),
                Answer(0x0059_bb30, &[At(2)]),
                Slot(2, 4, &[Zero]),
                Answer(0x0082_5990, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 4),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0082_c810, &[Sample(1)]),
                Answer(0x0059_bb30, &[At(2)]),
                Slot(2, 4, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}
