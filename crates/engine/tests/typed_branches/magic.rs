use super::*;
use engine_typed::magic::{methods, MAGIC};

#[test]
fn conditions_from_00403940() {
    Diff::new(entry!(0x0040_3940, methods::object_get(u32, u32) -> u32))
        .family(&MAGIC)
        .with_paths(
            &[
                &[Arguments(&[Bits(1), Zero])],
                &[Arguments(&[Bits(1), Bits(0x8000_0000)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0040_3db0,
        methods::effect_item_init_item(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_13e0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0040_9140, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0040_9140, &[Bits(1), Sample(4)]),
                Answer(0x0068_0a20, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_40b0, methods::effect_item_save(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0040_1500, &[Bits(1), Sample(4)]),
                    Answer(0x0058_e3a0, &[Sample(2)]),
                    Answer(0x0048_5990, &[Sample(3)]),
                    Answer(0x0040_9140, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0040_1500, &[Zero, Sample(4)]),
                    Answer(0x0048_5990, &[Sample(3)]),
                    Answer(0x0040_9140, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0040_1500, &[Sample(1), Bits(1)]),
                    Answer(0x0048_5990, &[Sample(3)]),
                    Answer(0x0058_e3a0, &[Sample(5)]),
                    Answer(0x0040_9140, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0040_1500, &[Sample(1), Sample(4)]),
                    Answer(0x0048_5990, &[Sample(3)]),
                    Answer(0x0040_9140, &[Bits(1), Sample(7)]),
                    Answer(0x0068_0910, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_45e0, methods::effectitem_query_argument(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0082_5c00, &[Sample(1)]),
                    Answer(0x0081_0fd0, &[Sample(2)]),
                    Answer(0x0040_3c80, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0082_5c00, &[Sample(1)]),
                    Answer(0x0081_0fd0, &[Sample(2)]),
                    Answer(0x0040_3c80, &[Bits(1)]),
                    Answer(0x005f_5f80, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0082_5c00, &[Sample(1)]),
                    Answer(0x0081_0fd0, &[Sample(2)]),
                    Answer(0x0040_3c80, &[Bits(1)]),
                    Answer(0x005f_5f80, &[Bits(1), Sample(5)]),
                    Answer(0x0040_1170, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0082_5c00, &[Sample(1), Sample(7)]),
                    Answer(0x0081_0fd0, &[Sample(2)]),
                    Answer(0x0040_3c80, &[Bits(1)]),
                    Answer(0x005f_5f80, &[Bits(1), Sample(5), Sample(8)]),
                    Answer(0x0040_1170, &[Bits(0x11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_48e0, methods::effectitem_query_offset(Ptr) -> u32))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 6),
                    Set16(Member(0, 4), Bits(0xffff)),
                    Answer(0x0044_a670, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 6),
                    Set16(Member(0, 4), Bits(0xbfff)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0040_4f90,
        methods::setting_collection_map_remove(Ptr, Ptr)
    ))
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Zero),
            ],
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Bits(0x1000_0000)),
                Answer(0x0040_5430, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_9aa0, methods::set_offset(Ptr, u32, u8)))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Bits(1)]),
                    Region(0, 0xa1),
                    Set8(Member(0, 0xa0), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0xa1),
                    Set8(Member(0, 0xa0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_9fd0, methods::magic_item_test_dynamic_cast(Ptr, u32) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0058_6150, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(2, 0xa1),
                    Region(0, 0x71),
                    Set8(Member(2, 0xa0), Zero),
                    Set8(Member(0, 0x70), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0058_6150, &[Bits(1), Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0040_a040,
        methods::magic_item_update_dynamic_cast(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0xa1),
                Region(0, 0x71),
                Set8(Member(2, 0xa0), Zero),
                Set8(Member(0, 0x70), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0081_0570, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_c5b0, methods::magic_item_invoke_query(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0040_13e0, &[Zero]),
                    Answer(0x0040_c030, &[Sample(2)]),
                    Answer(0x0048_4ab0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0040_c9d0,
        methods::magic_item_object_init_item(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0040_c030, &[Sample(2)]),
                Answer(0x0048_4ab0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0040_e230,
        methods::spellitem_set_offset(Ptr, u32, u8)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0x41),
                Set8(Member(0, 0x40), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x41),
                Set8(Member(0, 0x40), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_6440, methods::spellitem_destruct(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005e_6470, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005e_6470, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_7370, methods::spellitem_destruct_2(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005e_73a0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005e_73a0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_8140, methods::spellitem_destruct_3(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005e_8170, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005e_8170, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_9560, methods::spellitem_destruct_4(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005e_9590, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005e_9590, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_006824e0() {
    Diff::new(entry!(0x0068_24e0, methods::bstecreatetask_clear(Ptr) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(4)),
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
    Diff::new(entry!(0x0068_2590, methods::construct_2(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xc),
                    Answer(0x0096_afc0, &[Sample(2)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0xc)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_34a0, methods::bstempeffectdebris_get_offset(Ptr, u32) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)])],
                &[Arguments(&[At(0), Sample(1)]), Region(0, 8)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0068_3610,
        methods::bstempeffectdebris_initialize_offset(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 8),
                Region(0, 0x10),
                Region(3, 8),
                Set32(Member(0, 4), At(3)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 8),
                Region(0, 0x10),
                Set32(Member(0, 4), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_3870, methods::bstempeffectdebris_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0068_3850, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0068_3850, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0068_8610,
        methods::bs_dismember_skin_instance_destructor(Ptr)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Set32(Member(0, 0x38), Bits(1)),
                Answer(0x0040_1030, &[Sample(3)]),
                Answer(0x00a8_5580, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Set32(Member(0, 0x38), Zero),
                Answer(0x00a8_5580, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0068_8730, methods::bstempeffectgeometrydecal_query_pointer_at_30(Ptr) -> u32),
    )
    .family(&MAGIC)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xbc),
                Set32(Member(0, 0xb8), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xbc),
                Set32(Member(0, 0xb8), Bits(1)),
                Answer(0x004a_8a90, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_9af0, methods::bs_temp_effect_particle_check_should_save(Ptr) -> bool))
        .family(&MAGIC)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_ac40, methods::construct_3(Ptr, u16, u16) -> Ptr))
        .family(&MAGIC)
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
    Diff::new(entry!(
        0x006c_6200,
        methods::magicshaderhiteffect_update_array_destruct_items(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0082_2820, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(8)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0082_2820, &[Sample(4)]),
                Answer(0x006a_8500, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0081_b700, methods::magic_hit_effect_constructor(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x25),
                    Set32(Global(0x0101_6970), Sample(10)),
                    Set8(Member(0, 0x24), Zero),
                    Answer(0x0068_27b0, &[Sample(3)]),
                    Answer(0x008d_6f30, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 0x25),
                    Set32(Global(0x0101_6970), Sample(10)),
                    Set8(Member(0, 0x24), Zero),
                    Answer(0x0068_27b0, &[Sample(3)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0081_bd80,
        methods::magic_hit_effect_save_game(Ptr, u32, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Set32(Global(0x011d_e45c), Sample(3)),
                Answer(0x0085_79b0, &[Sample(4), Sample(5), Sample(7)]),
                Answer(0x008d_f040, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Set32(Global(0x011d_e45c), Sample(3)),
                Answer(0x0085_79b0, &[Sample(4), Sample(5)]),
                Answer(0x008d_f040, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0081_bde0,
        methods::magic_hit_effect_load_game(Ptr, u32, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x20),
                Set32(Global(0x011d_e45c), Sample(3)),
                Answer(0x0085_79e0, &[Sample(4), Sample(5), Sample(7)]),
                Answer(0x008d_f040, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x20),
                Set32(Global(0x011d_e45c), Sample(3)),
                Answer(0x0085_79e0, &[Sample(4), Sample(5)]),
                Answer(0x008d_f040, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0081_be50,
        methods::magic_hit_effect_init_load_game(Ptr, u32, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0x10),
                Answer(0x008d_6f30, &[Sample(3)]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Sample(1), Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0081_d5a0, methods::magic_model_hit_effect_check_should_save(Ptr) -> u8))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Set32(Member(0, 0x18), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x18), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x1c), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x1c), Bits(1)),
                    Set32(Member(0, 0x2c), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_2010, methods::magic_shader_hit_effect_check_should_save(Ptr) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Set32(Member(0, 0x18), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x18), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x1c), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(0, 0x1c), Bits(1)),
                    Set32(Member(0, 0x30), Bits(1)),
                    Set8(Member(0, 0x28), Zero),
                    Answer(0x0080_d0d0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00826060() {
    Diff::new(entry!(0x0082_6060, methods::non_actor_magic_target_add_target(Ptr, u32, u32, u32, u8) -> u8)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Zero]), Answer(0x0082_30f0, &[Bits(1)]), Answer(0x0082_3c40, &[Sample(6)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Zero]), Answer(0x0082_30f0, &[Zero])]], true).run().assert_same();
    Diff::new(entry!(
        0x0082_6570,
        methods::paralysis_effect_revert(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0043_fcd0, &[Bits(1)]),
                Answer(0x00c8_f210, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0045_34f0, &[Sample(2)]),
                Answer(0x0043_fcd0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_b8a0,
        methods::value_and_conditions_effect_copy_data(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x50),
                Region(3, 0x50),
                Answer(0x0082_bbe0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[At(3)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x0082_bbe0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_bc30, methods::value_modifier_effect_query_operator_new(u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0040_1000, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0040_1000, &[Bits(1)]), Answer(0x0082_ba60, &[Sample(4)])]], false).run().assert_same();
}

#[test]
fn queries_from_00403e80() {
    Diff::new(entry!(0x0040_3e80, methods::effectitem_test(Ptr) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0058_6150, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4730, methods::effect_item_is_usage_monitor_effect(Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0082_5c00, &[Sample(1)]),
                Answer(0x0040_8b50, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_47f0, methods::effectitem_query_in_order(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0040_3970, &[Sample(2)]),
                Answer(0x0040_37f0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_4a70, methods::effectitem_read_global() -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011c_8048), Sample(1)),
                Answer(0x0040_4a80, &[Sample(0)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_9a30, methods::get_offset(Ptr, u32) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xa1),
                Set8(Member(0, 0xa0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_ca10, methods::object_get_2(u32) -> i32))
        .family(&MAGIC)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_e210, methods::spellitem_get_offset(Ptr, u32) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x41),
                Set8(Member(0, 0x40), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0068_a7d0,
        methods::bstempeffectparticle_invoke_bs_sound_handle_set_position(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0xc),
            Answer(0x00ad_8b60, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_c890, methods::bstempeffectsimpledecal_get_offset(Ptr, u16) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[&[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1a),
                Set16(Member(0, 0x18), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0080_6da0, methods::value_and_conditions_effect_get_save_size(Ptr, u32) -> u16),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0080_4f80, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0080_cea0,
        methods::night_eye_effect_update(Ptr, f32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0082_c660, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0082_25d0, methods::magicshaderhiteffect_query_operator_new(Ptr, u32) -> u32),
    )
    .family(&MAGIC)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0040_1000, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_7200, methods::reanimateeffect_query_quaternion_set(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00cb_26e0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_7440, methods::reanimate_effect_get_save_size(Ptr, u32) -> u16))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0080_4f80, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_d060, methods::vampirismeffect_test_rt_dynamic_cast(Ptr, u32) -> bool))
        .family(&MAGIC)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00407020() {
    Diff::new(entry!(0x0040_7020, methods::create_form_of_type_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xb0),
                Region(27, 4),
                Region(30, 4),
                Set16(Member(0, 0x6c), Zero),
                Answer(0x0048_3370, &[Sample(1)]),
                Answer(0x0048_8f50, &[Sample(2)]),
                Answer(0x0048_2c50, &[Sample(3)]),
                Answer(0x0040_2d00, &[Sample(4)]),
                Answer(0x0040_2c20, &[Sample(5)]),
                Answer(0x0096_a2d0, &[Sample(11)]),
                Answer(0x0040_3e20, &[At(27), At(30)]),
                Answer(0x004f_15a0, &[Sample(38)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_e130, methods::setting_construct(Ptr, u32, u32) -> Ptr))
        .family(&MAGIC)
        .with_paths(
            &[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0, 0xc)]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_27b0, methods::bs_temp_effect_construct(Ptr, u32, f32) -> Ptr))
        .family(&MAGIC)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x15),
                Set8(Member(0, 0x14), Zero),
                Answer(0x00a5_d3a0, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_3520, methods::bstempeffectdebris_get_step(Ptr, Ptr) -> u32))
        .family(&MAGIC)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Region(2, 8),
                Set32(Member(1, 0), At(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_8fc0, methods::bstempeffectparticle_construct(Ptr, u32, f32, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Region(0,0x5c), Answer(0x0068_27b0, &[Sample(5)]), Answer(0x0063_3c90, &[Sample(7), Sample(8)]), Answer(0x0047_6a80, &[Sample(9)]), Answer(0x0041_a250, &[Sample(10), Sample(11)]), Answer(0x0066_b0d0, &[Sample(12), Sample(13)]), Answer(0x00a8_6bf0, &[Sample(14)])]], true).run().assert_same();
    Diff::new(entry!(0x0081_c470, methods::magic_light_fade(Ptr, u8, f32)))
        .family(&MAGIC)
        .with_paths(
            &[&[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x19),
                Set8(Member(0, 0x18), Zero),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0082_0b70,
        methods::magicshaderhiteffect_initialize_step(Ptr, f32)
    ))
    .family(&MAGIC)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x6c)]], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_1600,
        methods::magicshaderhiteffect_set_step(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x7c)]], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_1620,
        methods::magicshaderhiteffect_set_step_2(Ptr, f32)
    ))
    .family(&MAGIC)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x134)]], true)
    .run()
    .assert_same();
}

#[test]
fn slots_from_0040c150() {
    Diff::new(entry!(0x0040_c150, methods::construct(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(5, 4),
                Answer(0x0040_4920, &[Sample(3)]),
                Answer(0x0040_4a70, &[At(5)]),
                Slot(5, 4, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0040_e360,
        methods::spellitem_invoke_swap_on_save(Ptr)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_1500, &[Bits(1), Sample(5)]),
                Answer(0x005a_6b10, &[Sample(2)]),
                Slot(0, 0x24, &[Sample(3)]),
                Answer(0x0048_5990, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_1500, &[Zero, Sample(5)]),
                Slot(0, 0x24, &[Sample(3)]),
                Answer(0x0048_5990, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0040_1500, &[Sample(1), Bits(1)]),
                Slot(0, 0x24, &[Sample(3)]),
                Answer(0x0048_5990, &[Sample(4)]),
                Answer(0x005a_6b10, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_3670, methods::bstempeffectdebris_get_offset_2(Ptr) -> u32))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Region(1, 0xc),
                    Region(2, 4),
                    Set32(Member(0, 8), At(1)),
                    Set32(Member(1, 4), At(2)),
                    Slot(0, 8, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Region(1, 0xc),
                    Set32(Member(0, 8), At(1)),
                    Set32(Member(1, 4), Zero),
                    Slot(0, 8, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0080_f350,
        methods::value_and_conditions_effect_load_game_ov2(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0080_6420, &[Sample(2)]),
                Slot(1, 0, &[Bits(0x10)]),
                Answer(0x0086_4980, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0080_6420, &[Sample(2)]),
                Slot(1, 0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0081_bc70,
        methods::magichiteffect_invoke_effect_object(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)]), Answer(0x0044_1110, &[Zero])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Answer(0x0044_1110, &[Bits(4), Sample(3)]),
                Answer(0x008d_6f30, &[Sample(4)]),
                Answer(0x0041_fd00, &[Sample(5)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Answer(0x0044_1110, &[Bits(4), Sample(3)]),
                Answer(0x008d_6f30, &[Sample(4)]),
                Answer(0x0041_fd00, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000_0000)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x0080_0000)),
                Answer(0x0044_1110, &[Bits(4), Sample(3)]),
                Answer(0x008d_6f30, &[Sample(4)]),
                Answer(0x0041_fd00, &[Sample(5)]),
                Answer(0x0054_5cb0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000_0000)]),
                Region(0, 0x10),
                Region(12, 4),
                Set32(Member(0, 0xc), Bits(0x0080_0000)),
                Answer(0x0044_1110, &[Bits(4), Sample(3)]),
                Answer(0x008d_6f30, &[Sample(4)]),
                Answer(0x0041_fd00, &[Sample(5)]),
                Answer(0x0054_5cb0, &[Bits(0x0800_0000)]),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0054_97a0, &[At(12)]),
                Slot(12, 0xdc, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000_0000)]),
                Region(0, 0x10),
                Region(12, 4),
                Set32(Member(0, 0xc), Bits(0x0080_0000)),
                Answer(0x0044_1110, &[Bits(4), Sample(3)]),
                Answer(0x008d_6f30, &[Sample(4)]),
                Answer(0x0041_fd00, &[Sample(5)]),
                Answer(0x0054_5cb0, &[Bits(0x0800_0000), Bits(1)]),
                Answer(0x0096_11e0, &[Bits(0x4000_0000), Sample(10), Bits(0x800)]),
                Answer(0x0054_97a0, &[At(12)]),
                Slot(12, 0xdc, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x2000_0000)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x0080_0000)),
                Answer(0x0044_1110, &[Bits(4), Sample(3)]),
                Answer(0x008d_6f30, &[Sample(4)]),
                Answer(0x0041_fd00, &[Sample(5)]),
                Answer(0x0054_5cb0, &[Bits(0x0800_0000), Bits(0x800)]),
                Answer(0x0096_11e0, &[Bits(0x4000_0000), Sample(10), Bits(0x800)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0081_c810,
        methods::magic_model_hit_effect_destructor(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(3, 4),
                Region(7, 1),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(0, 0x2c), At(7)),
                Set8(Member(7, 0), Zero),
                Answer(0x0096_11e0, &[At(3)]),
                Slot(3, 0xe8, &[Sample(4)]),
                Answer(0x0066_b0d0, &[Sample(5), Sample(6)]),
                Answer(0x0043_5b20, &[Sample(13)]),
                Answer(0x0045_cec0, &[Sample(14), Sample(15)]),
                Answer(0x0081_b7b0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(7, 1),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x2c), At(7)),
                Set8(Member(7, 0), Zero),
                Answer(0x0066_b0d0, &[Sample(6)]),
                Answer(0x0043_5b20, &[Sample(13)]),
                Answer(0x0045_cec0, &[Sample(14), Sample(15)]),
                Answer(0x0081_b7b0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(7, 1),
                Set32(Member(0, 0x30), Bits(0x8000_0000)),
                Set32(Member(0, 0x2c), At(7)),
                Set8(Member(7, 0), Zero),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(5), Sample(6)]),
                Answer(0x0043_5b20, &[Sample(13)]),
                Answer(0x0045_cec0, &[Sample(14), Sample(15)]),
                Answer(0x0081_b7b0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(0x8000_0000)),
                Set32(Member(0, 0x2c), Zero),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(5), Sample(6)]),
                Answer(0x0043_5b20, &[Sample(13)]),
                Answer(0x0045_cec0, &[Sample(14), Sample(15)]),
                Answer(0x0081_b7b0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(7, 1),
                Set32(Member(0, 0x30), Bits(0x8000_0000)),
                Set32(Member(0, 0x2c), At(7)),
                Set8(Member(7, 0), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(9)),
                Set8(Member(0, 0x28), Zero),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(5), Sample(6)]),
                Answer(0x0044_5300, &[Sample(10)]),
                Answer(0x0043_5b20, &[Sample(13)]),
                Answer(0x0045_cec0, &[Sample(14), Sample(15)]),
                Answer(0x0081_b7b0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(7, 1),
                Set32(Member(0, 0x30), Bits(0x8000_0000)),
                Set32(Member(0, 0x2c), At(7)),
                Set8(Member(7, 0), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(9)),
                Set8(Member(0, 0x28), Bits(4)),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(5), Sample(6)]),
                Answer(0x0044_5300, &[Sample(10)]),
                Answer(0x0040_1030, &[Sample(12)]),
                Answer(0x0043_5b20, &[Sample(13)]),
                Answer(0x0045_cec0, &[Sample(14), Sample(15)]),
                Answer(0x0081_b7b0, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0081_e3d0, methods::magicprojectile_query_reference_cell(Ptr) -> u8))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1)]),
                    Set32(Global(0x011d_ea10), Sample(2)),
                    Answer(0x008d_6f30, &[Sample(1)]),
                    Answer(0x0045_11e0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Global(0x011d_ea10), Sample(2)),
                    Answer(0x008d_6f30, &[Sample(1)]),
                    Answer(0x0045_11e0, &[Zero]),
                    Slot(0, 0x10, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Zero]),
                    Set32(Global(0x011d_ea10), Sample(2)),
                    Answer(0x008d_6f30, &[Sample(1)]),
                    Answer(0x0045_11e0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0081_ea40,
        methods::magic_projectile_init_load_game(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xa4),
                Set32(Global(0x011d_e45c), Sample(17)),
                Answer(0x0081_8c60, &[Zero]),
                Answer(0x0040_a250, &[Sample(6)]),
                Answer(0x0040_64d0, &[Sample(7)]),
                Answer(0x0040_a300, &[Sample(9)]),
                Slot(0, 0x1c8, &[Sample(11)]),
                Answer(0x0093_2490, &[Sample(12)]),
                Answer(0x0093_1850, &[Sample(13), Sample(15)]),
                Answer(0x0096_d470, &[Sample(14)]),
                Answer(0x0096_d450, &[Sample(16)]),
                Answer(0x0085_a3d0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xa4),
                Set32(Global(0x011d_e45c), Sample(17)),
                Answer(0x0081_8c60, &[Bits(1)]),
                Answer(0x0040_a250, &[Sample(6)]),
                Answer(0x0040_64d0, &[Sample(7)]),
                Answer(0x0040_a300, &[Sample(9)]),
                Slot(0, 0x1c8, &[Sample(11)]),
                Answer(0x0093_2490, &[Sample(12)]),
                Answer(0x0093_1850, &[Sample(13), Sample(15)]),
                Answer(0x0096_d470, &[Sample(14)]),
                Answer(0x0096_d450, &[Sample(16)]),
                Answer(0x0085_a3d0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xa4),
                Answer(0x0081_8c60, &[Bits(1)]),
                Answer(0x0040_a250, &[Bits(1)]),
                Answer(0x0040_64d0, &[Sample(7)]),
                Answer(0x0040_a300, &[Sample(9)]),
                Slot(0, 0x1c8, &[Sample(11)]),
                Answer(0x0093_2490, &[Sample(12)]),
                Answer(0x0093_1850, &[Sample(13), Sample(15)]),
                Answer(0x0096_d470, &[Sample(14)]),
                Answer(0x0096_d450, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0081_eb50, methods::magicprojectile_get_p_caster(Ptr, u32) -> u8))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x98),
                    Set32(Member(0, 0x94), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x98),
                    Set32(Member(0, 0x94), Zero),
                    Slot(0, 0xc4, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0082_1f70,
        methods::magic_shader_hit_effect_finish_init_load_game(Ptr, u32, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                Region(1, 0xc),
                Region(0, 0x34),
                Set8(Member(0, 0x24), Zero),
                Answer(0x008d_05e0, &[Sample(4)]),
                Answer(0x0040_a300, &[Sample(6)]),
                Answer(0x0040_7820, &[Sample(7)]),
                Slot(0, 0xc4, &[Sample(11)]),
                Slot(0, 0x94, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3)]),
                Region(0, 0x34),
                Set8(Member(0, 0x24), Zero),
                Answer(0x008d_05e0, &[Sample(4)]),
                Slot(0, 0xc4, &[Sample(11)]),
                Slot(0, 0x94, &[Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_2060, methods::magic_shader_hit_effect_get_save_size_ov2(Ptr) -> u16))
        .family(&MAGIC)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Slot(0, 0xd0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0082_22f0,
        methods::magic_shader_hit_effect_load_game_ov3(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x34),
                Answer(0x0081_bed0, &[Sample(2)]),
                Answer(
                    0x0086_4980,
                    &[Sample(3), Sample(4), Sample(6), Sample(7), Sample(8)],
                ),
                Slot(1, 0, &[Bits(0x10)]),
                Answer(0x0086_48a0, &[Sample(9), Sample(13)]),
                Answer(0x0048_39c0, &[Sample(10), Sample(14)]),
                Answer(0x00ec_43fb, &[Sample(11), Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x34),
                Answer(0x0081_bed0, &[Sample(2)]),
                Answer(0x0086_4980, &[Sample(3), Sample(4), Sample(8)]),
                Slot(1, 0, &[Zero]),
                Answer(0x0086_48a0, &[Sample(9), Sample(13)]),
                Answer(0x0048_39c0, &[Sample(10), Sample(14)]),
                Answer(0x00ec_43fb, &[Sample(11), Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_23d0,
        methods::magic_shader_hit_effect_finish_load_game(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x25),
            Set8(Member(0, 0x24), Zero),
            Answer(0x009d_ace0, &[Sample(2)]),
            Slot(0, 0xc4, &[Sample(5)]),
            Slot(0, 0x94, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_7340, methods::reanimate_effect_check_target(Ptr, u32) -> u8))
        .family(&MAGIC)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Region(3, 4),
                    Slot(1, 4, &[Sample(2)]),
                    Answer(0x00ec_43fb, &[At(3)]),
                    Slot(3, 0x22c, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Slot(1, 4, &[Sample(2)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Region(3, 4),
                    Slot(1, 4, &[Sample(2)]),
                    Answer(0x00ec_43fb, &[At(3)]),
                    Slot(3, 0x22c, &[Bits(1)]),
                    Answer(0x0060_8d80, &[Sample(5)]),
                    Answer(0x004f_8960, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0082_76e0,
        methods::reanimate_effect_revert(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x50),
                Set32(Member(0, 0x4c), Zero),
                Answer(0x0045_34f0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x50),
                Set32(Member(0, 0x4c), Bits(0x4000_0000)),
                Answer(0x0045_34f0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x50),
                Region(1, 4),
                Set32(Member(0, 0x4c), Bits(0xc000_0000)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Slot(1, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x50),
                Region(1, 4),
                Region(5, 4),
                Set32(Member(0, 0x4c), Bits(0xc000_0000)),
                Set32(Member(0, 0x48), At(5)),
                Answer(0x0045_34f0, &[Sample(2)]),
                Slot(1, 0x1d0, &[Bits(0x4000_0000)]),
                Slot(5, 0xe4, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}
