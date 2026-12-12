use super::*;
use engine_typed::forms::{methods, FORMS};

#[test]
fn conditions_from_00401400() {
    Diff::new(entry!(
        0x0040_1400,
        methods::bgs_dehydration_stage_invoke_dynamic_cast(Ptr, Ptr)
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
                Answer(0x0050_0940, &[Sample(4), Sample(5)]),
                Answer(0x0040_1460, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0040_1480, methods::bgs_dehydration_stage_test_dynamic_cast(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0048_5270, &[Sample(3)]),
                Answer(0x0050_0940, &[Sample(4), Sample(5)]),
                Answer(0x00ec_4835, &[Sample(6)]),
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
    Diff::new(entry!(0x0040_e980, methods::initialize_offset(Ptr, Ptr)))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[Arguments(&[At(0), At(1)]), Region(1, 0xc), Region(0, 0xc)],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_ecd0, methods::bs_extra_data_destruct(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0040_ecb0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0040_ecb0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0043_8c10, methods::invoke_add_chunk_byte(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(8, 0x10),
                    Set8(Member(0, 0xc), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set32(Member(0, 0x10), At(8)),
                    Answer(0x0048_58f0, &[Sample(2)]),
                    Answer(0x0048_cee0, &[Sample(3)]),
                    Answer(0x0040_8da0, &[Sample(4)]),
                    Answer(0x0048_56f0, &[Sample(5)]),
                    Answer(0x0048_5950, &[Sample(7)]),
                    Answer(0x0048_5910, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set8(Member(0, 0xc), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x0048_58f0, &[Sample(2)]),
                    Answer(0x0048_cee0, &[Sample(3)]),
                    Answer(0x0040_8da0, &[Sample(4)]),
                    Answer(0x0048_56f0, &[Sample(5)]),
                    Answer(0x0048_5950, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_16c0, methods::tes_data_handler_get_sound_ov2(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_3a00, &[Bits(1)]),
                    Answer(0x0040_1170, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_3a00, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_3a00, &[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0xd)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0046_1930,
        methods::tesdatahandler_call_member_addon_node_get_index(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0068_a830, &[Sample(2)]),
                Answer(0x009e_98d0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0046_2e10, methods::tesdatahandler_clear(Ptr, u8, bool) -> u8))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Bits(1)]),
                    Region(0, 1),
                    Set8(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero, Zero]),
                    Region(0, 1),
                    Set8(Member(0, 0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_9760, methods::tesdatahandler_test_form_by_id(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_39c0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(Global(0x011d_df38), Sample(3)),
                    Answer(0x0048_39c0, &[Zero]),
                    Answer(0x0084_aad0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0046_97a0,
        methods::tesdatahandler_initialize_i_next_id(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20c),
                Set32(Member(0, 0x208), Bits(0x0080_0000)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20c),
                Set32(Member(0, 0x208), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0046_a010,
        methods::tesdatahandler_clear_offset(Ptr, u8)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0xc)],
            &[Arguments(&[At(0), Zero]), Region(0, 0xc)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0046_a330,
        methods::tesdatahandler_invoke_warnings_file_name(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(3)]),
                Answer(0x00c3_bb80, &[Sample(2)]),
                Answer(0x005b_5e40, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x005b_5e40, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0046_e8e0,
        methods::tesdatahandler_invoke_texture_info(Ptr, u32, u32, u32, u32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[
                    Sample(0),
                    Bits(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                ]),
                Answer(0x0055_85e0, &[Sample(6)]),
                Answer(0x0065_3270, &[Sample(7)]),
            ],
            &[Arguments(&[
                Sample(0),
                Zero,
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
            ])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0046_faf0,
        methods::tes_data_handler_clear_barter_container(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x62c),
                Set32(Member(0, 0x628), Bits(1)),
                Answer(0x004d_3660, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x62c),
                Set32(Member(0, 0x628), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0046_fb20,
        methods::tesdatahandler_invoke_inventory_changes_clear_all(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x630),
                Set32(Member(0, 0x62c), Bits(1)),
                Answer(0x004d_3660, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x630),
                Set32(Member(0, 0x62c), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_20a0, methods::tesfile_get_offset(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Set32(Member(0, 0x38), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x154),
                    Set32(Member(0, 0x38), Bits(u32::MAX)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00472100() {
    Diff::new(entry!(0x0047_2100, methods::tesfile_address_of_m_currentform(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24c),
                    Set32(Global(0x0118_7020), Zero),
                    Set32(Member(0, 0x240), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x244),
                    Set32(Global(0x0118_7020), Zero),
                    Set32(Member(0, 0x240), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_3930, methods::tesfile_query_decompress_current_form(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x424),
                    Set32(Member(0, 0x420), Zero),
                    Answer(0x0047_40a0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x424),
                    Set32(Member(0, 0x420), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_3960, methods::tesfile_clear(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x428),
                    Set32(Member(0, 0x420), Bits(1)),
                    Answer(0x0040_1030, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x424),
                    Set32(Member(0, 0x420), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_4880, methods::tesfile_construct(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(0, 0xa), Zero),
                    Set16(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(0, 0xa), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Answer(0x0096_afc0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_6c00, methods::bgsdestructibleobjectform_initialize_globals() -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_4b4c), Zero),
                    Answer(0x00aa_5140, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011c_4b4c), Bits(1))],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_78a0,
        methods::bgsdestructibleobjectform_invoke_queued_file_assign(Ptr)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 0x14),
                Set32(Member(0, 4), At(1)),
                Set32(Member(1, 0x10), Bits(1)),
                Answer(0x0040_19a0, &[Sample(3)]),
                Answer(0x006f_74f0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 0x14),
                Set32(Member(0, 4), At(1)),
                Set32(Member(1, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 0x14),
                Set32(Member(0, 4), At(1)),
                Set32(Member(1, 0x10), Bits(0x8000_0000)),
                Set32(Member(1, 0xc), Bits(1)),
                Answer(0x0040_19a0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_7ce0,
        methods::bgs_destructible_object_form_set_self_damage(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0040_5430, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0084_4700, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_8570,
        methods::bgsdestructibleobjectform_update_operator_new(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Zero),
                Answer(0x0040_1000, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0048_a3d0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_a240,
        methods::bgs_message_icon_save(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_cee0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0048_cee0, &[Bits(1), Sample(3)]),
                Answer(0x0040_8da0, &[Sample(4)]),
                Answer(0x0048_56f0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_aaf0,
        methods::bgsopencloseform_initialize_offset(Ptr, u8)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x688),
                Set8(Member(0, 0x681), Zero),
                Set32(Global(0x0101_712c), Sample(3)),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x688),
                Set8(Member(0, 0x681), Zero),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_b560,
        methods::bgs_pickup_putdown_sounds_save(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(1, 0x10),
                Set32(Member(0, 4), At(1)),
                Set32(Member(0, 8), Zero),
                Answer(0x0048_5910, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(4, 0x10),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 8), At(4)),
                Answer(0x0048_5910, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_b8a0, methods::bgs_repair_item_list_save(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0x10),
                    Set32(Member(0, 4), At(1)),
                    Answer(0x0048_5910, &[Sample(3)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_bd70, methods::tes_enchantable_form_save(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa),
                    Region(1, 0x10),
                    Set32(Member(0, 4), At(1)),
                    Set16(Member(0, 8), Zero),
                    Answer(0x0048_5910, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa),
                    Set32(Member(0, 4), Zero),
                    Set16(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa),
                    Set32(Member(0, 4), Zero),
                    Set16(Member(0, 8), Bits(2)),
                    Answer(0x0048_5950, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_bdd0,
        methods::bgs_touch_spell_form_invoke_rt_dynamic_cast(Ptr, Ptr)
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
                Answer(0x004a_8ae0, &[Sample(5)]),
                Answer(0x0048_3170, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0047_be30, methods::bgs_touch_spell_form_test_rt_dynamic_cast(Ptr, Ptr) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 8),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x004a_8ae0, &[Sample(5), Sample(6)]),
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
        0x0048_0d50,
        methods::tesbipedmodelform_clear_offset(Ptr, bool)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 9),
                Set8(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 9),
                Set8(Member(0, 8), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00481760() {
    Diff::new(entry!(0x0048_1760, methods::tescontainer_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0048_7620, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0048_7620, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_1f10, methods::tes_container_is_gold(Ptr) -> bool))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 0x10)],
                &[Arguments(&[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_2720, methods::tes_full_name_get_full_name(Ptr) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0040_8da0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_2d50,
        methods::tes_description_load_description_data(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)])],
            &[Arguments(&[Bits(1), Sample(1)])],
            &[
                Arguments(&[Bits(1), Bits(1)]),
                Answer(0x0046_7bb0, &[Sample(2)]),
                Answer(0x006e_cd40, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0048_3190, methods::tes_enchantable_form_compare_component(Ptr, Ptr) -> bool),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 8),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x004a_8ae0, &[Sample(5), Sample(6)]),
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
    Diff::new(entry!(0x0048_7010, methods::tes_full_name_save(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0048_cee0, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_cee0, &[Bits(1), Sample(2)]),
                    Answer(0x0040_8da0, &[Sample(3)]),
                    Answer(0x0048_56f0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_7240,
        methods::tes_health_form_copy_component(Ptr, Ptr)
    ))
    .family(&FORMS)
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
    Diff::new(entry!(0x0048_7290, methods::tes_health_form_compare_component(Ptr, Ptr) -> bool))
        .family(&FORMS)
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
    Diff::new(entry!(
        0x0048_9040,
        methods::tes_model_initialize_data_component(Ptr)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x15),
                Set32(Member(0, 4), Bits(1)),
                Set8(Member(0, 0x14), Zero),
                Answer(0x0040_37f0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x15),
                Set32(Member(0, 4), Zero),
                Set8(Member(0, 0x14), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_9240, methods::tes_model_save_flags(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0084_3150, &[Bits(1)]),
                    Answer(0x0048_58f0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0084_3150, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_af90, methods::ni_fixed_string_equals_no_case(Ptr, u32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(2)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x00aa_1360, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_b3e0, methods::tesmodeltextureswap_construct(Ptr, u32) -> Ptr))
        .family(&FORMS)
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
    Diff::new(entry!(
        0x0048_b4c0,
        methods::tesmodeltextureswap_destruct(Ptr)
    ))
    .family(&FORMS)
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
    Diff::new(entry!(
        0x0048_b670,
        methods::tesproduceform_invoke_memcpy(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0040_1460, &[Sample(2)]),
            ],
            &[Arguments(&[Sample(0), Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_b870,
        methods::tes_race_form_copy_component(Ptr, Ptr)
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
    Diff::new(entry!(0x0048_b8c0, methods::tes_race_form_compare_component(Ptr, u32) -> bool))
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
}

#[test]
fn conditions_from_0048cce0() {
    Diff::new(entry!(
        0x0048_cce0,
        methods::tesscriptableform_invoke_rt_dynamic_cast(Ptr, Ptr)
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
    Diff::new(
        entry!(0x0048_cd30, methods::tesscriptableform_test_rt_dynamic_cast(Ptr, u32) -> bool),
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
                Answer(0x00ec_43fb, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_cf50, methods::tes_sound_file_compare_component(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Sample(3), Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Bits(1), Sample(5), Sample(6)]),
                    Answer(0x0040_8da0, &[Sample(7), Sample(8)]),
                    Answer(0x0040_4dc0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Zero, Bits(1), Bits(1), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_e370, methods::tes_texture_save(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_cee0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_cee0, &[Bits(1), Sample(3)]),
                    Answer(0x0040_8da0, &[Sample(4)]),
                    Answer(0x0048_56f0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_e4a0,
        methods::testexture_copy_component(Ptr, u32)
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
                Answer(0x0040_8da0, &[Sample(3)]),
                Answer(0x0040_37f0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_e4f0, methods::testexture_compare_component(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Sample(3), Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Bits(1), Sample(5), Sample(6)]),
                    Answer(0x0040_8da0, &[Sample(7), Sample(8)]),
                    Answer(0x0040_4dc0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Zero, Bits(1), Bits(1), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_e9e0,
        methods::tes_value_form_save_game(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Set32(Global(0x011d_e45c), Sample(2)),
                Answer(0x0085_79b0, &[Sample(3)]),
            ],
            &[Arguments(&[Sample(0), Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_ea10,
        methods::tes_value_form_load_game(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(2), Sample(2)]),
                Set32(Global(0x011d_e45c), Sample(3)),
                Answer(0x0085_79e0, &[Sample(4)]),
            ],
            &[Arguments(&[Sample(0), Zero, Sample(2)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0049_c6d0, methods::update_free_node(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Region(2, 8),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), At(2)),
                    Answer(0x0055_9c90, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0), Zero),
                    Answer(0x0055_9c90, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_c740, methods::update_free_node_2(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Region(2, 4),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 4), At(2)),
                    Answer(0x0055_9c90, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 4), Zero),
                    Answer(0x0055_9c90, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0049_faf0,
        methods::update_release_elements(Ptr, u32)
    ))
    .family(&FORMS)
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
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0049_fc80, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0049_fc80, &[Sample(4)]),
                Answer(0x006a_8500, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_8f20, methods::object_get_2(i32, i32) -> i32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[Arguments(&[Zero, Bits(0x8000_0001)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_0e20, methods::update_singleton(u32) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Set32(Global(0x011c_5f40), Zero)],
                &[Arguments(&[Sample(0)]), Set32(Global(0x011c_5f40), Bits(1))],
                &[
                    Arguments(&[Bits(1)]),
                    Set32(Global(0x011c_5f40), Zero),
                    Answer(0x0040_1000, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Set32(Global(0x011c_5f40), Zero),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x004b_0880, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_0f70, methods::invoke_handle_test(Ptr, u32)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0082_2510, &[Zero]),
                    Answer(0x006e_5cc0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0082_2510, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_51a0, methods::bhk_action_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00c8_7970, &[Sample(2)]),
                    Answer(0x00aa_1460, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x00c8_7970, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x004b_51e0, methods::bhk_unary_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00c8_6720, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00c8_6720, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_004b5400() {
    Diff::new(entry!(0x004b_5400, methods::globalfunc_query_body_of_object(Ptr) -> f32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x004a_e750, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x004a_e750, &[Bits(1)]),
                    Answer(0x004b_4ea0, &[Sample(2)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5aa0, methods::globalfunc_get(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[At(0)]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_e330, methods::tes_enchantable_form_get_form_enchanting(u32) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 8),
                    Answer(0x00ec_43fb, &[At(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004c_e300,
        methods::tes_scriptable_form_set_form_script(u32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x006e_cd40, &[Sample(3)]),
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
    Diff::new(entry!(0x004d_5b60, methods::misc_stat_construct(Ptr, u32, u32, i32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                    Region(0, 8),
                    Answer(0x0040_1000, &[Sample(5), Zero]),
                    Answer(0x0040_6d00, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                    Region(0, 8),
                    Answer(0x0040_1000, &[Sample(5), Bits(1)]),
                    Answer(0x0040_6d00, &[Sample(6)]),
                    Answer(0x0040_c150, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_9210, methods::construct_2(Ptr, u16, u16) -> Ptr))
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
                    Answer(0x0096_afc0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_e550, methods::ini_pref_setting_collection_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0045_d240, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0045_d240, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x004d_e580,
        methods::bs_custom_splatter_extra_data_initialize_globals()
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011c_77e4), Sample(2)),
                Answer(0x0040_1000, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011c_77e4), Sample(2)),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0043_8170, &[Sample(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004e_0870, methods::initialize_globals()))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set8(Global(0x011c_7834), Zero)],
                &[
                    Arguments(&[]),
                    Set8(Global(0x011c_7834), Bits(0x40)),
                    Set32(Global(0x011c_786c), Sample(1)),
                    Set32(Global(0x011c_7828), Sample(3)),
                    Answer(0x004d_ef90, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_1610, methods::initialize_globals_2()))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_7870), Bits(1)),
                    Answer(0x0040_fca0, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011c_7870), Zero)],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_7870), Bits(0x35)),
                    Answer(0x0040_fca0, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_de90, methods::get_m_pk_prev(Ptr, u32, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1), At(2)]),
                    Region(2, 8),
                    Region(1, 8),
                    Region(0, 0xc),
                    Set32(Member(1, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1), At(2)]),
                    Region(2, 8),
                    Region(1, 8),
                    Region(4, 4),
                    Region(0, 0xc),
                    Set32(Member(1, 4), At(4)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_df00, methods::update_m_pk_tail(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 4), Zero),
                    Answer(0x004a_49e0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Region(2, 4),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 4), At(2)),
                    Answer(0x004a_49e0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_92e0,
        methods::bgs_addon_node_sound_handle_extra_initialize_globals()
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011c_8058), Sample(2)),
                Answer(0x0040_1000, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011c_8058), Sample(2)),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0043_8170, &[Sample(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004f_9360,
        methods::bgs_addon_node_sound_handle_extra_destruct()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011c_8058), Bits(1)),
                Answer(0x004b_9900, &[Sample(1)]),
            ],
            &[Arguments(&[]), Set32(Global(0x011c_8058), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_9b80, methods::update_record(Ptr, u32)))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xb4),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0051_af50, &[Sample(3)]),
                    Answer(0x004f_9bf0, &[Sample(4)]),
                    Answer(0x009e_e040, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_9c10, methods::test_record(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0051_afb0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xb0),
                    Set32(Member(0, 0xac), Bits(1)),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0051_afb0, &[Zero]),
                    Answer(0x004f_9bf0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xb4),
                    Set32(Member(0, 0xac), Zero),
                    Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                    Answer(0x0051_afb0, &[Zero]),
                    Answer(0x004f_9bf0, &[Zero]),
                    Answer(0x009e_e040, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_004fa610() {
    Diff::new(entry!(0x004f_a610, methods::test_string_length(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 1),
                    Set8(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 8),
                    Set8(Member(1, 0), Bits(0x40)),
                    Set32(Member(1, 4), Bits(1)),
                    Answer(0x0044_a670, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 8),
                    Set8(Member(1, 0), Bits(0x40)),
                    Set32(Member(1, 4), Bits(1)),
                    Answer(0x0044_a670, &[Bits(1)]),
                    Answer(0x007a_7eb0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_a670, methods::update_free(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Answer(0x0044_a670, &[Sample(4)]),
                    Answer(0x0040_1000, &[Sample(5)]),
                    Answer(0x0040_6d30, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_bf20, methods::bgs_movable_static_save(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Set32(Member(0, 0x58), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0047_7f20, &[Sample(4)]),
                    Answer(0x0040_1500, &[Bits(1), Sample(8)]),
                    Answer(0x0048_3710, &[Sample(6)]),
                    Answer(0x0048_5e20, &[Sample(7)]),
                    Answer(0x0048_5680, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Set32(Member(0, 0x58), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0047_7f20, &[Sample(4)]),
                    Answer(0x0040_1500, &[Zero, Sample(8)]),
                    Answer(0x0048_5e20, &[Sample(7)]),
                    Answer(0x0048_5680, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Set32(Member(0, 0x58), Zero),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0047_7f20, &[Sample(4)]),
                    Answer(0x0040_1500, &[Sample(5), Bits(1)]),
                    Answer(0x0048_5e20, &[Sample(7)]),
                    Answer(0x0048_3710, &[Sample(9)]),
                    Answer(0x0048_5680, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x5c),
                    Region(10, 0x10),
                    Set32(Member(0, 0x58), At(10)),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0047_7f20, &[Sample(4)]),
                    Answer(0x0040_1500, &[Sample(5), Sample(8)]),
                    Answer(0x0048_5e20, &[Sample(7)]),
                    Answer(0x0048_5910, &[Sample(12)]),
                    Answer(0x0048_5680, &[Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_c860,
        methods::tes_form_invoke_flags_address(Ptr, u32)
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
                Answer(0x0062_4700, &[Sample(4), Sample(5)]),
                Answer(0x0040_1460, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004f_c8c0, methods::tes_form_test_flags_address(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_5270, &[Sample(3)]),
                    Answer(0x0062_4700, &[Sample(4)]),
                    Answer(0x00ec_4835, &[Sample(5)]),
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
    Diff::new(entry!(0x004f_c940, methods::query_offset_2(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x4c), Bits(1)),
                    Answer(0x0040_13e0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x4c), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x4c), Bits(1)),
                    Answer(0x0040_13e0, &[Bits(1)]),
                    Answer(0x004f_b070, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x4c), Bits(1)),
                    Answer(0x0040_13e0, &[Bits(1)]),
                    Answer(0x004f_b070, &[Bits(1), Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_c990, methods::clear(Ptr, u32, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1), Bits(1)]),
                    Region(3, 4),
                    Answer(0x0062_4700, &[At(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Zero]),
                    Region(5, 4),
                    Answer(0x0062_4700, &[At(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_e560, methods::init_item_invoke_offset(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0040_13e0, &[Zero]),
                    Answer(0x0048_aa80, &[Sample(2)]),
                    Answer(0x0048_4ab0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_e5a0,
        methods::tes_form_copy_all_components(Ptr, u32)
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
    Diff::new(entry!(0x004f_e5e0, methods::tes_form_test_record(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_5270, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_12c0, methods::bgs_terminal_is_terminal_ref_in_use(u32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(1)]), Answer(0x0056_9b80, &[Sample(1)])],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0056_9b80, &[Bits(1)]),
                    Answer(0x0056_8680, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0056_9b80, &[Bits(1)]),
                    Answer(0x0056_8680, &[Bits(1)]),
                    Answer(0x0056_8260, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_1870, methods::bgs_terminal_is_hacked(u32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x005d_43c0, &[Sample(1)]),
                    Answer(0x0041_bf50, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_1a10,
        methods::bgsterminal_invoke_extra_data(u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0041_0140, &[Sample(2)]),
            ],
            &[Arguments(&[Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_1b40, methods::invoke_record(Ptr, u32)))
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0050_15d0, &[Sample(2)]),
                    Answer(0x005d_43c0, &[Sample(3)]),
                    Answer(0x0041_bf80, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0050_15d0, &[Bits(1)]),
                    Answer(0x005d_43c0, &[Sample(3)]),
                    Answer(0x0041_bf80, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_3e90,
        methods::tes_casino_chips_init_item(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0047_8be0, &[Sample(2)]),
                Answer(0x0048_aa80, &[Sample(3)]),
                Answer(0x0047_b6a0, &[Sample(4)]),
                Answer(0x0048_4ab0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_4280, methods::tes_casino_chips_save(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x98),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0047_a240, &[Sample(5)]),
                    Answer(0x0047_7f20, &[Sample(6)]),
                    Answer(0x0047_b560, &[Sample(7)]),
                    Answer(0x0040_48e0, &[Bits(1), Sample(9)]),
                    Answer(0x0048_56f0, &[Sample(11)]),
                    Answer(0x0048_5680, &[Sample(12)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_a520, &[Sample(3)]),
                    Answer(0x0048_e370, &[Sample(4)]),
                    Answer(0x0047_a240, &[Sample(5)]),
                    Answer(0x0047_7f20, &[Sample(6)]),
                    Answer(0x0047_b560, &[Sample(7)]),
                    Answer(0x0040_48e0, &[Zero]),
                    Answer(0x0048_5680, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_005098e0() {
    Diff::new(entry!(0x0050_98e0, methods::tesfurniture_get_offset(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x15d),
                    Set8(Member(0, 0x15c), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x15e),
                    Set8(Member(0, 0x15c), Zero),
                    Set8(Member(0, 0x15d), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9d30, methods::get_limit(Ptr, u8) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(0x65)])],
                &[
                    Arguments(&[At(0), Bits(0x25)]),
                    Region(0, 0x49),
                    Set8(Member(0, 0x48), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9d60, methods::get_limit_2(Ptr, u8) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(0x6b)])],
                &[
                    Arguments(&[At(0), Bits(0x2b)]),
                    Region(0, 0x4b),
                    Set8(Member(0, 0x4a), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x4b)]),
                    Region(0, 0x4b),
                    Set8(Member(0, 0x4a), Bits(0x50)),
                    Set8(Member(0, 0x49), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9da0, methods::get_limit_3(Ptr, u8) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(0x5c)])],
                &[
                    Arguments(&[At(0), Bits(0x1c)]),
                    Region(0, 0x4a),
                    Set8(Member(0, 0x49), Bits(0x5d)),
                ],
                &[
                    Arguments(&[At(0), Bits(0x4c)]),
                    Region(0, 0x4b),
                    Set8(Member(0, 0x49), Bits(0x1d)),
                    Set8(Member(0, 0x4a), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9f50, methods::invoke_form_flag_8(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0040_13e0, &[Zero]),
                    Answer(0x0048_4ab0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_a240, methods::invoke_dynamic_cast(Ptr, u32)))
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
                    Answer(0x0062_4700, &[Sample(4), Sample(5)]),
                    Answer(0x0040_1460, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_a550, methods::get_offset_11(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Set32(Member(0, 0x34), Bits(1)),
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
    Diff::new(entry!(
        0x0050_acb0,
        methods::tes_form_copy_all_components_2(Ptr, u32)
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
    Diff::new(entry!(0x0050_acf0, methods::tes_form_test_dynamic_cast(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_5270, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_ad40,
        methods::tes_lev_creature_init_item(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_8570, &[Sample(2)]),
                Answer(0x0048_aa80, &[Sample(3)]),
                Answer(0x0048_4ab0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_b890,
        methods::init_item_invoke_form_skips_init(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_8570, &[Sample(2)]),
                Answer(0x0048_4ab0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0050_ddb0, methods::teslight_clear_offset(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0xac)],
                &[Arguments(&[At(0), Zero]), Region(0, 0xac)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_e4b0, methods::test_in_order(Ptr, u32, u32, u8, u32, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Sample(4), Sample(5)]),
                    Answer(0x0046_f070, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2), Zero, Sample(4), Sample(5)]),
                    Answer(0x0046_f070, &[Bits(1)]),
                    Answer(0x0050_f670, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_e640, methods::get_offset_12(Ptr, u8) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 5),
                    Set8(Member(0, 4), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_1d10,
        methods::start_form_invoke_start_form(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Region(3, 0x10),
                Set32(Member(0, 0x38), At(3)),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_a520, &[Sample(2)]),
                Answer(0x0048_5910, &[Sample(5)]),
                Answer(0x0048_5680, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Set32(Member(0, 0x38), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_a520, &[Sample(2)]),
                Answer(0x0048_5680, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_2840, methods::tes_object_arma_save(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_0610, &[Sample(3)]),
                    Answer(0x0047_9350, &[Sample(4)]),
                    Answer(0x0048_5e00, &[Sample(5)]),
                    Answer(0x0040_1500, &[Bits(1), Sample(9)]),
                    Answer(0x0053_5aa0, &[Sample(7)]),
                    Answer(0x0048_5990, &[Sample(8)]),
                    Answer(0x0048_5680, &[Sample(11)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_0610, &[Sample(3)]),
                    Answer(0x0047_9350, &[Sample(4)]),
                    Answer(0x0048_5e00, &[Sample(5)]),
                    Answer(0x0040_1500, &[Zero, Sample(9)]),
                    Answer(0x0048_5990, &[Sample(8)]),
                    Answer(0x0048_5680, &[Sample(11)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_0610, &[Sample(3)]),
                    Answer(0x0047_9350, &[Sample(4)]),
                    Answer(0x0048_5e00, &[Sample(5)]),
                    Answer(0x0040_1500, &[Sample(6), Bits(1)]),
                    Answer(0x0048_5990, &[Sample(8)]),
                    Answer(0x0053_5aa0, &[Sample(10)]),
                    Answer(0x0048_5680, &[Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_005128e0() {
    Diff::new(entry!(
        0x0051_28e0,
        methods::tes_object_armo_invoke_rt_dynamic_cast(Ptr, u32)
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
                Answer(0x0040_1460, &[Sample(3)]),
                Answer(0x0048_51b0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_2940, methods::tes_object_arma_test_rt_dynamic_cast(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_5270, &[Sample(3)]),
                    Answer(0x00ec_4835, &[Sample(4)]),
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
    Diff::new(entry!(0x0051_4fd0, methods::tesobjectbook_query_to_actor_value(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc2),
                    Set8(Member(0, 0xc1), Bits(0xff)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc2),
                    Set8(Member(0, 0xc1), Bits(0x7f)),
                    Answer(0x0066_ec10, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_5290, methods::invoke_offset(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(0x20)]),
                    Set32(Global(0x011d_e45c), Sample(4)),
                    Answer(0x0048_4c20, &[Sample(2)]),
                    Answer(0x0048_e9e0, &[Sample(3)]),
                    Answer(0x0085_79b0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0048_4c20, &[Sample(2)]),
                    Answer(0x0048_e9e0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_52e0, methods::invoke_offset_2(Ptr, u32, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(0x20), Sample(2)]),
                    Set32(Global(0x011d_e45c), Sample(5)),
                    Answer(0x0048_4c50, &[Sample(3)]),
                    Answer(0x0048_ea10, &[Sample(4)]),
                    Answer(0x0085_79e0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero, Sample(2)]),
                    Answer(0x0048_4c50, &[Sample(3)]),
                    Answer(0x0048_ea10, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0051_7380,
        methods::tes_object_cont_handle_open_finish(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Sample(2)])],
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2)]),
                Set32(Global(0x011d_ea3c), Sample(3)),
                Answer(0x0070_9470, &[Sample(4)]),
                Answer(0x0047_a560, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0051_8030,
        methods::tesobjectdoor_clear_offset(Ptr, u8)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x85),
                Set8(Member(0, 0x84), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_9fc0, methods::tes_object_imod_init_item(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0040_13e0, &[Zero]),
                    Answer(0x0048_cd90, &[Sample(2)]),
                    Answer(0x0047_8be0, &[Sample(3)]),
                    Answer(0x0048_aa80, &[Sample(4)]),
                    Answer(0x0047_b6a0, &[Sample(5)]),
                    Answer(0x0048_4ab0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_56b0, methods::tesobjectweap_query_weapon_flag_20_test(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0046_e8c0, &[Bits(1)]),
                    Answer(0x0052_2c00, &[Zero]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x0046_e8c0, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 1),
                    Set8(Member(3, 0), Zero),
                    Answer(0x0046_e8c0, &[Bits(0x80)]),
                    Answer(0x0052_2c00, &[Bits(0x8000_0000), At(3)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(3, 1),
                    Set8(Member(3, 0), Bits(0x80)),
                    Answer(0x0046_e8c0, &[Bits(0x80)]),
                    Answer(0x0052_2c00, &[Bits(0x8000_0000), At(3), Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_5ae0, methods::combat_formulas_get_arm_condition(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0052_5a90, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0052_5a90, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_b260, methods::tesclimate_set_offset(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x56),
                    Set8(Member(0, 0x55), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x56),
                    Set8(Member(0, 0x55), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0052_b2c0,
        methods::tesclimate_set_offset_2(Ptr, u8)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x56),
                Set8(Member(0, 0x55), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x56),
                Set8(Member(0, 0x55), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0052_b630, methods::tes_image_space_save(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0040_1500, &[Bits(1), Sample(5)]),
                    Answer(0x00b8_ad00, &[Sample(3)]),
                    Answer(0x0048_5990, &[Sample(4)]),
                    Answer(0x0048_5680, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0040_1500, &[Zero, Sample(5)]),
                    Answer(0x0048_5990, &[Sample(4)]),
                    Answer(0x0048_5680, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0040_1500, &[Sample(2), Bits(1)]),
                    Answer(0x0048_5990, &[Sample(4)]),
                    Answer(0x00b8_ad00, &[Sample(6)]),
                    Answer(0x0048_5680, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0052_cf90, methods::ni_float_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00a3_cc80, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00a3_cc80, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0052_d130, methods::ni_color_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00a3_d120, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00a3_d120, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0054_1250,
        methods::teslandtexture_set_offset(Ptr, bool)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x86),
                Set16(Member(0, 0x84), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x86),
                Set16(Member(0, 0x84), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00541540() {
    Diff::new(entry!(
        0x0054_1540,
        methods::tes_land_texture_queue_texture(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x0059_30e0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_fda0, methods::bs_string_t_get_water_material_id(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x78),
                    Set32(Member(0, 0x74), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x78),
                    Set32(Member(0, 0x74), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_2be0, methods::get_step_2(Ptr, Ptr) -> i32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Set32(Member(1, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Set32(Member(1, 4), Bits(0x8000_0000)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_2c20, methods::create_form_of_type_construct(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xb0),
                    Set32(Global(0x0101_6970), Sample(22)),
                    Set32(Global(0x0101_5f5c), Sample(25)),
                    Answer(0x0048_3370, &[Sample(1)]),
                    Answer(0x0040_2d00, &[Sample(2)]),
                    Answer(0x0048_e270, &[Sample(3), Sample(13), Sample(14)]),
                    Answer(0x0057_cd10, &[Sample(7)]),
                    Answer(0x0058_8fa0, &[Sample(8)]),
                    Answer(0x0096_a2d0, &[Sample(9)]),
                    Answer(0x0063_3c90, &[Sample(10)]),
                    Answer(0x0058_8fd0, &[Sample(11)]),
                    Answer(0x0040_37b0, &[Sample(12)]),
                    Answer(0x004f_15a0, &[Sample(15)]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0058_9000, &[Sample(18)]),
                    Answer(0x0058_3070, &[Sample(28)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xb0),
                    Set32(Global(0x0101_6970), Sample(22)),
                    Set32(Global(0x0101_5f5c), Sample(25)),
                    Answer(0x0048_3370, &[Sample(1)]),
                    Answer(0x0040_2d00, &[Sample(2)]),
                    Answer(0x0048_e270, &[Sample(3), Sample(13), Sample(14)]),
                    Answer(0x0057_cd10, &[Sample(7)]),
                    Answer(0x0058_8fa0, &[Sample(8)]),
                    Answer(0x0096_a2d0, &[Sample(9)]),
                    Answer(0x0063_3c90, &[Sample(10)]),
                    Answer(0x0058_8fd0, &[Sample(11)]),
                    Answer(0x0040_37b0, &[Sample(12)]),
                    Answer(0x004f_15a0, &[Sample(15)]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x0058_3070, &[Sample(28)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_3040, methods::destruct_4(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x006f_c980, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x006f_c980, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_3180, methods::ni_pointer_clear(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4c),
                    Set32(Member(0, 0x48), Bits(1)),
                    Answer(0x0066_b0d0, &[Sample(1)]),
                    Answer(0x0040_f2a0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4c),
                    Set32(Member(0, 0x48), Zero),
                    Answer(0x0066_b0d0, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_31d0, methods::ni_pointer_query_ni_allocate(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x70),
                    Set32(Member(0, 0x6c), Zero),
                    Answer(0x00aa_13e0, &[Sample(2)]),
                    Answer(0x0066_b0d0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x70),
                    Set32(Member(0, 0x6c), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x70),
                    Set32(Member(0, 0x6c), Zero),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x00c5_a9d0, &[Sample(3)]),
                    Answer(0x0066_b0d0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0058_3270,
        methods::ni_pointer_invoke_scene_graph(Ptr)
    ))
    .family(&FORMS)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x70),
                Set32(Member(0, 0x6c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x70),
                Region(1, 8),
                Set32(Member(0, 0x6c), At(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x70),
                Region(1, 8),
                Set32(Member(0, 0x6c), At(1)),
                Set32(Member(1, 4), Bits(1)),
                Answer(0x0045_0b80, &[Sample(3)]),
                Answer(0x0045_4b30, &[Sample(4)]),
                Answer(0x0066_b0d0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x70),
                Region(1, 8),
                Set32(Member(0, 0x6c), At(1)),
                Set32(Member(1, 4), Bits(1)),
                Answer(0x0045_0b80, &[Sample(3), Sample(5)]),
                Answer(0x0045_4b30, &[Bits(0x3431_0000)]),
                Answer(0x00b5_ddf0, &[Sample(6)]),
                Answer(0x0066_b0d0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_32f0, methods::get_step_3(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc4),
                    Set32(Member(0, 0xc0), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc4),
                    Set32(Member(0, 0xc0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_9560, methods::invoke_name_length(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x29),
                    Set32(Member(0, 0x24), Bits(1)),
                    Set8(Member(0, 0x28), Zero),
                    Answer(0x0048_cee0, &[Sample(1)]),
                    Answer(0x0040_8da0, &[Sample(2)]),
                    Answer(0x0048_56f0, &[Sample(3)]),
                    Answer(0x0048_5910, &[Sample(5), Sample(7), Sample(9), Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x29),
                    Set32(Member(0, 0x24), Zero),
                    Set8(Member(0, 0x28), Zero),
                    Answer(0x0048_cee0, &[Sample(1)]),
                    Answer(0x0040_8da0, &[Sample(2)]),
                    Answer(0x0048_56f0, &[Sample(3)]),
                    Answer(0x0048_5910, &[Sample(7), Sample(9), Sample(11)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b4a0, methods::get_path_flags(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x29),
                    Set8(Member(0, 0x28), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x29),
                    Set8(Member(0, 0x28), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b600, methods::get_form_array(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(1, 0x10),
                    Set32(Member(0, 0x2c), At(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b630, methods::ni_form_array_get_form_at(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Bits(1)),
                    Answer(0x004d_6170, &[Sample(3)]),
                    Answer(0x00ec_43fb, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_b680, methods::ni_form_array_get_index_for_form(Ptr, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x30),
                    Set32(Member(0, 0x2c), Bits(1)),
                    Answer(0x004d_6100, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_bcc0, methods::construct_3(Ptr, u16, u16) -> Ptr))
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
    Diff::new(entry!(0x0058_be60, methods::bgs_camera_shot_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0058_be90, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0058_be90, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_0058e730() {
    Diff::new(entry!(
        0x0058_e730,
        methods::bgsimpactdata_invoke_offset(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0058_de80, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0058_de80, &[Bits(1)]),
                Answer(0x0067_33e0, &[Sample(2)]),
                Answer(0x0056_a8c0, &[Sample(6)]),
                Answer(0x0059_32b0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0058_de80, &[Bits(1)]),
                Answer(0x0067_33e0, &[Bits(1), Sample(3)]),
                Answer(0x0056_a880, &[Sample(4)]),
                Answer(0x0059_32b0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_eb30,
        methods::bgsimpactdataset_invoke_dynamic_cast(Ptr, u32)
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
                Answer(0x0040_1460, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_eb90, methods::bgsimpactdataset_test_dynamic_cast(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0048_5270, &[Sample(3)]),
                    Answer(0x00ec_4835, &[Sample(4)]),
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
    Diff::new(entry!(0x0058_f880, methods::bgsimpactdataset_construct(Ptr, u32) -> Ptr))
        .family(&FORMS)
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
    Diff::new(entry!(0x0058_f960, methods::bgsimpactdataset_destruct(Ptr)))
        .family(&FORMS)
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
    Diff::new(entry!(
        0x0059_2cc0,
        methods::bgstextureset_invoke_set_string(Ptr, i32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Answer(0x0048_9100, &[Sample(3)]),
            ],
            &[Arguments(&[Sample(0), Bits(0x4000_0000), Sample(2)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0059_2cf0, methods::bgs_texture_set_get_as_shader_texture_set(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[Zero])], &[Arguments(&[Bits(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_32b0, methods::invoke_argument(Ptr, Ptr)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0040_1460, &[Sample(2)]),
                ],
                &[Arguments(&[Sample(0), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_32e0, methods::test_memcmp(Ptr, u32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero])],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x00ec_4835, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0059_3450,
        methods::tes_file_invoke_tes_file_get_chunk_data(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0047_2890, &[Sample(2)]),
                Answer(0x0040_1680, &[Bits(1)]),
                Answer(0x0059_3370, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0047_2890, &[Sample(2)]),
                Answer(0x0040_1680, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0059_a6c0,
        methods::tes_caravan_card_init_item(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_aa80, &[Sample(2)]),
                Answer(0x0048_cd90, &[Sample(3)]),
                Answer(0x0047_b6a0, &[Sample(4)]),
                Answer(0x0048_4ab0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0059_b160,
        methods::tes_caravan_money_init_item(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0040_13e0, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0040_13e0, &[Zero]),
                Answer(0x0048_aa80, &[Sample(2)]),
                Answer(0x0047_b6a0, &[Sample(3)]),
                Answer(0x0048_4ab0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0059_b9f0,
        methods::tes_caravan_deck_construct(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Answer(0x0040_1000, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0096_a2d0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005a_6e10, methods::tesloadscreen_get_offset(Ptr, u32, u32) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_2c30, methods::tessound_get_offset(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Set32(Member(0, 0x3c), Bits(1)),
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
    Diff::new(entry!(0x005e_6790, methods::bgs_entry_point_function_data_one_value_load(Ptr, Ptr) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x0040_1660, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x0040_1660, &[Bits(4)]), Answer(0x0047_2890, &[Sample(3)]), Answer(0x0040_1680, &[Sample(4)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x0040_1660, &[Bits(4)]), Answer(0x0047_2890, &[Sample(3)]), Answer(0x0040_1680, &[Bits(1)]), Answer(0x0040_1080, &[Sample(5)])]], false).run().assert_same();
}

#[test]
fn conditions_from_005e6a60() {
    Diff::new(entry!(0x005e_6a60, methods::bgs_entry_point_function_data_leveled_list_compare(Ptr, Ptr) -> bool)).family(&FORMS).with_paths(&[&[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[At(0), Sample(1)]), Region(0,8), Region(2,8), Answer(0x00ec_43fb, &[At(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x005e_6c60,
        methods::bgs_entry_point_function_data_activate_choice_set_label(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 8),
                Answer(0x0040_1030, &[Sample(3)]),
                Answer(0x0044_a670, &[Sample(4)]),
                Answer(0x0040_1000, &[Sample(5)]),
                Answer(0x0040_46f0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_6d80, methods::bgs_entry_point_function_data_activate_choice_compare(Ptr, Ptr) -> bool)).family(&FORMS).with_paths(&[&[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])], &[Arguments(&[At(0), Sample(1)]), Region(0,8), Region(2,8), Set32(Member(0,4),Zero), Set32(Member(2,4),Bits(1)), Answer(0x00ec_43fb, &[At(2)])], &[Arguments(&[At(0), Sample(1)]), Region(0,8), Region(2,8), Set32(Member(0,4),Bits(0x8000_0000)), Set32(Member(2,4),Bits(1)), Answer(0x00ec_43fb, &[At(2)]), Answer(0x0040_8b20, &[Zero]), Answer(0x0041_3f40, &[Sample(6), Sample(7)]), Answer(0x005a_b240, &[Bits(1)])], &[Arguments(&[At(0), Sample(1)]), Region(0,8), Region(2,8), Set32(Member(0,4),Zero), Set32(Member(2,4),Zero), Answer(0x00ec_43fb, &[At(2)]), Answer(0x0041_3f40, &[Sample(6), Sample(7)]), Answer(0x005a_b240, &[Bits(1)])], &[Arguments(&[At(0), Sample(1)]), Region(0,8), Region(2,8), Set32(Member(0,4),Bits(0x8000_0000)), Set32(Member(2,4),Bits(0x1000)), Answer(0x00ec_43fb, &[At(2)]), Answer(0x0040_8b20, &[Bits(0x8000_0000)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x5e), Region(2,0x5e), Set32(Member(0,4),Bits(0x8000_0000)), Set32(Member(2,4),Bits(0x1000)), Set16(Member(0,0x5c),Zero), Set16(Member(2,0x5c),Zero), Answer(0x00ec_43fb, &[At(2)]), Answer(0x0040_8b20, &[Zero]), Answer(0x0041_3f40, &[Sample(6), Sample(7)]), Answer(0x005a_b240, &[Zero])]], false).run().assert_same();
    Diff::new(entry!(0x005e_95e0, methods::bgs_perk_entry_compare(Ptr, Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 5),
                    Region(1, 5),
                    Set8(Member(0, 4), Bits(1)),
                    Set8(Member(1, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 6),
                    Region(1, 6),
                    Set8(Member(0, 4), Bits(1)),
                    Set8(Member(1, 4), Bits(1)),
                    Set8(Member(0, 5), Zero),
                    Set8(Member(1, 5), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005e_9ba0,
        methods::bgs_quest_perk_entry_apply_perk_entry(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xd),
                Set32(Member(0, 8), Bits(1)),
                Set8(Member(0, 0xc), Zero),
                Answer(0x0060_d510, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_b550, methods::bgsperk_query_entry_priority(Ptr, Ptr) -> i32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x004f_6de0, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x004f_6de0, &[Bits(1), Bits(0x80), Sample(4), Sample(5)]),
                    Answer(0x004f_1540, &[Sample(6), Sample(7), Sample(8), Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x004f_6de0, &[Bits(0x81), Bits(0xc0), Zero, Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(
                        0x004f_6de0,
                        &[Bits(0x81), Bits(0xa0), Bits(0x2c), Bits(0x29)],
                    ),
                    Answer(0x004f_1540, &[Zero, Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(
                        0x004f_6de0,
                        &[Bits(0xc1), Bits(0xc8), Bits(0x24), Bits(0x24)],
                    ),
                    Answer(0x004f_1540, &[Bits(0xa2), Bits(0xa1), Bits(1), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_c330, methods::bgsquestobjective_get_c_display_text(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_c4d0, methods::destruct_6(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0060_ffe0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0060_ffe0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_c700, methods::clear_2(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 1),
                    Set8(Member(2, 0), Zero),
                    Answer(0x005a_8080, &[At(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 1),
                    Set8(Member(2, 0), Zero),
                    Answer(0x005a_8080, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_6df0,
        methods::tesclass_update_is_valid_skill(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x5d),
                Set8(Member(0, 0x5c), Zero),
                Answer(0x0047_f060, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x0047_f060, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_7bf0, methods::tescreature_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005f_0380, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005f_0380, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_9100, methods::tescreature_query_form_flags_test(Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0046_1580, &[Bits(1)])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x12c),
                    Answer(0x0046_1580, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_91d0, methods::tescreature_query_form_flags_test_2(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x12c),
                    Answer(0x0046_1580, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x0046_1580, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_9210, methods::tescreature_update_form_flags_test(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x12c),
                    Set32(Member(0, 0x128), Bits(1)),
                    Answer(0x0046_1580, &[Zero]),
                    Answer(0x0047_dd50, &[Sample(3)]),
                    Answer(0x0040_1000, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x12c),
                    Set32(Member(0, 0x128), Zero),
                    Answer(0x0046_1580, &[Bits(0x80)]),
                    Answer(0x0047_dd50, &[Sample(3)]),
                    Answer(0x0040_1000, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x12c),
                    Set32(Member(0, 0x128), Bits(0x8000_0000)),
                    Answer(0x0046_1580, &[Bits(0x80)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x12c),
                    Set32(Member(0, 0x128), Zero),
                    Answer(0x0046_1580, &[Bits(0x80)]),
                    Answer(0x0047_dd50, &[Sample(3)]),
                    Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                    Answer(0x005f_0360, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_a120, methods::tescreature_test_limit(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0040_1170, &[Bits(0x1e)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0040_1170, &[Zero, Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0040_1170, &[Bits(0x28)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0040_1170, &[Bits(0x2c), Bits(0x28)]),
                    Answer(0x0046_e8c0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_a2e0, methods::tescreature_get_p_body_part_data(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x148),
                    Set32(Member(0, 0x144), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x148),
                    Set32(Member(0, 0x144), Zero),
                    Set32(Global(0x011c_afec), Sample(2)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_005fd5c0() {
    Diff::new(entry!(
        0x005f_d5c0,
        methods::tesfaction_invoke_form_save_game(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Answer(0x0048_4c20, &[Sample(2)]),
                Answer(0x0048_c400, &[Sample(3)]),
                Answer(0x0048_4ce0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0048_4c20, &[Sample(2)]),
                Answer(0x0048_c400, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_d610,
        methods::tesfaction_invoke_form_load_game(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(2), Sample(2)]),
                Answer(0x0048_4c50, &[Sample(3)]),
                Answer(0x0048_c640, &[Sample(4)]),
                Answer(0x0048_4d00, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Answer(0x0048_4c50, &[Sample(3)]),
                Answer(0x0048_c640, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_de80,
        methods::tes_hair_update_dynamic_cast(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x49),
                Region(0, 0x49),
                Set8(Member(2, 0x48), Zero),
                Set8(Member(0, 0x48), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_ded0, methods::tes_hair_test_dynamic_cast(Ptr, u32) -> bool))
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
                    Region(2, 0x49),
                    Region(0, 0x49),
                    Set8(Member(2, 0x48), Zero),
                    Set8(Member(0, 0x48), Zero),
                    Answer(0x00ec_43fb, &[At(2)]),
                    Answer(0x0048_5270, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_e0f0, methods::get_offset_15(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x4c), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x4c), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_e400, methods::invoke_holder(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Global(0x011c_b6a0), Sample(4)),
                    Answer(0x0045_16b0, &[Bits(1)]),
                    Answer(0x0042_26e0, &[Sample(3)]),
                    Answer(0x0084_3150, &[Sample(5)]),
                    Answer(0x0043_6aa0, &[Sample(8)]),
                    Answer(0x0068_0fe0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Answer(0x0045_16b0, &[Zero]),
                    Answer(0x0043_6aa0, &[Sample(8)]),
                    Answer(0x0068_0fe0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Answer(0x0045_16b0, &[Bits(1)]),
                    Answer(0x0042_26e0, &[Bits(1)]),
                    Answer(0x0043_6aa0, &[Sample(8)]),
                    Answer(0x0068_0fe0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Global(0x011c_b6a0), Sample(4)),
                    Answer(0x0045_16b0, &[Bits(1)]),
                    Answer(0x0042_26e0, &[Zero]),
                    Answer(0x0084_3150, &[Bits(1)]),
                    Answer(0x0040_13e0, &[Sample(6)]),
                    Answer(0x0043_6aa0, &[Sample(8)]),
                    Answer(0x0068_0fe0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Global(0x011c_b6a0), Sample(4)),
                    Answer(0x0045_16b0, &[Bits(1)]),
                    Answer(0x0042_26e0, &[Zero]),
                    Answer(0x0084_3150, &[Bits(1)]),
                    Answer(0x0040_13e0, &[Bits(1)]),
                    Answer(0x005f_f610, &[Sample(7)]),
                    Answer(0x0043_6aa0, &[Sample(8)]),
                    Answer(0x0068_0fe0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_e470,
        methods::tes_idle_form_update_dynamic_cast(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x40),
                Region(0, 0x40),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0043_6aa0, &[Sample(4), Sample(5)]),
                Answer(0x0068_0a70, &[Sample(6)]),
                Answer(0x005f_f200, &[Sample(7)]),
                Answer(0x0040_77c0, &[Sample(12)]),
                Answer(0x005f_f220, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x40),
                Region(0, 0x40),
                Answer(0x00ec_43fb, &[At(2)]),
                Answer(0x0048_51b0, &[Sample(3)]),
                Answer(0x0043_6aa0, &[Sample(4), Sample(5)]),
                Answer(0x0068_0a70, &[Sample(6)]),
                Answer(0x005f_f200, &[Sample(7)]),
                Answer(0x0040_77c0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_e770, methods::update_allocate(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Zero),
                    Answer(0x0040_1000, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Zero),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0058_b3f0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_f220,
        methods::tesidleform_set_c_anim_data(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x39),
                Set8(Member(0, 0x38), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x39),
                Set8(Member(0, 0x38), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_f4a0, methods::get_offset_16(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x44),
                    Region(1, 0x10),
                    Set32(Member(0, 0x40), At(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_f4d0, methods::ni_form_array_query_form_at(Ptr, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(1)),
                    Answer(0x004d_6170, &[Sample(3)]),
                    Answer(0x00ec_43fb, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_f520, methods::ni_form_array_get_index_for_form_2(Ptr, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x44),
                    Set32(Member(0, 0x40), Bits(1)),
                    Answer(0x004d_6100, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_f770, methods::idle_data_query_range(Ptr) -> u8))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3b),
                    Set8(Member(0, 0x39), Zero),
                    Set8(Member(0, 0x3a), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3b),
                    Set8(Member(0, 0x39), Bits(0x80)),
                    Set8(Member(0, 0x3a), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3b),
                    Set8(Member(0, 0x39), Bits(0x80)),
                    Set8(Member(0, 0x3a), Bits(4)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3b),
                    Set8(Member(0, 0x39), Bits(0xff)),
                    Set8(Member(0, 0x3a), Bits(4)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3b),
                    Set8(Member(0, 0x39), Bits(0xf6)),
                    Set8(Member(0, 0x3a), Bits(0xf7)),
                    Answer(0x0094_4460, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_1000, methods::construct_4(Ptr, u16, u16) -> Ptr))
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
    Diff::new(entry!(0x0060_1800, methods::race_face_offset_coord_get_p_alternate_face_offset_coord(Ptr) -> Ptr)).family(&FORMS).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x1b8), Set32(Member(0,0x1b4),Zero)], &[Arguments(&[At(0)]), Region(0,0x1b8), Set32(Member(0,0x1b4),Bits(1))]], false).run().assert_same();
    Diff::new(entry!(0x0060_3220, methods::tesnpc_query_strcmp(Ptr, Ptr) -> i32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[Arguments(&[At(0), At(1)]), Region(0, 4), Region(1, 4)],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Bits(0x4000_0000)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(1, 0), Bits(1)),
                    Answer(0x0040_8da0, &[Sample(4), Sample(5)]),
                    Answer(0x0040_8b20, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00603ad0() {
    Diff::new(entry!(
        0x0060_3ad0,
        methods::tesnpc_get_face_coord(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x114),
                Set32(Member(0, 0x110), Zero),
                Answer(0x0065_21f0, &[Sample(2)]),
                Answer(0x0065_21e0, &[Sample(4)]),
                Answer(0x0065_29a0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x114),
                Set32(Member(0, 0x110), Bits(1)),
                Answer(0x0065_21f0, &[Sample(2)]),
                Answer(0x0060_1800, &[Sample(6)]),
                Answer(0x005f_0cc0, &[Sample(7)]),
                Answer(0x005d_9fb0, &[Sample(8)]),
                Answer(0x0065_2af0, &[Sample(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_3f90, methods::tesnpc_get_form_health(Ptr) -> i32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(0x8000_0000)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_72c0, methods::ni_pointer_query_offset(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x14),
                    Set32(Member(0, 8), At(1)),
                    Set32(Member(1, 0x10), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x14),
                    Set32(Member(0, 8), At(1)),
                    Set32(Member(1, 0x10), Bits(0x1000_0000)),
                    Answer(0x0043_fad0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_7310, methods::tesnpc_get_extra_data(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1)]),
                    Answer(0x0060_7340, &[Sample(1)]),
                    Answer(0x00a5_bdd0, &[Sample(2)]),
                ],
                &[Arguments(&[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_7370,
        methods::tesnpc_init_head(Ptr, Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x1cc),
                Set32(Member(0, 0x1c4), Zero),
                Answer(0x0066_b0d0, &[Sample(3), Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x1c8),
                Set32(Member(0, 0x1c4), Bits(1)),
                Answer(0x0066_b0d0, &[Sample(3), Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x1d2),
                Set32(Member(0, 0x1c4), Zero),
                Set32(Member(0, 0x1c8), Zero),
                Set32(Member(0, 0x110), Bits(1)),
                Set16(Member(0, 0x1d0), Zero),
                Answer(0x0066_b0d0, &[Sample(3), Sample(4)]),
                Answer(0x0061_3c50, &[Sample(8)]),
                Answer(0x0060_7350, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_8e00, methods::tesnpc_invoke_mask(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(0x200)]),
                    Answer(0x005f_18c0, &[Sample(2)]),
                    Answer(0x0048_4ce0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005f_18c0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_8e80,
        methods::tesnpc_invoke_mask_2(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(0x200), Sample(2)]),
                Answer(0x005f_1b30, &[Sample(3)]),
                Answer(0x0048_4d00, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Sample(2)]),
                Answer(0x005f_1b30, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_9bf0, methods::tesnpc_test_file_get_form_type(Ptr, Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), Bits(0x2000)]),
                    Region(0, 0x1ec),
                    Set32(Member(0, 0x1e8), Bits(1)),
                    Set8(Global(0x0118_71f8), Zero),
                    Answer(0x0047_0c70, &[Bits(1)]),
                    Answer(0x0047_23a0, &[Bits(1)]),
                    Answer(0x0047_2660, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x2000)]),
                    Region(0, 0x1ec),
                    Set32(Member(0, 0x1e8), Bits(1)),
                    Answer(0x0047_0c70, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x2000)]),
                    Region(0, 0x1ec),
                    Set32(Member(0, 0x1e8), Bits(1)),
                    Answer(0x0047_0c70, &[Bits(4)]),
                    Answer(0x0047_23a0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x2000)]),
                    Region(0, 0x1ec),
                    Set32(Member(0, 0x1e8), Bits(1)),
                    Set8(Global(0x0118_71f8), Zero),
                    Answer(0x0047_0c70, &[Bits(4)]),
                    Answer(0x0047_23a0, &[Bits(2)]),
                    Answer(0x0047_2660, &[Zero]),
                    Answer(0x008d_8ac0, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_b860, methods::tesnpc_get_first(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0xc), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_b980, methods::tesnpc_get(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), At(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_bd20, methods::tesnpc_construct_2(Ptr, u16, u16) -> Ptr))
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
    Diff::new(entry!(0x0060_bd90, methods::tesnpc_query_array_grow(Ptr, u32, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x0001_0000), Sample(2)]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Bits(1)),
                    Set16(Member(0, 0xe), Zero),
                    Answer(0x0060_bef0, &[Sample(5)]),
                    Answer(0x0060_c120, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 0xa),
                    Set16(Member(0, 8), Bits(1)),
                    Answer(0x0060_c120, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_6470, methods::tes_reputation_save(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_e370, &[Sample(3)]),
                    Answer(0x0047_a240, &[Sample(4)]),
                    Answer(0x0040_1500, &[Bits(1), Sample(8)]),
                    Answer(0x0050_3210, &[Sample(6)]),
                    Answer(0x0048_5e20, &[Sample(7)]),
                    Answer(0x0048_5680, &[Sample(10)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_e370, &[Sample(3)]),
                    Answer(0x0047_a240, &[Sample(4)]),
                    Answer(0x0040_1500, &[Zero, Sample(8)]),
                    Answer(0x0048_5e20, &[Sample(7)]),
                    Answer(0x0048_5680, &[Sample(10)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_55a0, &[Sample(1)]),
                    Answer(0x0048_7010, &[Sample(2)]),
                    Answer(0x0048_e370, &[Sample(3)]),
                    Answer(0x0047_a240, &[Sample(4)]),
                    Answer(0x0040_1500, &[Sample(5), Bits(1)]),
                    Answer(0x0048_5e20, &[Sample(7)]),
                    Answer(0x0050_3210, &[Sample(9)]),
                    Answer(0x0048_5680, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_66e0, methods::tesreputation_query_string_length(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0048_cee0, &[Bits(1)]),
                    Answer(0x0040_8da0, &[Sample(2)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x0048_cee0, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_6c20, methods::invoke_setting_value(Ptr, u8)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 4),
                    Answer(0x0040_3e20, &[At(2)]),
                    Answer(0x0061_5730, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Region(2, 4),
                    Answer(0x0040_3e20, &[At(2)]),
                    Answer(0x0061_5730, &[Sample(4)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_6de0, methods::tes_response_get_response_text(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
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
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00617270() {
    Diff::new(entry!(0x0061_7270, methods::tes_race_form_get_form_race(u32) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 8),
                    Answer(0x00ec_43fb, &[At(1)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x00ec_43fb, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_c120, methods::construct_6(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x18)],
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x18),
                    Answer(0x0096_afc0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_cdc0, methods::testopicinfo_set_step(Ptr, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x26),
                    Set8(Member(0, 0x25), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x26),
                    Set8(Member(0, 0x25), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0061_dad0,
        methods::testopicinfo_load_game(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Sample(2)]),
                Region(0, 0x23),
                Set8(Member(0, 0x22), Zero),
                Answer(0x0048_4c50, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero, Sample(2)]),
                Answer(0x0048_4c50, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0061_db00,
        methods::testopicinfo_update_form_4534_f0(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x23),
                Set8(Member(0, 0x22), Zero),
                Answer(0x0045_34f0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Answer(0x0045_34f0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0061_e720, methods::testopicinfo_get_offset(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x27),
                    Set8(Member(0, 0x26), Bits(0x10)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x27),
                    Set8(Member(0, 0x26), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x27),
                    Set8(Member(0, 0x26), Bits(0x20)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0064_5320,
        methods::combatformulas_clear_weapon_flags(Ptr, bool)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x101),
                Set8(Member(0, 0x100), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x101),
                Set8(Member(0, 0x100), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0064_7b70, methods::object_get_3(i32, i32) -> i32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Bits(1), Zero])],
                &[Arguments(&[Bits(0xc000_0001), Bits(0xe000_0000)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_08b0, methods::tes_package_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x80),
                    Set32(Global(0x011c_3f2c), Sample(2)),
                    Set32(Global(0x011d_df38), Sample(5)),
                    Answer(0x0042_26e0, &[Zero]),
                    Answer(0x0042_ce10, &[Sample(6)]),
                    Answer(0x0041_ca90, &[Sample(7), Sample(8)]),
                    Answer(0x0067_4d70, &[Sample(10)]),
                    Answer(0x0067_0a50, &[Sample(11)]),
                    Answer(0x0067_da80, &[Sample(12), Sample(13), Sample(14)]),
                    Answer(0x0068_08b0, &[Sample(15)]),
                    Answer(0x0048_3710, &[Sample(16)]),
                    Answer(0x0048_3630, &[Sample(17)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Global(0x011c_3f2c), Sample(2)),
                    Answer(0x0042_26e0, &[Bits(1)]),
                    Answer(0x0067_4d70, &[Sample(10)]),
                    Answer(0x0067_0a50, &[Sample(11)]),
                    Answer(0x0067_da80, &[Sample(12), Sample(13), Sample(14)]),
                    Answer(0x0068_08b0, &[Sample(15)]),
                    Answer(0x0048_3710, &[Sample(16)]),
                    Answer(0x0048_3630, &[Sample(17)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x80),
                    Set32(Global(0x011c_3f2c), Sample(2)),
                    Set32(Global(0x011d_df38), Sample(5)),
                    Answer(0x0042_26e0, &[Zero]),
                    Answer(0x0042_ce10, &[Bits(1)]),
                    Answer(0x0097_0810, &[Sample(9)]),
                    Answer(0x0067_4d70, &[Sample(10)]),
                    Answer(0x0067_0a50, &[Sample(11)]),
                    Answer(0x0067_da80, &[Sample(12), Sample(13), Sample(14)]),
                    Answer(0x0068_08b0, &[Sample(15)]),
                    Answer(0x0048_3710, &[Sample(16)]),
                    Answer(0x0048_3630, &[Sample(17)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0067_adc0,
        methods::packagedataambush_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0067_0b30, &[Sample(3)]),
                Answer(0x0067_ad70, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x0067_ad70, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_afc0,
        methods::tes_ambush_package_data_save(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0048_56d0, &[Sample(1)]),
                Answer(0x0067_f6c0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x0048_56d0, &[Sample(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_b280,
        methods::packagedatadialogue_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x0067_0b30, &[Sample(3)]),
                Answer(0x0067_ad70, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Answer(0x0067_ad70, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_b920,
        methods::tes_dialogue_package_data_init_load_game(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x0067_fc50, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0067_b9b0, methods::packagedataeat_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x0067_0b30, &[Sample(3)]),
                    Answer(0x0067_ad70, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                    Answer(0x0067_ad70, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_bbb0, methods::tes_eat_package_data_save(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x0048_56d0, &[Sample(1)]),
                    Answer(0x0067_f6c0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                    Answer(0x0048_56d0, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_bca0, methods::tes_package_data_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(1)),
                    Answer(0x0067_0b30, &[Sample(3)]),
                    Answer(0x0067_ad70, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                    Answer(0x0067_ad70, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_0067bfa0() {
    Diff::new(entry!(
        0x0067_bfa0,
        methods::tes_use_item_package_data_init_load_game(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0067_fc50, &[Sample(3)]),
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
        0x0067_c080,
        methods::packagedatafollow_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0067_0b30, &[Sample(3)]),
                Answer(0x0067_ad70, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x0067_ad70, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_c7d0,
        methods::packagedatauseitem_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0067_0b30, &[Sample(3)]),
                Answer(0x0067_ad70, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x0067_ad70, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_c9d0,
        methods::tes_use_item_package_data_save(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0048_56d0, &[Sample(1)]),
                Answer(0x0067_f6c0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x0048_56d0, &[Sample(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_ccd0,
        methods::tes_use_weapon_package_data_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x007b_3fa0, &[Sample(3)]),
                Answer(0x0067_ad70, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Zero),
                Answer(0x0067_ad70, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0067_0b30, &[Sample(5)]),
                Answer(0x0067_ad70, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0067_d8b0,
        methods::tes_use_weapon_package_data_init_load_game(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0068_0830, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x0067_fc50, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0067_d940, methods::packagedatauseweapon_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0067_d970, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0067_d970, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0067_d9e0,
        methods::use_weapon_actor_package_data_handle_deleted_reference(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0067_dbf0, methods::package_event_action_compare(Ptr, u32) -> bool))
        .family(&FORMS)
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
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(0, 8), Bits(1)),
                    Set32(Member(1, 8), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(1, 8), Zero),
                    Set32(Member(0, 4), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(1, 8), Zero),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(1, 4), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(1, 8), Zero),
                    Set32(Member(0, 4), Bits(1)),
                    Set32(Member(1, 4), Bits(1)),
                    Answer(0x005a_b240, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0067_dc80,
        methods::package_event_action_save(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(3, 0x10),
                Set32(Member(0, 0), At(3)),
                Set32(Member(0, 8), Zero),
                Answer(0x0048_56d0, &[Sample(2)]),
                Answer(0x0048_5910, &[Sample(5), Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 0), Zero),
                Set32(Member(0, 8), Zero),
                Answer(0x0048_56d0, &[Sample(2)]),
                Answer(0x0048_5910, &[Sample(5), Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(6, 0x10),
                Set32(Member(0, 0), Zero),
                Set32(Member(0, 8), At(6)),
                Answer(0x0048_56d0, &[Sample(2)]),
                Answer(0x0048_5910, &[Sample(5), Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(6, 0x10),
                Set32(Member(0, 0), Zero),
                Set32(Member(0, 8), At(6)),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0048_56d0, &[Sample(2)]),
                Answer(0x0048_5910, &[Sample(5), Sample(10)]),
                Answer(0x005a_be00, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0067_f1c0, methods::packagelocation_get_i_rad(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(0xff)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set8(Member(0, 0), Bits(0xbf)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0067_f1f0,
        methods::packagelocation_clear_i_rad_2(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set8(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 1),
                Set8(Member(0, 0), Bits(0xff)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0067_f3e0, methods::package_location_get_loc_cell(Ptr) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set8(Member(0, 0), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(0x41)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_f430, methods::package_location_get_loc_object(Ptr) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set8(Member(0, 0), Bits(4)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(0x84)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_f480, methods::package_location_get_loc_object_type(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set8(Member(0, 0), Bits(5)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(0x45)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0085_4e40,
        methods::tessaveloadgame_add_flags(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00854e70() {
    Diff::new(entry!(
        0x0085_4e70,
        methods::tessaveloadgame_remove_flags(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0085_5660, methods::tessaveloadgame_initialize(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Answer(0x0040_1000, &[Bits(1), Sample(4)]),
                    Answer(0x0086_3420, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Answer(0x0040_1000, &[Zero, Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Answer(0x0040_1000, &[Sample(1), Bits(1)]),
                    Answer(0x0096_a2d0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_5b60, methods::tessaveloadgame_get_i_size(Ptr, Ptr) -> i32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set16(Member(0, 0xa), Bits(1)),
                    Set16(Member(1, 0xa), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set16(Member(0, 0xa), Bits(0x4001)),
                    Set16(Member(1, 0xa), Bits(0x5000)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_f810, methods::tessaveloadgame_get_offset(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x8c),
                    Set32(Member(0, 0x88), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x8c),
                    Region(1, 0x2c),
                    Set32(Member(0, 0x88), At(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00438f30() {
    Diff::new(entry!(0x0043_8f30, methods::get_offset(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set16(Member(0, 0xe), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_fac0, methods::object_get(Ptr, u32) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[Sample(0), At(1)]), Region(1, 8)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_1580, methods::tesdatahandler_get_offset(Ptr, u32) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 8)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_fdd0, methods::tesdatahandler_get_offset_2(Ptr, u32) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x3c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_fe90, methods::tesdatahandler_get(Ptr, u8) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Zero]),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_24c0, methods::tesfile_query_form_header_size(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x26c),
                Answer(0x0047_1840, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_b4d0, methods::get_step(Ptr, u16) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Zero]),
                Region(0, 0xe),
                Set16(Member(0, 0xc), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_fd90, methods::tes_animation_has_kf_files(Ptr) -> bool))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_0ad0, methods::tesbipedmodelform_get_offset(Ptr, Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 8), Region(1, 8)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_af70, methods::tesmodeltextureswap_get_bool(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x0109_b220), Sample(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0048_e3b0, methods::tes_texture_is_texture_chunk(u32) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_37c0, methods::tes_anim_group_is_aim_action(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x12),
                Set16(Member(0, 0x10), Zero),
                Answer(0x005f_2630, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_37e0, methods::tes_anim_group_is_attack_action(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x12),
                Set16(Member(0, 0x10), Zero),
                Answer(0x005f_2540, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0049_3830, methods::get_offset_2(Ptr) -> bool))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x10c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_46b0, methods::get_stride(Ptr, i32) -> u32))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_1030, methods::get_mask(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[At(0)]), Region(0, 2), Set16(Member(0, 0), Zero)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_004b1050() {
    Diff::new(entry!(0x004b_1050, methods::get_mask_2(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[At(0)]), Region(0, 4), Set16(Member(0, 2), Zero)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_59a0, methods::globalfunc_get_step(Ptr) -> i32))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[At(0)]), Region(0, 5), Set8(Member(0, 4), Zero)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_59d0, methods::globalfunc_get_step_2(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x11),
                Set8(Member(0, 0x10), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5b00, methods::globalfunc_get_step_3(Ptr, u16) -> u32))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0), Zero]), Region(0, 0x38)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_5fa0, methods::globalfunc_test_extra_data_test(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0044_8a60, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_70d0, methods::globalfunc_get_step_4(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x40)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_c3f0, methods::read_global_global_pointer_slot() -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[Arguments(&[]), Set32(Global(0x011c_73b4), Sample(0))]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004b_c400, methods::query_setting_value_byte() -> u8))
        .family(&FORMS)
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
    Diff::new(entry!(0x004d_7d50, methods::get_offset_3(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_8610, methods::query_offset(Ptr, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Answer(0x0062_e150, &[At(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_8670, methods::get_offset_4(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x18)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004e_2160, methods::query_setting_value() -> u8))
        .family(&FORMS)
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
    Diff::new(entry!(0x004e_2190, methods::get_offset_5(Ptr) -> Ptr))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x8c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_a950, methods::get_offset_6(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[At(0)]), Region(0, 2), Set8(Member(0, 1), Zero)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004f_c130, methods::movable_static_data_get(Ptr, Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 1),
                Region(1, 1),
                Set8(Member(0, 0), Zero),
                Set8(Member(1, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004f_c420,
        methods::bgsplaceablewater_invoke_set_flag_bits(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Zero]),
            Answer(0x004f_c990, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_004fd420() {
    Diff::new(entry!(0x004f_d420, methods::test(Ptr, u32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Answer(0x004e_a950, &[At(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_1c90, methods::query(Ptr, u32, u8) -> i32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 4),
                Answer(0x0040_8a80, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_4e00, methods::get_shift(Ptr, u32) -> u32))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_4e20, methods::get_stride_2(Ptr, u32) -> u32))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_7040, methods::teseffectshader_test_data(Ptr, u32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 1),
                Set8(Member(2, 0), Zero),
                Answer(0x0050_0940, &[At(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_7d80, methods::get_offset_7(Ptr) -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xe0)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_94f0, methods::tes_furniture_is_sleep_marker(u32) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9b40, methods::get_offset_8(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x65),
                Set8(Member(0, 0x64), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9bb0, methods::get_offset_9(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x65),
                Set8(Member(0, 0x64), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_9c20, methods::get_offset_10(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x65),
                Set8(Member(0, 0x64), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_e690, methods::destruct_2(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0050_c840, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_04d0, methods::query_memchr(u32, u32, u32) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), At(2)]),
                Region(2, 1),
                Set8(Member(2, 0), Zero),
                Answer(0x00ec_a2e0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_13d0, methods::get_mask_3(Ptr) -> bool))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_73d0, methods::destruct_3(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0051_6210, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_94d0, methods::address_of_offset(Ptr) -> bool))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x90)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_c330, methods::tesobjecttree_test_pair_equals(Ptr, u32) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0045_2df0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_0051cee0() {
    Diff::new(entry!(0x0051_cee0, methods::tesobjecttree_query_object() -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x10),
                Answer(0x0066_4840, &[At(0)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0052_3020, methods::tes_value_form_query_form_get_save_size(Ptr, u32) -> u16),
    )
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
    Diff::new(entry!(0x0052_4c90, methods::tesobjectweap_read_global() -> u32))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011d_eb7c), Sample(0)),
                Answer(0x0066_29f0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_bad0, methods::tesimagespacemodifier_get_offset(Ptr) -> Ptr))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0052_d180, methods::tesimagespacemodifier_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0041_4430, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_cba0, methods::hit_me_get_offset(Ptr, u32) -> bool))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x5c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0058_e800, methods::destruct_5(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0058_dbe0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_b270, methods::save_get_step(Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_8d40, methods::bgsnote_address_of_c_type(Ptr) -> i32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x7d),
                Set8(Member(0, 0x7c), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_b680, methods::bgsperk_get_offset(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xa),
                Set16(Member(0, 8), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_c6e0, methods::test_quest_flags(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 1),
                Set8(Member(1, 0), Zero),
                Answer(0x005a_8080, &[At(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_5930, methods::get_offset_13(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x5e),
                Set16(Member(0, 0x5c), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_5f60, methods::get_offset_14(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x5e),
                Set16(Member(0, 0x5c), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_6dd0, methods::tesclass_address_of_c_training_skill(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x5d),
                Set8(Member(0, 0x5c), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_7b50,
        methods::tescreature_invoke_argument(Ptr, u8, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Zero, Zero]),
            Answer(0x0047_dd50, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_9010,
        methods::tescreature_invoke_actor_base_data_set_flag(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0047_dd50, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_005fc1d0() {
    Diff::new(entry!(0x005f_c1d0, methods::tes_eyes_save(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x31),
                Set8(Member(0, 0x30), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_e370, &[Sample(3)]),
                Answer(0x0048_58f0, &[Sample(5)]),
                Answer(0x0048_5680, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_c4d0, methods::tes_eyes_get_offset(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x31),
                Set8(Member(0, 0x30), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_c530, methods::tes_eyes_get_offset_2(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x31),
                Set8(Member(0, 0x30), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_c590, methods::tes_eyes_get_offset_3(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x31),
                Set8(Member(0, 0x30), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_dc50, methods::tes_hair_save(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x49),
                Set8(Member(0, 0x48), Zero),
                Answer(0x0048_55a0, &[Sample(1)]),
                Answer(0x0048_7010, &[Sample(2)]),
                Answer(0x0048_91d0, &[Sample(3)]),
                Answer(0x0048_e370, &[Sample(4)]),
                Answer(0x0048_58f0, &[Sample(6)]),
                Answer(0x0048_5680, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_df40, methods::tes_hair_get_offset(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x49),
                Set8(Member(0, 0x48), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_f160, methods::tes_idle_form_get_idle_anim_group_section(Ptr) -> u32))
        .family(&FORMS)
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
    Diff::new(entry!(0x0060_44c0, methods::tesnpc_address_of_p_face_npc(Ptr) -> Ptr))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x1f4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_5d20, methods::tesnpc_query_get_bool_setting_value() -> u8))
        .family(&FORMS)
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
    Diff::new(entry!(0x0060_5d50, methods::tesnpc_query_get_bool_setting_value_2() -> u8))
        .family(&FORMS)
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
    Diff::new(entry!(0x0060_8d80, methods::tesnpc_test_limit(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x004f_8960, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_b370, methods::tesnpc_construct(Ptr, Ptr, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x20),
                Answer(0x0065_78b0, &[Sample(4)]),
                Answer(0x004b_0680, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_b3b0,
        methods::tesnpc_invoke_vector_element_address(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x20),
            Answer(0x0065_78b0, &[Sample(3)]),
            Answer(0x0040_3d30, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_d8d0, methods::test_quest_flags_2(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 1),
                Set8(Member(1, 0), Zero),
                Answer(0x005a_8080, &[At(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_30c0, methods::tesrace_get_stride(Ptr, i32) -> Ptr))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_31a0, methods::tesrace_get_stride_2(Ptr, i32) -> Ptr))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
}

#[test]
fn queries_from_006151d0() {
    Diff::new(entry!(0x0061_51d0, methods::query_record() -> u32))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[]), Region(0, 4), Answer(0x0043_d4d0, &[At(0)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_9410, methods::testopic_get_offset(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x26),
                Set8(Member(0, 0x25), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_aed0, methods::testopic_get_offset_2(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x26),
                Set8(Member(0, 0x25), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_aef0, methods::testopic_get_offset_3(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x27),
                Set8(Member(0, 0x26), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_af10, methods::testopic_test_byte_3_c_address(Ptr) -> bool))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 1),
                Set8(Member(1, 0), Zero),
                Answer(0x005a_8080, &[At(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_b9f0, methods::testopic_get_offset_4(Ptr) -> i32))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_3c90, methods::ni_t_map_base_unsigned_char_bs_simple_list_load_form_header_p_is_keys_equal(Ptr, u8, u8) -> bool)).family(&FORMS).with_paths(&[&[Arguments(&[Sample(0), Zero, Zero])]], false).run().assert_same();
    Diff::new(entry!(0x0096_afc0, methods::allocate_words(u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x00aa_1070, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00460160() {
    Diff::new(entry!(
        0x0046_0160,
        methods::tesdatahandler_initialize_globals_flag()
    ))
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[]), Set32(Global(0x011c_a830), Sample(0))]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0046_0190,
        methods::tesdatahandler_initialize_globals_flag_2()
    ))
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[]), Set32(Global(0x011c_9520), Sample(0))]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_1110,
        methods::tesfile_set_file_header_info(Ptr, f32)
    ))
    .family(&FORMS)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x3e0)]], true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_31c0, methods::tesfile_set_m_flags(Ptr, u32)))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x3ec)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_3210,
        methods::tesfile_initialize_file_header_info(Ptr, u8)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Zero]),
            Region(0, 0x40d),
            Set8(Member(0, 0x40c), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0047_3ce0,
        methods::tesfile_set_default_buffer_size(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x230),
            Set32(Global(0x0118_6740), Sample(2)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_91f0, methods::bgsdestructibleobjectform_construct(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(0x0048_6fa0, methods::construct_bucket_map(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(0x004a_4960, methods::initialize_offset_2(Ptr, u32, u32, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xc),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004a_49e0,
        methods::update_list_free_node(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0xc),
            Answer(0x0045_cee0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x004b_c420,
        methods::initialize_value_pair_first(f32, f32)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x011f_d874), Sample(2)),
            Set32(Global(0x011f_d878), Sample(3)),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004d_9000, methods::construct(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(0x004f_fa60, methods::initialize_offset_3(Ptr, Ptr) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(1, 4), Region(0, 8)]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_7570,
        methods::teseffectshader_set_offset(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x84)]], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_76e0,
        methods::teseffectshader_set_offset_2(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0xf8)]], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0050_7720,
        methods::teseffectshader_set_offset_3(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x104)]], true)
    .run()
    .assert_same();
}

#[test]
fn writes_from_00509890() {
    Diff::new(entry!(0x0050_9890, methods::tesfurniture_initialize_offset(Ptr, u8) -> Ptr))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Zero]),
                Region(0, 0xf),
                Set16(Member(0, 0xc), Zero),
                Set8(Member(0, 0xe), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_c990, methods::fld1_construct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xb8),
                Set32(Global(0x0102_49d8), Sample(4)),
                Answer(0x0050_c9e0, &[Sample(1)]),
                Answer(0x0040_3d30, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0050_dd20, methods::update_after_change(Ptr, f32)))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc8),
                Answer(0x004b_c2c0, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_9270, methods::clear_step(Ptr, u32)))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x10)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_9b80, methods::tesobjectdoor_construct(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(
        0x0051_f4f0,
        methods::tesobjectweap_set_critical_data(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x1d0)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0052_ce20,
        methods::tesimagespacemodifier_set(Ptr, f32)
    ))
    .family(&FORMS)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0058_dc90,
        methods::bgs_impact_data_update_memset(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x54),
            Set32(Global(0x0101_622c), Sample(2)),
            Set32(Global(0x0101_e580), Sample(5)),
            Set32(Global(0x0101_e57c), Sample(7)),
            Answer(0x0040_3d30, &[Sample(1)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0059_3210, methods::initialize_globals_3()))
        .family(&FORMS)
        .with_paths(
            &[&[Arguments(&[]), Set32(Global(0x011c_a898), Sample(0))]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_f190,
        methods::tesidleform_initialize_c_anim_data(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x39),
            Set8(Member(0, 0x38), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_1100, methods::construct_5(Ptr, u32) -> Ptr))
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
    Diff::new(entry!(0x0060_e680, methods::set_offset(Ptr, u32)))
        .family(&FORMS)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x58)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_c040, methods::packagedatafollow_construct(Ptr, f32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Answer(0x0067_ad20, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0067_c690, methods::packagedatapatrol_initialize(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 4),
                Answer(0x0067_da40, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0067_c6f0,
        methods::packagedatapatrol_update_action_assign(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(1, 4),
            Region(0, 4),
            Answer(0x0067_dad0, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0067_caa0, methods::tes_use_weapon_package_data_tes_use_weapon_package_data(Ptr) -> Ptr)).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x24), Set8(Member(0,0xc),Zero), Set8(Member(0,0xd),Zero), Set8(Member(0,0xe),Zero), Set8(Member(0,0xf),Zero), Set8(Member(0,0x10),Zero), Set8(Member(0,0x11),Zero), Set16(Member(0,0x12),Zero), Set16(Member(0,0x14),Zero), Set16(Member(0,0x16),Zero), Set32(Global(0x0101_62c0),Sample(16)), Answer(0x0067_ad20, &[Sample(1)])]], true).run().assert_same();
}

#[test]
fn writes_from_0067d8f0() {
    Diff::new(entry!(0x0067_d8f0, methods::actor_package_data_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x0067_d920, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0067_f110,
        methods::packagelocation_clear_i_rad(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Set8(Member(0, 0), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0085_72f0, methods::tessaveloadgame_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0085_7bd0,
        methods::tessaveloadgame_set_m_p_buffer(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x18)]], false)
    .run()
    .assert_same();
}

#[test]
fn slots_from_004601d0() {
    Diff::new(entry!(0x0046_01d0, methods::tes_data_handler_load_form(Ptr, Ptr) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Answer(0x0046_0250, &[Bits(1)]),
                    Slot(0, 0x20, &[Sample(3)]),
                    Answer(0x0048_44f0, &[Sample(4)]),
                    Answer(0x0047_1d60, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Answer(0x0046_0250, &[Zero]),
                    Slot(0, 0x20, &[Sample(3)]),
                    Answer(0x0047_1c20, &[Sample(5)]),
                    Answer(0x0048_44f0, &[Sample(6)]),
                    Answer(0x0047_1d60, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Answer(0x0046_0250, &[Sample(2)]),
                    Slot(0, 0x20, &[Sample(3)]),
                    Answer(0x0047_1c20, &[Sample(5)]),
                    Answer(0x0048_44f0, &[Sample(6)]),
                    Answer(0x0047_1d60, &[Bits(1)]),
                    Slot(0, 0xc8, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0046_0270, methods::tes_data_handler_save_form(Ptr, Ptr, u8) -> u8))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Zero]),
                    Region(0, 0x210),
                    Set32(Member(0, 0x20c), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero, Zero]),
                    Region(0, 0x210),
                    Set32(Member(0, 0x20c), Bits(0x2000_0000)),
                    Answer(0x0048_4e60, &[Bits(0x0020_0001)]),
                    Answer(0x0046_0340, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Zero, Zero]),
                    Region(0, 0x210),
                    Set32(Member(0, 0x20c), Bits(0x2000_0001)),
                    Answer(0x0048_4e60, &[Bits(0x2000_0001)]),
                    Answer(0x0047_1c20, &[Bits(1)]),
                    Answer(0x0046_0340, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1), Zero]),
                    Region(0, 0x210),
                    Region(1, 4),
                    Set32(Member(0, 0x20c), Bits(0x2000_0001)),
                    Answer(0x0048_4e60, &[Bits(0x2000_0001)]),
                    Answer(0x0047_1c20, &[Zero]),
                    Answer(0x0046_0250, &[Bits(1)]),
                    Slot(1, 0x34, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Zero]),
                    Region(0, 0x210),
                    Region(1, 0xc),
                    Set32(Member(0, 0x20c), Bits(0x2000_0001)),
                    Set32(Member(1, 8), Bits(0x20)),
                    Answer(0x0048_4e60, &[Bits(0x2000_0001)]),
                    Answer(0x0047_1c20, &[Zero]),
                    Answer(0x0046_0250, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1), Zero]),
                    Region(0, 0x210),
                    Region(1, 0xc),
                    Set32(Member(0, 0x20c), Bits(0x2000_0001)),
                    Set32(Member(1, 8), Zero),
                    Answer(0x0048_4e60, &[Bits(0x2000_0001)]),
                    Answer(0x0047_1c20, &[Zero]),
                    Answer(0x0046_0250, &[Zero]),
                    Slot(1, 0x28, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0047_5310, methods::destruct(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(1, 4),
                    Set32(Member(0, 0x14), At(1)),
                    Slot(1, 0x10, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_fe30,
        methods::tes_attack_damage_form_copy_component(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Answer(0x00ec_43fb, &[At(2)]),
                Slot(2, 0x10, &[Sample(3)]),
                Answer(0x0047_ff50, &[Sample(4)]),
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
        entry!(0x0047_fe80, methods::tes_attack_damage_form_compare_component(Ptr, Ptr) -> bool),
    )
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 4),
                Answer(0x00ec_43fb, &[At(2)]),
                Slot(0, 0x10, &[Sample(3)]),
                Slot(2, 0x10, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0047_fef0, methods::tesattackdamageform_query_dynamic_cast(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x00ec_43fb, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 4),
                    Answer(0x00ec_43fb, &[At(1)]),
                    Slot(1, 0x10, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_2d80,
        methods::tes_description_copy_component(Ptr, Ptr)
    ))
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
                Slot(2, 0x10, &[Sample(3)]),
                Answer(0x0040_37f0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_3100,
        methods::tes_enchantable_form_copy_component(Ptr, Ptr)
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
                Answer(0x004a_8ae0, &[Sample(5)]),
                Answer(0x0048_3170, &[Sample(6)]),
                Slot(2, 0x10, &[Sample(7)]),
                Answer(0x0041_fd00, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0048_73d0, methods::tes_health_form_get_form_health(Ptr) -> u32))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0048_72e0, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 4),
                    Answer(0x0048_72e0, &[At(1)]),
                    Slot(1, 0x10, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0048_cf00,
        methods::tes_sound_file_copy_component(Ptr, Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x0040_8da0, &[Sample(3)]),
                Slot(0, 0x10, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0048_e960,
        methods::tesvalueform_update_rt_dynamic_cast(Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(3, 4),
                Answer(0x00ec_43fb, &[At(3)]),
                Slot(3, 0x48, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Answer(0x00ec_43fb, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004a_4a40, methods::setting_construct(Ptr, u32, u32) -> Ptr))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(5, 4),
                Answer(0x0040_4920, &[Sample(3)]),
                Answer(0x0045_d180, &[At(5)]),
                Slot(5, 4, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004a_8b00, methods::query_pointer_getter(Ptr) -> u32))
        .family(&FORMS)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0068_38b0, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 4),
                    Answer(0x0068_38b0, &[At(1)]),
                    Slot(1, 0x38, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x004b_f0e0,
        methods::inventorychanges_initialize_fcontainerweight(Ptr)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(4, 4),
                Set32(Global(0x0101_2054), Sample(3)),
                Set32(Member(0, 4), At(4)),
                Slot(4, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x0101_2054), Sample(3)),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(4, 4),
                Set32(Global(0x0101_2054), Sample(3)),
                Set32(Member(0, 4), At(4)),
                Slot(4, 0x100, &[Bits(0x80)]),
                Slot(4, 0x30c, &[Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x004c_1c40, methods::inventorychanges_destruct()))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 4),
                    Set32(Global(0x011c_6444), At(0)),
                    Slot(0, 0x10, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011c_6444), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x004d_5c20, methods::miscstats_destruct(Ptr)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), At(1)),
                    Slot(1, 0, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_004d8530() {
    Diff::new(entry!(0x004d_8530, methods::query_slot(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0xd0, &[Sample(1)]),
                Answer(0x004b_5a80, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0050_18b0,
        methods::bgs_terminal_set_hacked(u32, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Answer(0x005d_43c0, &[Sample(2), Sample(4)]),
                Answer(0x0041_bf50, &[Sample(3)]),
                Answer(0x0041_be10, &[Sample(5)]),
                Slot(0, 0x48, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Answer(0x005d_43c0, &[Sample(2), Sample(4)]),
                Answer(0x0041_bf50, &[Sample(3)]),
                Answer(0x0041_be10, &[Sample(5)]),
                Slot(0, 0x48, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0051_2030, methods::tes_object_arma_init_item(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0040_13e0, &[Bits(1)])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x78),
                    Set32(Member(0, 0x74), Bits(1)),
                    Answer(0x0040_13e0, &[Zero]),
                    Answer(0x0047_8be0, &[Sample(5)]),
                    Answer(0x0048_0750, &[Sample(6)]),
                    Answer(0x0048_4ab0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x78),
                    Set32(Member(0, 0x74), Zero),
                    Answer(0x0040_13e0, &[Zero]),
                    Slot(0, 0x130, &[Sample(3)]),
                    Answer(0x005b_5e40, &[Sample(4)]),
                    Answer(0x0047_8be0, &[Sample(5)]),
                    Answer(0x0048_0750, &[Sample(6)]),
                    Answer(0x0048_4ab0, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0051_8e60, methods::tes_object_door_can_actor_ignore_lock(Ptr, Ptr, Ptr, u8, u8) -> u8)).family(&FORMS).family(&LEAVES).with_paths(&[&[Arguments(&[Bits(1), Zero, Sample(2), Zero, Zero])], &[Arguments(&[Bits(1), At(1), Sample(2), Zero, Zero]), Region(1,0x6c), Region(6,4), Set32(Member(1,0x68),At(6)), Set32(Global(0x011d_ea3c),Zero), Answer(0x0088_42c0, &[Bits(1)]), Slot(6,0x128, &[Zero]), Answer(0x0056_8e50, &[Bits(1)])], &[Arguments(&[Bits(1), At(1), Sample(2), Zero, Zero]), Region(1,4), Answer(0x0088_42c0, &[Zero]), Slot(1,0x448, &[Sample(10)]), Answer(0x0050_1fd0, &[Sample(11)])], &[Arguments(&[Bits(1), At(1), Sample(2), Zero, Zero]), Region(1,0x6c), Region(6,4), Set32(Member(1,0x68),At(6)), Set32(Global(0x011d_ea3c),Zero), Answer(0x0088_42c0, &[Bits(0x80)]), Slot(6,0x128, &[Bits(1)]), Slot(1,0x448, &[Sample(10)]), Answer(0x0050_1fd0, &[Sample(11)])], &[Arguments(&[Bits(1), At(1), Sample(2), Zero, Zero]), Region(1,0x6c), Region(6,4), Set32(Member(1,0x68),At(6)), Set32(Global(0x011d_ea3c),Zero), Answer(0x0088_42c0, &[Bits(0x80)]), Slot(6,0x128, &[Bits(1)]), Slot(1,0x448, &[Bits(1)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0051_8f80,
        methods::base_process_invoke_find_reference_for_3_d(u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0056_f930, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x24),
                Answer(0x0056_f930, &[At(1)]),
                Answer(0x0040_1170, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x24),
                Answer(0x0056_f930, &[At(1)]),
                Answer(0x0040_1170, &[Bits(0x1c)]),
                Answer(0x0047_7ba0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x24),
                Region(5, 0x6c),
                Set32(Global(0x011d_ea3c), At(5)),
                Answer(0x0056_f930, &[At(1)]),
                Answer(0x0040_1170, &[Bits(0x1c)]),
                Answer(0x0047_7ba0, &[Zero]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x24),
                Region(5, 0x6c),
                Region(7, 4),
                Set32(Global(0x011d_ea3c), At(5)),
                Answer(0x0056_f930, &[At(1)]),
                Answer(0x0040_1170, &[Bits(0x1c)]),
                Answer(0x0047_7ba0, &[Zero]),
                Answer(0x00ec_43fb, &[At(7)]),
                Slot(7, 0x610, &[Sample(8)]),
                Answer(0x0051_9020, &[Sample(9)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x24),
                Region(5, 0x6c),
                Region(7, 4),
                Set32(Global(0x011d_ea3c), At(5)),
                Answer(0x0056_f930, &[At(1)]),
                Answer(0x0040_1170, &[Bits(0x1c)]),
                Answer(0x0047_7ba0, &[Zero]),
                Answer(0x00ec_43fb, &[At(7)]),
                Slot(7, 0x610, &[Bits(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0058_0680, methods::initialize_offset_4(Ptr, u32)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x3430_0000)]),
                    Region(0, 0x84),
                    Slot(0, 0x4c, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x7430_0000)]),
                    Region(0, 0x84),
                    Slot(0, 0x48, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005e_6250,
        methods::bgsentrypointfunction_invoke_add_byte_chunk(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Slot(0, 4, &[Sample(1)]),
            Answer(0x0048_58f0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_7230,
        methods::bgs_entry_point_function_data_activate_choice_init_item(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Answer(0x0046_e8a0, &[Sample(2), Bits(1)]),
                Answer(0x0043_b2b0, &[Sample(3), Sample(6)]),
                Answer(0x004f_ffe0, &[Sample(4), Sample(8)]),
                Answer(0x005a_b400, &[Sample(5)]),
                Slot(1, 0x130, &[Sample(10)]),
                Answer(0x005b_5e40, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x3431_0000)]),
                Answer(0x0046_e8a0, &[Sample(2), Zero]),
                Answer(0x0043_b2b0, &[Sample(3), Sample(6)]),
                Answer(0x004f_ffe0, &[Sample(4), Sample(8)]),
                Answer(0x005a_b400, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_9ee0,
        methods::bgs_ability_perk_entry_apply_perk_entry(Ptr, Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Slot(1, 0x3e0, &[Sample(4)]),
                Answer(0x008c_3c40, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_9f20,
        methods::bgs_ability_perk_entry_remove_perk_entry(Ptr, Ptr, u32)
    ))
    .family(&FORMS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Slot(1, 0x3e4, &[Sample(4)]),
                Answer(0x008c_3c40, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_b460, methods::bgsperk_query_entry_rank(Ptr, Ptr) -> i32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Zero]),
                    Answer(0x004f_1540, &[Zero, Bits(1)]),
                ],
                &[
                    Arguments(&[Zero, Zero]),
                    Answer(0x004f_1540, &[Bits(0xa0), Bits(0x81), Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Zero, Zero]),
                    Answer(0x004f_1540, &[Bits(0xa0), Bits(0x81), Bits(1), Bits(0x80)]),
                    Answer(0x004f_6de0, &[Bits(1), Zero]),
                ],
                &[
                    Arguments(&[Zero, Zero]),
                    Answer(0x004f_1540, &[Bits(0xa0), Bits(0x81), Bits(1), Bits(0x80)]),
                    Answer(0x004f_6de0, &[Bits(1), Bits(0x80), Zero, Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Answer(0x004f_1540, &[Bits(0xa0), Bits(0x81), Bits(1), Bits(0x80)]),
                    Answer(0x004f_6de0, &[Bits(1), Bits(0x80), Bits(0xc8), Bits(0xc1)]),
                    Slot(0, 0x10, &[Zero]),
                    Slot(1, 0x10, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Answer(0x004f_1540, &[Bits(0xa0), Bits(0x81), Bits(1), Bits(0x80)]),
                    Answer(0x004f_6de0, &[Bits(1), Bits(0x80), Bits(0xc8), Bits(0xc1)]),
                    Slot(0, 0x10, &[Zero, Sample(12)]),
                    Slot(1, 0x10, &[Bits(0x8000_0001), Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Answer(0x004f_1540, &[Bits(0xa0), Bits(0x81), Bits(1), Bits(0x80)]),
                    Answer(0x004f_6de0, &[Bits(1), Bits(0x80), Bits(0xc8), Bits(0xc1)]),
                    Slot(0, 0x10, &[Zero, Bits(1)]),
                    Slot(1, 0x10, &[Bits(0x8000_0001), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_a0a0,
        methods::tes_creature_init_worn(Ptr, u32)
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
                Region(2, 0x6c),
                Set32(Member(2, 0x68), Zero),
                Answer(0x00ec_43fb, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x6c),
                Set32(Member(2, 0x68), Bits(1)),
                Answer(0x00ec_43fb, &[At(2), Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x6c),
                Region(4, 4),
                Set32(Member(2, 0x68), Bits(1)),
                Answer(0x00ec_43fb, &[At(2), At(4)]),
                Slot(4, 0x544, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_c970, methods::clear_offset(Ptr, u32, u8)))
        .family(&FORMS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Bits(1)]),
                    Region(0, 0x38),
                    Slot(0, 0x48, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0x38),
                    Slot(0, 0x48, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_d3d0,
        methods::tesfaction_invoke_reaction(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 4),
            Answer(0x0048_bfc0, &[Sample(3)]),
            Slot(0, 0x48, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_d400,
        methods::tesfaction_invoke_reaction_2(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 4),
            Answer(0x0048_c0b0, &[Sample(3)]),
            Slot(0, 0x48, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005f_d430,
        methods::tesfaction_invoke_offset(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 4),
            Answer(0x0048_c220, &[Sample(3)]),
            Slot(0, 0x48, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00601c70() {
    Diff::new(entry!(0x0060_1c70, methods::add_change_set_p_cl(Ptr, Ptr)))
        .family(&FORMS)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x134),
                Slot(0, 0x48, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}
