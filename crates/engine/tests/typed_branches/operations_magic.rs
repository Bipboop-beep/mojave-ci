use super::*;
use engine_typed::magic::{operations, MAGIC};

#[test]
fn queries_from_00403790() {
    Diff::new(entry!(
        0x0040_3790,
        operations::alchemy_item_data_invoke_step(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0040_3720, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_3b30, operations::effect_item_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_3ba0, &[Sample(2)]),
                Answer(0x0068_0890, &[Sample(3)]),
                Answer(0x0040_3be0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_3c60, operations::test_word_at_98(Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0081_0fd0, &[Sample(1)]),
                Answer(0x0040_3c80, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4670, operations::effect_item_get_effect_name(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Answer(0x0040_46b0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_46b0, operations::effectitem_query_offset(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0071_7e50, &[Sample(2)]),
                Answer(0x0040_47f0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4710, operations::effect_item_is_hostile(Ptr) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0082_5c00, &[Sample(1)]),
                Answer(0x0040_3e60, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0040_4b70,
        operations::game_setting_collection_invoke(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0040_4c00, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_5230, operations::effectitem_invoke(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0040_5250, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_9a10, operations::test_step(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0040_9a30, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_9a50, operations::flag_one_clear_at_a0(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0040_9a30, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_9a70, operations::invoke(Ptr, u8)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_9aa0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_e1e0, operations::magic_item_test_step(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0040_e210, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_2570, operations::query(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0068_2590, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0068_3740,
        operations::bstempeffectdebris_destruct(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0068_37f0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_5d20, operations::bstempeffectgeometrydecal_query(f32, i32) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0068_8f10, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_c870, operations::bstempeffectsimpledecal_test(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0068_c890, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_008224b0() {
    Diff::new(entry!(
        0x0082_24b0,
        operations::magicshaderhiteffect_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0043_8690, &[Sample(1)]),
            Answer(0x0082_2630, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00403970() {
    Diff::new(entry!(0x0040_3970, operations::update_in_order(Ptr)))
        .goes_by_address(&[0x0040_39c0, 0x0040_3a00])
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_39c0, &[Sample(2)]),
                Answer(0x0040_3a00, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_3ca0, operations::effect_item_copy_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Answer(0x0040_3ba0, &[Sample(2)]),
                Answer(0x0068_0890, &[Sample(3)]),
                Answer(0x0082_5c00, &[Sample(4)]),
                Answer(0x0040_3be0, &[Sample(5)]),
                Answer(0x0040_4210, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4b10, operations::effectitem_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x0118_9c40), Sample(1)),
                Answer(0x0040_4b90, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4b90, operations::effectitem_construct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0040_4d00, &[Sample(2)]),
                Answer(0x0040_4d50, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4c00, operations::effectitem_destruct_2(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x0040_4da0, &[Sample(3)]),
                Answer(0x0040_4c80, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4da0, operations::effectitem_destruct_3(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_5230, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_5310, operations::effectitem_destruct_4(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x0040_5370, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_a140, operations::destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x0040_6340, &[Sample(3)]),
                Answer(0x0040_a1c0, &[Sample(4)]),
                Answer(0x0059_1300, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_2530, operations::construct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Answer(0x0068_2570, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_3760, operations::bstempeffectdebris_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0068_37b0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_8470, operations::bs_dismember_skin_instance_construct(Ptr, u32, u32, u32, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)]), Region(0,0x3d), Answer(0x0068_84c0, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(0x0068_abb0, operations::ni_t_array_construct(Ptr, u16, u16) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0068_ac40, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0081_bf80, operations::magic_light_magic_light(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x19),
                Answer(0x0063_3c90, &[Sample(3)]),
                Answer(0x0057_26c0, &[Sample(4)]),
                Answer(0x0066_b0d0, &[Sample(6)]),
                Answer(0x0081_c030, &[Sample(11)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_2440, operations::magicshaderhiteffect_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Answer(0x0082_2600, &[Sample(1)]),
                Answer(0x0043_8660, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0082_2560,
        operations::bs_simple_array_particle_shader_property_destructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x006c_6200, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_25b0,
        operations::bs_simple_array_ni_av_object_destructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x006c_6200, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00403ea0() {
    Diff::new(entry!(0x0040_3ea0, operations::effectitem_query_i_actor_value(Ptr) -> i32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Answer(0x0040_3ee0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x0040_3ee0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4390, operations::effect_item_get_magnitude(Ptr) -> i32))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Answer(0x0040_3e60, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Answer(0x0040_3e60, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4420, operations::effect_item_get_area(Ptr) -> i32))
        .family(&MAGIC)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Answer(0x0040_3e60, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x0040_3e60, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x0040_3e60, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_44d0, operations::effect_item_get_duration(Ptr) -> i32))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Answer(0x0040_3e60, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Answer(0x0040_3e60, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4820, operations::bs_string_append(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .goes_by_address(&[0x0040_39c0])
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0040_37f0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(0x8000_0000)),
                    Answer(0x0044_a670, &[Zero]),
                    Answer(0x0040_48e0, &[Bits(1), Sample(8)]),
                    Answer(0x0040_39a0, &[Bits(0x8000_0000)]),
                    Answer(0x0040_1460, &[Sample(9)]),
                    Answer(0x0040_39c0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(0x8000_0000)),
                    Answer(0x0044_a670, &[Zero]),
                    Answer(0x0040_48e0, &[Bits(0x8000_0001), Sample(8)]),
                    Answer(0x0040_39a0, &[Bits(0x8000_0000)]),
                    Answer(0x0040_37f0, &[Sample(7)]),
                    Answer(0x0040_1460, &[Sample(9)]),
                    Answer(0x0040_39c0, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0040_4a80,
        operations::effectitem_initialize_globals()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011c_8048), Zero),
                Answer(0x0040_1000, &[Zero]),
            ],
            &[Arguments(&[]), Set32(Global(0x011c_8048), Bits(1))],
            &[
                Arguments(&[]),
                Set32(Global(0x011c_8048), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0040_4b10, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_c110, operations::invoke_2(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0040_c130, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_2600, operations::destruct_2(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x0052_8820, &[Sample(1)]),
                    Answer(0x0068_26a0, &[Sample(3)]),
                    Answer(0x0068_2680, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x0052_8820, &[Sample(1)]),
                    Answer(0x0068_2680, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_26f0, operations::destruct_3(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x0068_2740, &[Sample(2)]),
                    Answer(0x0068_26a0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x0068_2740, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0081_b7b0,
        operations::magic_hit_effect_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x0081_b830, &[Sample(4)]),
                Answer(0x0068_2860, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x18), Zero),
                Answer(0x0068_2860, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0082_58a0, operations::nighteyeeffect_query_operator_new(u32, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0082_5710, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_5920,
        operations::night_eye_effect_init_load_game(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero]),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0080_5670, &[Sample(2)]),
                Answer(0x0082_5990, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0080_5670, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_5950,
        operations::night_eye_effect_revert(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero]),
                Set32(Global(0x011d_e45c), Sample(3)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0055_f5b0, &[Bits(1)]),
                Answer(0x0082_5990, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_e45c), Sample(3)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0055_f5b0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0082_64d0, operations::paralysiseffect_query_operator_new(u32, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0082_62e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0082_73c0, operations::reanimateeffect_query_operator_new(u32, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0082_65b0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_b8f0, operations::valueandconditionseffect_query_operator_new(u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0040_1000, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x0082_b7b0, &[Sample(4)])]], false).run().assert_same();
}

#[test]
fn conditions_from_0082bbe0() {
    Diff::new(entry!(
        0x0082_bbe0,
        operations::value_modifier_effect_copy_data(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x4c),
                Region(3, 0x4c),
                Answer(0x0080_4090, &[Sample(2)]),
                Answer(0x00ec_43fb, &[At(3)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x0080_4090, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0082_ccb0, operations::value_modifier_effect_is_causing_damage(Ptr) -> bool),
    )
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Bits(0x10)),
                Answer(0x007d_f1d0, &[Sample(2)]),
                Answer(0x0040_3e60, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set32(Member(0, 0x48), Bits(0x10)),
                Answer(0x007d_f1d0, &[Sample(2), Sample(4)]),
                Answer(0x0040_3e60, &[Bits(1), Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0082_d090, operations::vampirismeffect_query_operator_new(u32, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0082_cf80, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00404a00() {
    Diff::new(entry!(0x0040_4a00, operations::effectitem_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(2, 4),
                Answer(0x0040_4a70, &[At(2)]),
                Slot(2, 8, &[Sample(3)]),
                Answer(0x0040_4950, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_e0b0, operations::construct(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(5, 4),
                Answer(0x0040_e130, &[Sample(3)]),
                Answer(0x0040_4a70, &[At(5)]),
                Slot(5, 4, &[Sample(6)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0068_2f40,
        operations::bs_temp_effect_debris_destructor(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x21),
                Set32(Member(0, 0x1c), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Set32(Member(0, 0x18), Zero),
                Set8(Member(0, 0x20), Zero),
                Answer(0x0044_5300, &[Sample(4)]),
                Answer(0x0068_3480, &[Zero]),
                Answer(0x0045_37b0, &[Sample(12)]),
                Answer(0x0087_b140, &[Sample(13)]),
                Answer(0x0066_b0d0, &[Sample(16)]),
                Answer(0x0045_cec0, &[Sample(17)]),
                Answer(0x0068_2860, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x21),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x18), Zero),
                Set8(Member(0, 0x20), Zero),
                Answer(0x0068_3480, &[Zero]),
                Answer(0x0045_37b0, &[Sample(12)]),
                Answer(0x0087_b140, &[Sample(13)]),
                Answer(0x0066_b0d0, &[Sample(16)]),
                Answer(0x0045_cec0, &[Sample(17)]),
                Answer(0x0068_2860, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x21),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set8(Member(0, 0x20), Zero),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0068_3480, &[Zero]),
                Answer(0x0045_37b0, &[Sample(12)]),
                Answer(0x0087_b140, &[Sample(13)]),
                Answer(0x0066_b0d0, &[Sample(16)]),
                Answer(0x0045_cec0, &[Sample(17)]),
                Answer(0x0068_2860, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x21),
                Region(7, 4),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set8(Member(0, 0x20), Zero),
                Answer(0x0096_11e0, &[Bits(0x0800_0000), At(7)]),
                Slot(7, 0xe8, &[Sample(8)]),
                Answer(0x0068_3480, &[Zero]),
                Answer(0x0045_37b0, &[Sample(12)]),
                Answer(0x0087_b140, &[Sample(13)]),
                Answer(0x0066_b0d0, &[Sample(16)]),
                Answer(0x0045_cec0, &[Sample(17)]),
                Answer(0x0068_2860, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x21),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set8(Member(0, 0x20), Zero),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0068_3480, &[Bits(0x20)]),
                Answer(0x00c6_a270, &[Sample(10)]),
                Answer(0x00c6_9ee0, &[Sample(11)]),
                Answer(0x0066_b0d0, &[Sample(16)]),
                Answer(0x0045_cec0, &[Sample(17)]),
                Answer(0x0068_2860, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x21),
                Region(7, 4),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set8(Member(0, 0x20), Bits(2)),
                Answer(0x0096_11e0, &[Bits(0x2000_0000), At(7)]),
                Slot(7, 0xe8, &[Sample(8)]),
                Answer(0x0068_3480, &[Zero]),
                Answer(0x0045_37b0, &[Sample(12)]),
                Answer(0x0087_b140, &[Sample(13)]),
                Answer(0x0068_3330, &[Sample(15)]),
                Answer(0x0066_b0d0, &[Sample(16)]),
                Answer(0x0045_cec0, &[Sample(17)]),
                Answer(0x0068_2860, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0068_34e0,
        operations::bstempeffectdebris_update_slot(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 4),
            Region(1, 4),
            Region(2, 0xc),
            Slot(0, 4, &[At(2)]),
            Answer(0x0068_3610, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_3550, operations::bstempeffectdebris_update_offset(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 8),
                    Region(2, 4),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 4), Bits(0x3432_0000)),
                    Set32(Member(2, 0), Bits(1)),
                    Answer(0x0062_e0a0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Set32(Member(1, 0), Bits(0x3432_0000)),
                    Set32(Member(0, 4), Bits(0xb432_0000)),
                    Set32(Member(0, 8), Bits(0x3432_0000)),
                    Answer(0x0068_3670, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0x10),
                    Region(2, 0xc),
                    Region(8, 4),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 4), Bits(0xb432_0000)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(0, 8), Bits(0x3433_0000)),
                    Set32(Member(2, 4), At(8)),
                    Slot(0, 8, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0x10),
                    Region(2, 0xc),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 4), Bits(0xb432_0000)),
                    Set32(Member(2, 0), Zero),
                    Set32(Member(0, 8), Bits(0x3433_0000)),
                    Set32(Member(2, 4), Zero),
                    Slot(0, 8, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0x10),
                    Region(2, 0xc),
                    Region(4, 8),
                    Set32(Member(1, 0), At(2)),
                    Set32(Member(0, 4), Bits(0xb432_0000)),
                    Set32(Member(2, 0), At(4)),
                    Set32(Member(0, 8), Bits(0x3433_0000)),
                    Set32(Member(2, 4), Zero),
                    Slot(0, 8, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0068_8660,
        operations::bs_temp_effect_geometry_decal_initialize(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Member(0, 0x2c), Zero),
                Answer(0x0043_fad0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Member(0, 0x2c), Zero),
                Set8(Member(0, 0x14), Bits(1)),
                Answer(0x0043_fad0, &[Bits(0x8000_0000)]),
                Answer(0x0068_2810, &[Sample(11)]),
                Answer(0x0066_b0d0, &[Sample(12), Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(4, 8),
                Set32(Member(0, 0x2c), Zero),
                Set8(Member(0, 0x14), Zero),
                Set32(Member(0, 0x30), At(4)),
                Set32(Member(4, 4), Zero),
                Answer(0x0043_fad0, &[Bits(0x8000_0000)]),
                Answer(0x0068_2810, &[Sample(11)]),
                Answer(0x0066_b0d0, &[Sample(12), Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(4, 8),
                Region(1, 8),
                Set32(Member(0, 0x2c), At(1)),
                Set8(Member(0, 0x14), Zero),
                Set32(Member(0, 0x30), At(4)),
                Set32(Member(4, 4), Bits(0x8000_0000)),
                Set32(Member(1, 4), Bits(2)),
                Answer(0x0043_fad0, &[Bits(0x8000_0000)]),
                Answer(0x0068_8730, &[Zero]),
                Answer(0x0068_5ef0, &[Sample(10)]),
                Answer(0x0068_2810, &[Sample(11)]),
                Answer(0x0066_b0d0, &[Sample(12), Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(4, 8),
                Region(1, 8),
                Set32(Member(0, 0x2c), At(1)),
                Set8(Member(0, 0x14), Zero),
                Set32(Member(0, 0x30), At(4)),
                Set32(Member(4, 4), Bits(0x8000_0000)),
                Set32(Member(1, 4), Zero),
                Answer(0x0043_fad0, &[Bits(0x8000_0000)]),
                Answer(0x0068_2810, &[Sample(11)]),
                Answer(0x0066_b0d0, &[Sample(12), Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(4, 8),
                Region(1, 8),
                Region(7, 4),
                Set32(Member(0, 0x2c), At(1)),
                Set8(Member(0, 0x14), Zero),
                Set32(Member(0, 0x30), At(4)),
                Set32(Member(4, 4), Bits(0x8000_0000)),
                Set32(Member(1, 4), Bits(0x8000_0000)),
                Answer(0x0043_fad0, &[Bits(0x8000_0000)]),
                Answer(0x0068_8730, &[At(7)]),
                Slot(7, 0x8c, &[Zero]),
                Answer(0x0068_5ef0, &[Sample(10)]),
                Answer(0x0068_2810, &[Sample(11)]),
                Answer(0x0066_b0d0, &[Sample(12), Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(4, 8),
                Region(1, 8),
                Region(7, 4),
                Set32(Member(0, 0x2c), At(1)),
                Set8(Member(0, 0x14), Zero),
                Set32(Member(0, 0x30), At(4)),
                Set32(Member(4, 4), Bits(0x8000_0000)),
                Set32(Member(1, 4), Bits(0x8000_0000)),
                Answer(0x0043_fad0, &[Bits(0x8000_0000)]),
                Answer(0x0068_8730, &[At(7)]),
                Slot(7, 0x8c, &[Bits(1)]),
                Answer(0x0068_3c10, &[Sample(9)]),
                Answer(0x0068_2810, &[Sample(11)]),
                Answer(0x0066_b0d0, &[Sample(12), Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0068_9720,
        operations::bs_temp_effect_particle_destructor(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(4)),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x0068_a850, &[Sample(2)]),
                Answer(0x0044_5300, &[Sample(5)]),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(10)]),
                Answer(0x0048_3710, &[Sample(11), Sample(12)]),
                Answer(0x0045_cec0, &[Sample(13), Sample(14)]),
                Answer(0x0068_2860, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x0068_a850, &[Sample(2)]),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(10)]),
                Answer(0x0048_3710, &[Sample(11), Sample(12)]),
                Answer(0x0045_cec0, &[Sample(13), Sample(14)]),
                Answer(0x0068_2860, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x18), Zero),
                Answer(0x0068_a850, &[Sample(2)]),
                Answer(0x0066_b0d0, &[Sample(10)]),
                Answer(0x0048_3710, &[Sample(11), Sample(12)]),
                Answer(0x0045_cec0, &[Sample(13), Sample(14)]),
                Answer(0x0068_2860, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(8, 4),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x0068_a850, &[Sample(2)]),
                Answer(0x0096_11e0, &[Bits(0x4000_0000), At(8)]),
                Slot(8, 0xe8, &[Sample(9)]),
                Answer(0x0066_b0d0, &[Sample(10)]),
                Answer(0x0048_3710, &[Sample(11), Sample(12)]),
                Answer(0x0045_cec0, &[Sample(13), Sample(14)]),
                Answer(0x0068_2860, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0081_c240, operations::magiclight_destruct(Ptr)))
        .family(&MAGIC)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 4),
                    Set32(Member(0, 0), At(1)),
                    Slot(1, 0xe8, &[Sample(3)]),
                    Answer(0x0066_b0d0, &[Sample(4), Sample(7)]),
                    Answer(0x0045_0b80, &[Zero]),
                    Answer(0x0041_8f40, &[Sample(9)]),
                    Answer(0x0045_cec0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0066_b0d0, &[Sample(4), Sample(7)]),
                    Answer(0x0045_0b80, &[Zero]),
                    Answer(0x0041_8f40, &[Sample(9)]),
                    Answer(0x0045_cec0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0066_b0d0, &[Sample(4), Sample(7)]),
                    Answer(0x0045_0b80, &[Bits(1)]),
                    Answer(0x00b5_eed0, &[Sample(6)]),
                    Answer(0x0041_8f40, &[Sample(9)]),
                    Answer(0x0045_cec0, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0081_c4a0,
        operations::magic_light_transfer(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x1d0, &[Bits(1), Sample(3)]),
                Answer(0x0081_c4e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x1d0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0081_c4e0,
        operations::magiclight_invoke_pointer_assign(Ptr, u32)
    ))
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(4, 4),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Member(0, 0), At(4)),
                Answer(0x0066_b0d0, &[Sample(3)]),
                Slot(4, 0xdc, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0081_e6c0,
        operations::magicprojectile_invoke_get_char_controller(Ptr, u8)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)]), Answer(0x0093_06d0, &[Zero])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(2, 4),
                Region(0, 4),
                Answer(0x0093_06d0, &[At(2)]),
                Slot(2, 0xd0, &[Sample(3)]),
                Answer(0x0081_0660, &[Sample(4)]),
                Answer(0x00b6_b910, &[Sample(5)]),
                Slot(0, 0x310, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Answer(0x0093_06d0, &[Bits(0x3432_0000)]),
                Answer(0x00c6_ffc0, &[Sample(7)]),
                Answer(0x0081_e730, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}
