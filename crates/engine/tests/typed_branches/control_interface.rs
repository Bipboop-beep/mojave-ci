use super::*;
use engine_typed::interface::{control, INTERFACE};

#[test]
fn queries_from_007013e0() {
    Diff::new(entry!(0x0070_13e0, control::fadermanager_get_offset(Ptr) -> f32))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x011a_c3a0), Sample(2)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_7230, control::interfacemanager_test_offset(Ptr, u32) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Set32(Global(0x0101_6970), Sample(3)),
                Answer(0x005b_d5b0, &[Sample(4)]),
                Answer(0x00a1_b020, &[Sample(5)]),
                Answer(0x00ec_62c0, &[Sample(6)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0075_cf70,
        control::container_menu_do_leave(Ptr, u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x60),
            Answer(0x0070_0320, &[Sample(4), Sample(6), Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0077_f890,
        control::hudmainmenu_invoke_tile_offset(Ptr, i32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(2, 0x184),
            Region(0, 0x184),
            Set32(Global(0x011d_96c0), At(2)),
            Answer(0x00a0_11b0, &[Sample(4), Sample(8), Sample(12), Sample(16)]),
            Answer(
                0x00a0_12d0,
                &[Sample(6), Sample(10), Sample(14), Sample(18)],
            ),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_66e0,
        control::level_up_menu_set_display_string(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x011d_9fe4), Sample(2)),
            Set32(Global(0x011d_9fec), Sample(4)),
            Set32(Global(0x011d_9ff0), Sample(6)),
            Answer(0x00a0_11b0, &[Sample(3), Sample(5), Sample(7)]),
            Answer(0x00ec_62c0, &[Sample(8)]),
            Answer(0x0064_7b70, &[Sample(9)]),
            Answer(0x004a_8f20, &[Sample(10)]),
            Answer(0x0040_6d00, &[Sample(11)]),
            Answer(0x00a0_0940, &[Sample(12)]),
            Answer(0x00a0_1350, &[Sample(13)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0079_2760, control::lovetestermenu_run(Ptr) -> f64))
        .family(&INTERFACE)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x44)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x007b_3740, control::menu_option_get_value(Ptr) -> i32))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x00a0_11b0, &[Sample(2)]),
                Answer(0x00ec_62c0, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007b_39b0, control::racesexmenu_query_add_user_trait(Ptr) -> i32))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x00a0_0940, &[Sample(1)]),
                Answer(0x00a0_11b0, &[Sample(3)]),
                Answer(0x00ec_62c0, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00709430() {
    Diff::new(entry!(0x0070_9430, control::tes_object_weap_get_ammo_regen_rate(Ptr, bool) -> f64))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x1a8),
                    Answer(0x004b_cf60, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x1a8)],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_ee30, control::interfacemanager_read_global() -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Sample(0)),
                    Answer(0x004a_4080, &[Bits(1), Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Sample(0)),
                    Answer(0x004a_4080, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0071_57b0,
        control::interface_manager_clear_over_tile_target(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xd4),
                Set32(Member(0, 0xd0), Zero),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0xd4)],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xd4),
                Set32(Member(0, 0xcc), Zero),
                Set32(Member(0, 0xd0), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xd4),
                Set32(Member(0, 0xcc), Bits(1)),
                Set32(Member(0, 0xd0), Bits(1)),
                Answer(0x0070_0320, &[Sample(4), Sample(5)]),
                Answer(0x00a0_11b0, &[Sample(6)]),
                Answer(0x00ec_62c0, &[Sample(7)]),
                Answer(0x0071_7ef0, &[Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0071_6910, control::interface_manager_tile_is_accepting_events(Ptr, u32) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0071_4f00, &[Sample(2)]),
                Answer(0x00a0_9030, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0071_4f00, &[Sample(2)]),
                Answer(0x00a0_9030, &[Bits(1)]),
                Answer(0x00a0_11b0, &[Sample(4)]),
                Answer(0x00ec_62c0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0071_4f00, &[Sample(2)]),
                Answer(0x00a0_9030, &[Bits(1)]),
                Answer(0x00a0_11b0, &[Sample(4)]),
                Answer(0x00ec_62c0, &[Bits(0x66)]),
                Answer(0x00a0_3c90, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0071_4f00, &[Sample(2)]),
                Answer(0x00a0_9030, &[Bits(1)]),
                Answer(0x00a0_11b0, &[Sample(4)]),
                Answer(0x00ec_62c0, &[Bits(0x66)]),
                Answer(0x00a0_3c90, &[Bits(1), Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_6aa0,
        control::interfacemanager_update_get_manager(Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x18),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x0071_5d40, &[Sample(4)]),
                Answer(0x00ec_62c0, &[Sample(5)]),
            ],
            &[Arguments(&[At(0), Bits(0x8000_0004)]), Region(0, 0x18)],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_7740,
        control::interface_manager_set_cursor_alpha(i32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x2c),
                Set32(Member(1, 0x28), Bits(1)),
                Answer(0x004b_7210, &[At(1)]),
                Answer(0x0056_c7f0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x2c),
                Set32(Member(1, 0x28), Zero),
                Answer(0x004b_7210, &[At(1)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x2c),
                Set32(Member(1, 0x28), Bits(1)),
                Answer(0x004b_7210, &[At(1)]),
                Answer(0x0056_c7f0, &[Bits(1)]),
                Answer(0x0045_bc00, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x2c),
                Set32(Member(1, 0x28), Bits(1)),
                Answer(0x004b_7210, &[At(1)]),
                Answer(0x0056_c7f0, &[Bits(1)]),
                Answer(0x0045_bc00, &[Bits(1)]),
                Answer(0x004a_f350, &[Sample(5)]),
                Answer(0x00a5_9d30, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x2c),
                Set32(Member(1, 0x28), Bits(1)),
                Answer(0x004b_7210, &[At(1)]),
                Answer(0x0056_c7f0, &[Bits(1)]),
                Answer(0x0045_bc00, &[Bits(1)]),
                Answer(0x004a_f350, &[Sample(5)]),
                Answer(0x00a5_9d30, &[Bits(1)]),
                Answer(0x0068_c9f0, &[Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0071_7820, control::interfacemanager_query_record() -> f64))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(1, 4),
                    Answer(0x0070_7b40, &[Bits(1)]),
                    Answer(0x0043_d4d0, &[At(1)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 4),
                    Answer(0x0070_7b40, &[Zero]),
                    Answer(0x0043_d4d0, &[At(1)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0073_af90,
        control::book_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(0xb), Sample(2)]), Region(0, 0x2c)],
            &[Arguments(&[At(0), Bits(0xc), Sample(2)]), Region(0, 0x30)],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x8000_000c),
                Sample(2),
            ])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_37b0, control::char_gen_menu_close()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_920c), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x2c),
                    Set32(Global(0x011d_920c), At(0)),
                    Set32(Member(0, 0x28), Bits(1)),
                    Set32(Global(0x011d_ea3c), Sample(3)),
                    Answer(0x0088_4350, &[Sample(4)]),
                    Answer(0x005d_9660, &[Bits(0x8000_0001)]),
                    Answer(0x0073_14c0, &[Sample(12)]),
                    Answer(0x0070_0320, &[Sample(14)]),
                    Answer(0x00a1_d910, &[Sample(15)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x2c),
                    Set32(Global(0x011d_920c), At(0)),
                    Set32(Member(0, 0x28), Zero),
                    Answer(0x0073_14c0, &[Sample(2)]),
                    Answer(0x0070_0320, &[Sample(14)]),
                    Answer(0x00a1_d910, &[Sample(15)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x2c),
                    Set32(Global(0x011d_920c), At(0)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Global(0x011d_ea3c), Sample(3)),
                    Answer(0x0088_4350, &[Sample(4), Sample(6), Sample(8)]),
                    Answer(0x005d_9660, &[Bits(1), Bits(0x8000_0003)]),
                    Answer(0x005f_6e80, &[Sample(7)]),
                    Answer(0x0073_14c0, &[Sample(12)]),
                    Answer(0x0070_0320, &[Sample(14)]),
                    Answer(0x00a1_d910, &[Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0075_4330,
        control::chargenmenu_update_ftol(u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_920c), Zero),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x55),
                Set32(Global(0x011d_920c), At(2)),
                Set8(Member(2, 0x54), Bits(1)),
                Set32(Global(0x011d_9224), Sample(12)),
                Answer(0x00a0_12d0, &[Sample(13)]),
                Answer(0x0075_45a0, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x55),
                Set32(Global(0x011d_920c), At(2)),
                Set8(Member(2, 0x54), Zero),
                Set32(Global(0x011d_9210), Sample(4)),
                Set32(Global(0x011d_9214), Sample(6)),
                Set32(Global(0x0101_2070), Sample(8)),
                Set32(Global(0x0101_2074), Sample(9)),
                Set32(Global(0x011d_9224), Sample(12)),
                Answer(0x00a0_11b0, &[Sample(5), Sample(7)]),
                Answer(0x00ec_62c0, &[Sample(10)]),
                Answer(0x00a0_12d0, &[Sample(13)]),
                Answer(0x0075_45a0, &[Sample(14)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0075_4530,
        control::char_gen_menu_tag_skills_func(u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Bits(0x43f3_0058)),
                Set32(Global(0x011d_92a0), Sample(5)),
                Set32(Global(0x011d_9220), Sample(6)),
                Answer(0x00a0_11b0, &[Bits(0x5f98_02c2)]),
                Answer(0x00a0_1230, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x1000)),
                Set32(Global(0x011d_9220), Sample(6)),
                Answer(0x00a0_11b0, &[Bits(0xc3a0_0000)]),
                Answer(0x00a0_1230, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Bits(0x2001_0000)),
                Set32(Global(0x011d_92a0), Sample(5)),
                Set32(Global(0x011d_9220), Sample(6)),
                Set32(Global(0x011d_ea3c), Sample(8)),
                Answer(0x00a0_11b0, &[Bits(0x4180_0002)]),
                Answer(0x00a0_1230, &[Bits(0x20)]),
                Answer(0x0088_4350, &[Sample(9)]),
                Answer(0x005f_6e80, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0075_45a0,
        control::char_gen_menu_set_display_string(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c),
                Set32(Global(0x011d_9210), Sample(2)),
                Set32(Global(0x011d_9214), Sample(4)),
                Set32(Global(0x011d_9224), Sample(6)),
                Set32(Member(0, 0x28), Zero),
                Answer(0x00a0_11b0, &[Sample(3), Sample(5), Sample(7)]),
                Answer(0x00ec_62c0, &[Sample(8)]),
                Answer(0x0064_7b70, &[Sample(10)]),
                Answer(0x004a_8f20, &[Sample(11)]),
                Answer(0x0040_6d00, &[Sample(14)]),
                Answer(0x00a0_0940, &[Sample(15)]),
                Answer(0x00a0_1350, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c),
                Set32(Global(0x011d_9210), Sample(2)),
                Set32(Global(0x011d_9214), Sample(4)),
                Set32(Global(0x011d_9224), Sample(6)),
                Set32(Member(0, 0x28), Bits(1)),
                Answer(0x00a0_11b0, &[Sample(3), Sample(5), Sample(7)]),
                Answer(0x00ec_62c0, &[Sample(8)]),
                Answer(0x0064_7b70, &[Sample(12)]),
                Answer(0x004a_8f20, &[Sample(13)]),
                Answer(0x0040_6d00, &[Sample(14)]),
                Answer(0x00a0_0940, &[Sample(15)]),
                Answer(0x00a0_1350, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c),
                Set32(Global(0x011d_9210), Sample(2)),
                Set32(Global(0x011d_9214), Sample(4)),
                Set32(Global(0x011d_9224), Sample(6)),
                Set32(Member(0, 0x28), Bits(2)),
                Answer(0x00a0_11b0, &[Sample(3), Sample(5), Sample(7)]),
                Answer(0x00ec_62c0, &[Sample(8)]),
                Answer(0x0040_6d00, &[Sample(14)]),
                Answer(0x00a0_0940, &[Sample(15)]),
                Answer(0x00a0_1350, &[Sample(16)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0075_9560,
        control::computers_menu_redisplay(u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Bits(1), Zero]),
                Answer(0x0040_c0e0, &[Sample(2)]),
                Answer(0x00a0_0940, &[Sample(3)]),
                Answer(0x0070_0320, &[Sample(4), Sample(12)]),
                Answer(0x0040_3df0, &[Sample(10)]),
                Answer(0x0040_4820, &[Sample(11)]),
                Answer(0x00a0_0f30, &[Sample(13), Sample(14)]),
                Answer(0x0075_96d0, &[Sample(15)]),
                Answer(0x0075_9da0, &[Sample(16)]),
                Answer(0x0040_37d0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(0x8000_0000)]),
                Answer(0x0040_c0e0, &[Sample(2)]),
                Answer(0x00a0_0940, &[Sample(3)]),
                Answer(0x0070_0320, &[Sample(4), Sample(12)]),
                Answer(0x0068_0c30, &[Zero]),
                Answer(0x0040_37d0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Bits(1), At(1)]),
                Region(1, 4),
                Answer(0x0040_c0e0, &[Sample(2)]),
                Answer(0x00a0_0940, &[Sample(3)]),
                Answer(0x0070_0320, &[Sample(4), Sample(12)]),
                Answer(0x0068_0c30, &[Bits(0x80)]),
                Answer(0x0075_8a60, &[Bits(1)]),
                Answer(0x0075_83b0, &[Sample(7)]),
                Answer(0x0040_4820, &[Sample(9)]),
                Answer(0x00a0_0f30, &[Sample(13), Sample(14)]),
                Answer(0x0075_96d0, &[Sample(15)]),
                Answer(0x0075_9da0, &[Sample(16)]),
                Answer(0x0040_37d0, &[Sample(17)]),
            ],
            &[
                Arguments(&[Bits(1), At(1)]),
                Region(1, 4),
                Answer(0x0040_c0e0, &[Sample(2)]),
                Answer(0x00a0_0940, &[Sample(3)]),
                Answer(0x0070_0320, &[Sample(4), Sample(12)]),
                Answer(0x0068_0c30, &[Bits(0x80)]),
                Answer(0x0075_8a60, &[Zero]),
                Answer(0x0040_4820, &[Sample(9)]),
                Answer(0x00a0_0f30, &[Sample(13), Sample(14)]),
                Answer(0x0075_96d0, &[Sample(15)]),
                Answer(0x0075_9da0, &[Sample(16)]),
                Answer(0x0040_37d0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0077_28f0,
        control::hud_main_menu_set_region_text(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero]), Set32(Global(0x011d_96c0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x109),
                Set32(Global(0x011d_96c0), Bits(0x8000_0000)),
                Set8(Member(0, 0x108), Bits(1)),
                Set32(Member(0, 0), Zero),
                Set32(Global(0x011d_9aec), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x109),
                Region(1, 0x6c),
                Set32(Global(0x011d_96c0), At(1)),
                Set8(Member(0, 0x108), Zero),
                Set32(Member(0, 0), Zero),
                Set8(Member(0, 4), Bits(1)),
                Answer(0x00a0_11b0, &[Bits(0xff80_0002), Bits(0xff81_0000)]),
                Answer(0x00a0_11f0, &[Sample(8)]),
                Answer(0x0040_8b20, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x109),
                Region(1, 0x6c),
                Set32(Global(0x011d_96c0), At(1)),
                Set8(Member(0, 0x108), Bits(0x80)),
                Set32(Member(0, 0), Bits(0x0004_0000)),
                Set32(Global(0x011d_9aec), Zero),
                Set8(Member(0, 4), Bits(1)),
                Answer(0x00a0_11b0, &[Bits(0xff80_0002), Bits(0xff81_0000)]),
                Answer(0x00a0_11f0, &[Sample(8)]),
                Answer(0x0040_8b20, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x109),
                Region(1, 0x6c),
                Set32(Global(0x011d_96c0), At(1)),
                Set8(Member(0, 0x108), Bits(0x80)),
                Set32(Member(0, 0), Bits(0x0004_0000)),
                Set32(Global(0x011d_9aec), Zero),
                Set8(Member(0, 4), Bits(1)),
                Answer(0x00a0_11b0, &[Bits(0x8000_0000), Bits(0xff81_0000)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x109),
                Region(1, 0x6c),
                Set32(Global(0x011d_96c0), At(1)),
                Set8(Member(0, 0x108), Bits(0x80)),
                Set32(Member(0, 0), Bits(0x0004_0000)),
                Set32(Global(0x011d_9aec), Zero),
                Set8(Member(0, 4), Zero),
                Answer(0x00a0_11b0, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x109),
                Region(1, 0x6c),
                Set32(Global(0x011d_96c0), At(1)),
                Set8(Member(0, 0x108), Bits(0x80)),
                Set32(Member(0, 0), Bits(0x0004_0000)),
                Set32(Global(0x011d_9aec), Zero),
                Set8(Member(0, 4), Bits(0x10)),
                Answer(0x00a0_11b0, &[Bits(0x8000_0000), Bits(0x8000_0000)]),
                Answer(0x00a0_7fc0, &[Bits(1)]),
                Answer(0x00a0_1860, &[Sample(13)]),
                Answer(0x0070_0320, &[Sample(14)]),
                Answer(0x00a0_1350, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x109),
                Region(1, 0x6c),
                Region(16, 4),
                Set32(Global(0x011d_96c0), At(1)),
                Set8(Member(0, 0x108), Bits(0x80)),
                Set32(Member(0, 0), Bits(0x0004_0000)),
                Set32(Global(0x011d_9aec), Zero),
                Set8(Member(0, 4), Bits(0x10)),
                Set32(Global(0x0101_e568), Sample(18)),
                Set32(Global(0x0101_e56c), Sample(19)),
                Set32(Global(0x0101_62c0), Sample(20)),
                Answer(0x00a0_11b0, &[Bits(0x8000_0001), Bits(0x8000_0000)]),
                Answer(0x00a0_11f0, &[Sample(8)]),
                Answer(0x0040_8b20, &[Bits(1)]),
                Answer(0x00a0_7fc0, &[Bits(1)]),
                Answer(0x00a0_1860, &[Sample(13)]),
                Answer(0x0070_0320, &[Sample(14)]),
                Answer(0x00a0_1350, &[Sample(15)]),
                Answer(0x0040_3e20, &[At(16)]),
                Answer(0x00a0_7c60, &[Sample(21)]),
                Answer(0x0082_5c00, &[Sample(22)]),
                Answer(0x0071_5c60, &[Sample(23)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0077_2aa0, control::hudmainmenu_update_global(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Set32(Global(0x011d_96c0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 6),
                    Set32(Global(0x011d_96c0), Bits(0x0010_0000)),
                    Set8(Member(0, 4), Bits(0x80)),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Global(0x011d_9af0), Bits(1)),
                    Set8(Member(0, 5), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 6),
                    Set32(Global(0x011d_96c0), Bits(0x0010_0000)),
                    Set8(Member(0, 4), Zero),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Global(0x011d_9af0), Bits(0x8001)),
                    Set8(Member(0, 5), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 5),
                    Region(1, 0x6c),
                    Set32(Global(0x011d_96c0), At(1)),
                    Set8(Member(0, 4), Bits(8)),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Global(0x011d_9af0), Bits(0x8001)),
                    Answer(0x0056_9060, &[Bits(0x0100_0000)]),
                    Answer(0x00a0_7fc0, &[Bits(1)]),
                    Answer(0x00a0_11b0, &[Bits(0xff80_0002)]),
                    Answer(0x00a0_7dc0, &[Sample(21)]),
                    Answer(0x00a0_12d0, &[Sample(22)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 5),
                    Set32(Global(0x011d_96c0), Bits(0x3431_0000)),
                    Set8(Member(0, 4), Bits(8)),
                    Set32(Member(0, 0), Zero),
                    Set32(Global(0x011d_9af0), Bits(0x8001)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 5),
                    Set32(Global(0x011d_96c0), Bits(0x3431_0000)),
                    Set8(Member(0, 4), Bits(8)),
                    Set32(Member(0, 0), Bits(0x4000_0000)),
                    Set32(Global(0x011d_9af0), Bits(0x8001)),
                    Answer(0x0056_9060, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 5),
                    Region(1, 0x6c),
                    Set32(Global(0x011d_96c0), At(1)),
                    Set8(Member(0, 4), Bits(8)),
                    Set32(Member(0, 0), Bits(0x4000_0000)),
                    Set32(Global(0x011d_9af0), Bits(0x8001)),
                    Answer(0x0056_9060, &[Bits(0x2000_0000)]),
                    Answer(0x00a0_7fc0, &[Zero]),
                    Answer(0x00a0_7dc0, &[Sample(21)]),
                    Answer(0x00a0_12d0, &[Sample(22)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 5),
                    Region(1, 0x6c),
                    Region(12, 4),
                    Set32(Global(0x011d_96c0), At(1)),
                    Set8(Member(0, 4), Bits(8)),
                    Set32(Member(0, 0), Bits(0x4000_0000)),
                    Set32(Global(0x011d_9af0), Bits(0x8001)),
                    Set32(Global(0x0101_e568), Sample(14)),
                    Set32(Global(0x0101_e56c), Sample(15)),
                    Set32(Global(0x0101_62c0), Sample(16)),
                    Answer(0x0056_9060, &[Bits(0x2000_0000), Sample(9)]),
                    Answer(0x00a0_7fc0, &[Bits(2)]),
                    Answer(0x00a0_11b0, &[Bits(0x8000_0000)]),
                    Answer(0x0043_8eb0, &[Sample(10)]),
                    Answer(0x00a0_1350, &[Sample(11)]),
                    Answer(0x0040_3e20, &[At(12)]),
                    Answer(0x00a0_7c60, &[Sample(17)]),
                    Answer(0x0082_5c00, &[Sample(18)]),
                    Answer(0x0071_5c60, &[Sample(19)]),
                    Answer(0x00a0_7dc0, &[Sample(21)]),
                    Answer(0x00a0_12d0, &[Sample(22)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 5),
                    Set32(Global(0x011d_96c0), Bits(0x3431_0000)),
                    Set8(Member(0, 4), Zero),
                    Set32(Member(0, 0), Bits(0x8000)),
                    Set32(Global(0x011d_9af0), Bits(0x8000)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 6),
                    Set32(Global(0x011d_96c0), Bits(0x3431_0000)),
                    Set8(Member(0, 4), Zero),
                    Set32(Member(0, 0), Bits(0x0800_8000)),
                    Set32(Global(0x011d_9af0), Bits(0x8000)),
                    Set8(Member(0, 5), Bits(0x40)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0077_2c30,
        control::hud_main_menu_set_worldspace_text(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Zero]),
                Set32(Global(0x011d_9af8), Zero),
                Set32(Global(0x011d_9af4), Sample(3)),
                Answer(0x00a0_1860, &[Sample(2)]),
            ],
            &[Arguments(&[Zero]), Set32(Global(0x011d_9af8), Bits(1))],
            &[
                Arguments(&[Bits(0x8000)]),
                Region(4, 0x6c),
                Set32(Global(0x011d_9af8), Zero),
                Set32(Global(0x011d_9af4), Sample(3)),
                Set32(Global(0x011d_96c0), At(4)),
                Answer(0x00a0_1860, &[Sample(2)]),
                Answer(0x00a0_11b0, &[Bits(0x8080_0002)]),
            ],
            &[
                Arguments(&[Bits(0x8000)]),
                Region(4, 0x6c),
                Set32(Global(0x011d_9af8), Zero),
                Set32(Global(0x011d_9af4), Sample(3)),
                Set32(Global(0x011d_96c0), At(4)),
                Answer(0x00a0_1860, &[Sample(2), Sample(10)]),
                Answer(0x00a0_11b0, &[Bits(0x8000_0000)]),
                Answer(0x00a0_7fc0, &[Bits(1)]),
                Answer(0x00a0_1350, &[Sample(9)]),
                Answer(0x0070_0320, &[Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00773050() {
    Diff::new(entry!(
        0x0077_3050,
        control::hudmainmenu_initialize_globals()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Answer(0x0070_6f20, &[Sample(0)]),
                Answer(0x00a0_9030, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Answer(0x0070_6f20, &[Sample(0)]),
                Answer(0x00a0_9030, &[Bits(0x8000_0000)]),
                Answer(0x00a0_3c90, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Region(3, 0x254),
                Region(12, 0x255),
                Set32(Global(0x011d_96c0), At(12)),
                Set32(Global(0x011a_010c), Sample(25)),
                Answer(0x0070_6f20, &[Sample(0)]),
                Answer(0x00a0_9030, &[Bits(0x8000_0000)]),
                Answer(0x00a0_3c90, &[Bits(0x8000_0000), At(3)]),
                Answer(
                    0x0070_0320,
                    &[
                        Sample(10),
                        Sample(14),
                        Sample(16),
                        Sample(18),
                        Sample(20),
                        Sample(22),
                        Sample(24),
                    ],
                ),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0077_37c0,
        control::hud_main_menu_update_radiation_meter_conditions(Ptr, f32, f32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(0x0040_0000), Zero]),
                Region(3, 0x78),
                Set32(Global(0x011d_96c0), At(3)),
                Set32(Global(0x0107_3490), Sample(6)),
                Set32(Global(0x0107_3494), Sample(7)),
                Answer(0x0082_5c00, &[Sample(5)]),
                Answer(0x00a0_12d0, &[Sample(8), Sample(9)]),
                Answer(0x0070_0320, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), Zero, Zero]),
                Region(3, 0x78),
                Set32(Global(0x011d_96c0), At(3)),
            ],
            &[
                Arguments(&[Sample(0), Zero, Bits(0x00c0_0000)]),
                Region(3, 0x78),
                Set32(Global(0x011d_96c0), At(3)),
                Answer(0x00a0_11b0, &[Zero]),
                Answer(0x0082_5c00, &[Zero]),
                Answer(0x00a0_12d0, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x8080_0000), Bits(0x0200_1000)]),
                Region(3, 0x78),
                Set32(Global(0x011d_96c0), At(3)),
                Answer(0x00a0_11b0, &[Bits(0x5fd0_0100)]),
                Answer(0x0082_5c00, &[Bits(0x021c_1882)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0077_4800,
        control::hud_main_menu_set_brightness(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(3)]),
                Answer(0x0070_0320, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2)]),
                Answer(0x0070_0320, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(4)]),
                Answer(0x0070_0320, &[Sample(4), Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(5)]),
                Answer(0x0070_0320, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0070_0320, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_0c00,
        control::inventorymenu_invoke_get_float_trait(u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x84b7_9220)),
                Answer(0x00a0_11b0, &[Bits(0xe3b5_220c)]),
                Answer(0x0070_0320, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0101_2060), Bits(0x4000_0002)),
                Set32(Global(0x0101_2064), Bits(0x8100_5c00)),
                Answer(0x00a0_11b0, &[Bits(0x0182_e002)]),
                Answer(0x0070_0320, &[Sample(4)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007a_e160, control::menu_option_is_selected(Ptr) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Global(0x0101_1590), Sample(4)),
                    Set32(Global(0x0101_1594), Sample(5)),
                    Answer(0x00a0_0940, &[Sample(2)]),
                    Answer(0x00a0_11b0, &[Sample(3)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007a_f770,
        control::race_sex_menu_on_face_slider_change(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xdc),
                Region(1, 0xc),
                Region(3, 0x114),
                Set32(Member(0, 0xd8), At(3)),
                Set32(Global(0x0102_0758), Sample(6)),
                Set32(Global(0x0102_075c), Sample(7)),
                Set32(Member(1, 4), Bits(0x23)),
                Answer(0x00ec_782f, &[Sample(2)]),
                Answer(0x0060_3ad0, &[Sample(4), Sample(11)]),
                Answer(0x007b_3740, &[Sample(5)]),
                Answer(0x0065_2320, &[Sample(10)]),
                Answer(0x0060_1800, &[Sample(12)]),
                Answer(0x005f_0cc0, &[Sample(13)]),
                Answer(0x005d_9fb0, &[Sample(15)]),
                Answer(0x0065_2e00, &[Sample(16)]),
                Answer(0x007a_dc60, &[Sample(17), Sample(18)]),
                Answer(0x00ec_5fce, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xdc),
                Region(1, 0xc),
                Region(3, 0x114),
                Set32(Member(0, 0xd8), At(3)),
                Set32(Global(0x0102_0758), Sample(6)),
                Set32(Global(0x0102_075c), Sample(7)),
                Set32(Member(1, 4), Zero),
                Answer(0x00ec_782f, &[Sample(2)]),
                Answer(0x0060_3ad0, &[Sample(4), Sample(11)]),
                Answer(0x007b_3740, &[Sample(5)]),
                Answer(0x0065_2320, &[Sample(10)]),
                Answer(0x0060_1800, &[Sample(12)]),
                Answer(0x005f_0cc0, &[Sample(13)]),
                Answer(0x005d_9fb0, &[Sample(15)]),
                Answer(0x0065_2e00, &[Sample(16)]),
                Answer(0x007a_dc60, &[Sample(17)]),
                Answer(0x00ec_5fce, &[Sample(19)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007b_3840,
        control::racesexmenu_update_get_float_trait(Ptr, u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 4),
                Region(1, 4),
                Region(2, 4),
                Set32(Member(0, 0), Bits(0x8000_0000)),
                Answer(0x00a0_11b0, &[Sample(4), Sample(7)]),
                Answer(0x00ec_62c0, &[Sample(5), Sample(8)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007b_3ca0, control::menu_option_list_add_slider_option(Ptr, u32, u32, i32, i32, i32, f32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Bits(0x9f80_0015)]), Region(11,4), Set32(Global(0x0101_2060),Bits(0x8000_0004)), Set32(Global(0x0101_2064),Bits(0x0010_000a)), Set32(Global(0x0101_2070),Zero), Set32(Global(0x0101_2074),Zero), Answer(0x007b_4650, &[At(11)]), Answer(0x007b_3890, &[Sample(12)]), Answer(0x007b_3760, &[Sample(13)]), Answer(0x004b_d510, &[Sample(14)]), Answer(0x00a0_12d0, &[Sample(16)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Bits(0x4000_000c)]), Region(11,4), Set32(Global(0x0101_2060),Zero), Set32(Global(0x0101_2064),Bits(0x8020_0001)), Set32(Global(0x0101_2070),Zero), Set32(Global(0x0101_2074),Zero), Answer(0x007b_4650, &[At(11)]), Answer(0x007b_3890, &[Sample(12)]), Answer(0x007b_3760, &[Sample(13)]), Answer(0x004b_d510, &[Sample(14)]), Answer(0x00a0_12d0, &[Sample(16)])]], true).run().assert_same();
    Diff::new(entry!(0x007b_41c0, control::racesexmenu_update_list_advance(Ptr, u32) -> u32))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Region(3, 4),
                    Region(4, 4),
                    Region(6, 4),
                    Region(7, 4),
                    Set32(Member(0, 0), Bits(0x2000_0000)),
                    Set32(Member(3, 0), At(4)),
                    Set32(Member(4, 0), Bits(2)),
                    Set32(Member(6, 0), At(7)),
                    Set32(Member(7, 0), Zero),
                    Answer(0x0057_cbe0, &[At(3), At(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007b_4210, control::racesexmenu_update_list_advance_2(Ptr, u32) -> u32))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Region(3, 4),
                    Region(4, 8),
                    Region(6, 4),
                    Region(7, 8),
                    Set32(Member(0, 0), Bits(0x1000_0000)),
                    Set32(Member(3, 0), At(4)),
                    Set32(Member(4, 4), Bits(2)),
                    Set32(Member(6, 0), At(7)),
                    Set32(Member(7, 4), Zero),
                    Answer(0x0057_cbe0, &[At(3), At(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007b_4930,
        control::racesexmenu_update_get_float_trait_2(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc4),
                Set32(Member(0, 0xc0), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc8),
                Region(2, 8),
                Region(1, 0x2c),
                Set32(Member(0, 0xc0), At(1)),
                Set32(Member(0, 0xc4), At(2)),
                Set32(Member(2, 4), Bits(0x1d)),
                Answer(0x00a0_11b0, &[Sample(3)]),
                Answer(0x00ec_62c0, &[Bits(0x68)]),
                Answer(0x0040_3df0, &[Sample(6)]),
                Answer(0x00a0_11f0, &[Sample(8)]),
                Answer(0x0046_9880, &[Bits(1)]),
                Answer(0x007b_3740, &[Sample(10)]),
                Answer(0x007b_3900, &[Sample(11)]),
                Answer(0x007b_3760, &[Zero]),
                Answer(0x007a_dc60, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc8),
                Region(2, 8),
                Set32(Member(0, 0xc0), Bits(0x3431_0000)),
                Set32(Member(0, 0xc4), At(2)),
                Set32(Member(2, 4), Bits(0x8000_001d)),
                Answer(0x00a0_11b0, &[Sample(3)]),
                Answer(0x00ec_62c0, &[Bits(0x68)]),
                Answer(0x007b_3740, &[Sample(10)]),
                Answer(0x007b_3900, &[Sample(11)]),
                Answer(0x007b_3760, &[Zero]),
                Answer(0x007a_dc60, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc8),
                Region(2, 8),
                Region(1, 0x2c),
                Set32(Member(0, 0xc0), At(1)),
                Set32(Member(0, 0xc4), At(2)),
                Set32(Member(2, 4), Bits(0x1d)),
                Answer(0x00a0_11b0, &[Sample(3)]),
                Answer(0x00ec_62c0, &[Bits(0x64)]),
                Answer(0x0040_3df0, &[Sample(6)]),
                Answer(0x00a0_11f0, &[Sample(8)]),
                Answer(0x0046_9880, &[Bits(1)]),
                Answer(0x007b_3740, &[Sample(10)]),
                Answer(0x007b_3900, &[Sample(11)]),
                Answer(0x007b_3760, &[Zero]),
                Answer(0x007a_dc60, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc8),
                Region(2, 8),
                Region(1, 0x2c),
                Set32(Member(0, 0xc0), At(1)),
                Set32(Member(0, 0xc4), At(2)),
                Set32(Member(2, 4), Bits(0x1d)),
                Answer(0x00a0_11b0, &[Sample(3)]),
                Answer(0x00ec_62c0, &[Bits(0x64)]),
                Answer(0x0040_3df0, &[Sample(6)]),
                Answer(0x00a0_11f0, &[Sample(8)]),
                Answer(0x0046_9880, &[Zero]),
                Answer(0x007b_4b50, &[Sample(18)]),
                Answer(0x00a0_b110, &[Sample(19)]),
                Answer(0x007a_dc60, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc8),
                Region(2, 8),
                Region(1, 0x2c),
                Set32(Member(0, 0xc0), At(1)),
                Set32(Member(0, 0xc4), At(2)),
                Set32(Member(2, 4), Bits(0x1d)),
                Answer(0x00a0_11b0, &[Sample(3), Sample(14)]),
                Answer(0x00ec_62c0, &[Bits(0x66), Sample(15)]),
                Answer(0x007b_3740, &[Sample(13)]),
                Answer(0x007b_3760, &[Zero]),
                Answer(0x007a_dc60, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc8),
                Region(2, 8),
                Region(1, 0x2c),
                Set32(Member(0, 0xc0), At(1)),
                Set32(Member(0, 0xc4), At(2)),
                Set32(Member(2, 4), Bits(0x1d)),
                Answer(0x00a0_11b0, &[Sample(3), Sample(14)]),
                Answer(0x00ec_62c0, &[Bits(0x67), Sample(15)]),
                Answer(0x007b_3740, &[Sample(13)]),
                Answer(0x007b_3760, &[Zero]),
                Answer(0x007a_dc60, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc8),
                Region(2, 8),
                Set32(Member(0, 0xc0), Bits(0x3431_0000)),
                Set32(Member(0, 0xc4), At(2)),
                Set32(Member(2, 4), Bits(0x1d)),
                Answer(0x00a0_11b0, &[Sample(3)]),
                Answer(0x00ec_62c0, &[Bits(0x69)]),
                Answer(0x007a_dc30, &[Zero]),
                Answer(0x007a_dc60, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc8),
                Region(2, 8),
                Set32(Member(0, 0xc0), Bits(0x3431_0000)),
                Set32(Member(0, 0xc4), At(2)),
                Set32(Member(2, 4), Bits(0x1d)),
                Answer(0x00a0_11b0, &[Sample(3)]),
                Answer(0x00ec_62c0, &[Bits(0x8000_0068)]),
                Answer(0x007a_dc60, &[Sample(20)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007b_8d30, control::roulette_menu_construct(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4014),
                    Set32(Global(0x011d_a870), Sample(6)),
                    Set32(Global(0x011d_a86c), Sample(8)),
                    Set32(Global(0x011d_ea3c), Sample(29)),
                    Answer(0x00a1_c4a0, &[Sample(1)]),
                    Answer(0x00ec_782f, &[Sample(3)]),
                    Answer(0x0063_3c90, &[Sample(4)]),
                    Answer(0x00a0_0940, &[Sample(5), Sample(7)]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0096_a2d0, &[Sample(10)]),
                    Answer(0x007b_8f10, &[Sample(30)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4014),
                    Set32(Global(0x011d_a870), Sample(6)),
                    Set32(Global(0x011d_a86c), Sample(8)),
                    Set32(Global(0x011d_ea3c), Sample(29)),
                    Answer(0x00a1_c4a0, &[Sample(1)]),
                    Answer(0x00ec_782f, &[Sample(3)]),
                    Answer(0x0063_3c90, &[Sample(4)]),
                    Answer(0x00a0_0940, &[Sample(5), Sample(7)]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x007b_8f10, &[Sample(30)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_04d0, control::sleep_wait_menu_do_gamepad(Ptr, i32, u32) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 0x3c),
                    Answer(0x00a0_1230, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 0x3c),
                    Answer(0x00a0_1230, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xf), Sample(2)]),
                    Region(0, 0x3c),
                    Set32(Global(0x0104_a494), Sample(5)),
                    Set32(Global(0x011d_a918), Sample(7)),
                    Answer(0x00a0_1230, &[Bits(1)]),
                    Answer(0x00a0_11b0, &[Sample(9)]),
                    Answer(0x00a0_12d0, &[Sample(10)]),
                    Answer(0x00a0_1860, &[Sample(11)]),
                    Answer(0x00a0_1290, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x10), Sample(2)]),
                    Region(0, 0x3c),
                    Set32(Global(0x0101_62c0), Sample(6)),
                    Set32(Global(0x011d_a918), Sample(7)),
                    Answer(0x00a0_1230, &[Bits(1)]),
                    Answer(0x00a0_11b0, &[Sample(9)]),
                    Answer(0x00a0_12d0, &[Sample(10)]),
                    Answer(0x00a0_1860, &[Sample(11)]),
                    Answer(0x00a0_1290, &[Sample(12)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_1750,
        control::startmenu_update_float_set(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Global(0x011d_aac0), Bits(2)),
                Answer(0x004a_4080, &[Bits(1)]),
                Answer(0x004e_d780, &[Sample(5)]),
                Answer(0x0075_f6f0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(7, 4),
                Region(0, 0x24),
                Set32(Global(0x011d_aac0), Zero),
                Answer(0x0040_3e20, &[At(7)]),
                Answer(0x004b_d510, &[Sample(9), Sample(11)]),
                Answer(0x00ec_62c0, &[Sample(10), Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_1bb0, control::startmenu_update_record(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(0, 0x24),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x0040_3e20, &[At(1), At(3)]),
                    Answer(0x004a_4080, &[Bits(1)]),
                    Answer(0x0045_04f0, &[Sample(9)]),
                    Answer(0x004e_d780, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(0, 0x24),
                    Region(14, 4),
                    Set32(Global(0x011d_aac0), Zero),
                    Answer(0x0040_3e20, &[At(1), At(3), At(14)]),
                    Answer(0x007d_1d00, &[Sample(11)]),
                    Answer(0x004b_d510, &[Sample(12), Sample(16)]),
                    Answer(0x00ec_62c0, &[Sample(13), Sample(17)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_1d10, control::startmenu_update_record_2(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(0, 0x24),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x0040_3e20, &[At(1), At(3)]),
                    Answer(0x004a_4080, &[Bits(1)]),
                    Answer(0x0045_04f0, &[Sample(9)]),
                    Answer(0x004e_d780, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(0, 0x24),
                    Region(14, 4),
                    Set32(Global(0x011d_aac0), Zero),
                    Answer(0x0040_3e20, &[At(1), At(3), At(14)]),
                    Answer(0x007d_1d00, &[Sample(11)]),
                    Answer(0x004b_d510, &[Sample(12), Sample(16)]),
                    Answer(0x00ec_62c0, &[Sample(13), Sample(17)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_007d1e60() {
    Diff::new(entry!(0x007d_1e60, control::startmenu_update_record_3(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(0, 0x24),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x0040_3e20, &[At(1), At(3)]),
                    Answer(0x004a_4080, &[Bits(1)]),
                    Answer(0x0045_04f0, &[Sample(9)]),
                    Answer(0x004e_d780, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(0, 0x24),
                    Region(14, 4),
                    Set32(Global(0x011d_aac0), Zero),
                    Answer(0x0040_3e20, &[At(1), At(3), At(14)]),
                    Answer(0x007d_1d00, &[Sample(11)]),
                    Answer(0x004b_d510, &[Sample(12), Sample(16)]),
                    Answer(0x00ec_62c0, &[Sample(13), Sample(17)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_1fb0, control::startmenu_update_record_4(Ptr)))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(11, 4),
                    Region(0, 0x24),
                    Region(15, 4),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x0040_3e20, &[At(1), At(3), At(11), At(15)]),
                    Answer(0x004a_4080, &[Zero]),
                    Answer(0x004b_d510, &[Sample(13), Sample(17)]),
                    Answer(0x00ec_62c0, &[Sample(14), Sample(18)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(11, 4),
                    Region(0, 0x24),
                    Region(15, 4),
                    Set32(Global(0x011d_aac0), Zero),
                    Answer(0x0040_3e20, &[At(1), At(3), At(11), At(15)]),
                    Answer(0x004b_d510, &[Sample(13), Sample(17)]),
                    Answer(0x00ec_62c0, &[Sample(14), Sample(18)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(0, 0x24),
                    Region(9, 4),
                    Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                    Answer(0x0040_3e20, &[At(1), At(3), At(9)]),
                    Answer(0x004a_4080, &[Bits(0x80)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_2510, control::startmenu_update_record_5(Ptr)))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(11, 4),
                    Region(0, 0x24),
                    Region(15, 4),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x0040_3e20, &[At(1), At(3), At(11), At(15)]),
                    Answer(0x004a_4080, &[Zero]),
                    Answer(0x004b_d510, &[Sample(13), Sample(17)]),
                    Answer(0x00ec_62c0, &[Sample(14), Sample(18)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(11, 4),
                    Region(0, 0x24),
                    Region(15, 4),
                    Set32(Global(0x011d_aac0), Zero),
                    Answer(0x0040_3e20, &[At(1), At(3), At(11), At(15)]),
                    Answer(0x004b_d510, &[Sample(13), Sample(17)]),
                    Answer(0x00ec_62c0, &[Sample(14), Sample(18)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(0, 0x24),
                    Region(9, 4),
                    Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                    Answer(0x0040_3e20, &[At(1), At(3), At(9)]),
                    Answer(0x004a_4080, &[Bits(0x80)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_2650, control::startmenu_update_record_6(Ptr)))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(11, 4),
                    Region(0, 0x24),
                    Region(15, 4),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x0040_3e20, &[At(1), At(3), At(11), At(15)]),
                    Answer(0x004a_4080, &[Zero]),
                    Answer(0x004b_d510, &[Sample(13), Sample(17)]),
                    Answer(0x00ec_62c0, &[Sample(14), Sample(18)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(11, 4),
                    Region(0, 0x24),
                    Region(15, 4),
                    Set32(Global(0x011d_aac0), Zero),
                    Answer(0x0040_3e20, &[At(1), At(3), At(11), At(15)]),
                    Answer(0x004b_d510, &[Sample(13), Sample(17)]),
                    Answer(0x00ec_62c0, &[Sample(14), Sample(18)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(3, 4),
                    Region(0, 0x24),
                    Region(9, 4),
                    Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                    Answer(0x0040_3e20, &[At(1), At(3), At(9)]),
                    Answer(0x004a_4080, &[Bits(0x80)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_2eb0,
        control::startmenu_update_float_slot(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(9, 4),
                Set32(Global(0x011d_aac0), Bits(1)),
                Set32(Global(0x0107_6f70), Sample(5)),
                Set32(Global(0x0107_6f74), Sample(6)),
                Set32(Global(0x0107_6f68), Sample(7)),
                Set32(Global(0x0107_6f6c), Sample(8)),
                Answer(0x004a_4080, &[Bits(1)]),
                Answer(0x0040_3e20, &[At(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(11, 4),
                Region(0, 0x24),
                Set32(Global(0x011d_aac0), Zero),
                Set32(Global(0x0107_6f70), Sample(5)),
                Set32(Global(0x0107_6f74), Sample(6)),
                Set32(Global(0x0107_6f68), Sample(7)),
                Set32(Global(0x0107_6f6c), Sample(8)),
                Set32(Global(0x0107_6f60), Sample(13)),
                Answer(0x0040_3e20, &[At(11)]),
                Answer(0x004b_d510, &[Sample(14), Sample(16)]),
                Answer(0x00ec_62c0, &[Sample(15), Sample(17)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_60b0, control::startmenu_query_case(Ptr, i32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x007d_6120, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x007d_6140, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(2)]),
                    Answer(0x007d_6100, &[Sample(4)]),
                ],
                &[Arguments(&[Sample(0), Bits(4)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_61e0,
        control::start_menu_fade(Ptr, u32, bool, u32, f32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(4), Zero, Bits(0x8000_0000), Zero]),
                Region(0, 0x3c),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x38), Zero),
                Answer(0x00a0_0940, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), Zero, Zero, Zero]),
                Region(0, 0x3c),
                Set32(Global(0x0101_2060), Zero),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x38), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(4), Zero, Zero, Bits(0xbfae_0b04)]),
                Region(0, 0x3c),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0x3ff0_0040)),
                Set32(Global(0x0101_622c), Sample(8)),
                Set32(Member(0, 0x38), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(4), Zero, Zero, Bits(0x7f80_0000)]),
                Region(0, 0x3c),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x38), Bits(1)),
                Answer(0x00a0_11b0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(4), Bits(4), Zero, Bits(0x7f80_0000)]),
                Region(0, 0x3c),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x38), Bits(0x0400_0000)),
                Set32(Global(0x0101_e568), Zero),
                Set32(Global(0x0101_e56c), Zero),
                Answer(0x00a0_11b0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(4), Bits(1), Zero, Bits(0x41a0_0000)]),
                Region(0, 0x3c),
                Set32(Global(0x0101_2060), Bits(0x4000_0000)),
                Set32(Global(0x0101_2064), Zero),
                Set32(Member(0, 0x38), Bits(0x0010_0000)),
                Set32(Global(0x0101_e568), Zero),
                Set32(Global(0x0101_e56c), Bits(0x0091_8300)),
                Set32(Global(0x0102_3cd8), Sample(13)),
                Answer(0x00a0_11b0, &[Bits(0x8000_9009)]),
                Answer(0x00a0_7c60, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), Zero, Zero, Bits(0x4080_1009)]),
                Region(0, 0x3c),
                Set32(Global(0x0101_2060), Bits(0x8000_0001)),
                Set32(Global(0x0101_2064), Bits(0xc048_0850)),
                Set32(Member(0, 0x38), Bits(1)),
                Set32(Global(0x0102_3cd8), Sample(13)),
                Answer(0x00a0_11b0, &[Bits(0xc020_4282)]),
                Answer(0x00a0_7c60, &[Sample(16)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_6730,
        control::startmenu_invoke_list_container_valid(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x007d_7630, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x007d_7630, &[Bits(0x80)]),
                Answer(0x004a_4080, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x007d_7630, &[Bits(0x80)]),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x007d_7580, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x007d_7630, &[Bits(0x80)]),
                Answer(0x004a_4080, &[Zero, Bits(1), Bits(1)]),
                Answer(0x007d_7580, &[Zero, Zero, Bits(1)]),
                Answer(0x007d_0e40, &[Sample(4), Sample(9)]),
                Answer(0x007d_62e0, &[Sample(6), Sample(11)]),
                Answer(0x0075_f6f0, &[Sample(7), Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x007d_7630, &[Bits(0x80)]),
                Answer(0x004a_4080, &[Zero, Bits(1), Zero]),
                Answer(0x007d_7580, &[Zero, Zero, Bits(1)]),
                Answer(0x007d_0e40, &[Sample(4), Sample(9)]),
                Answer(0x007d_62e0, &[Sample(6)]),
                Answer(0x0075_f6f0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_41f0,
        control::surgerymenu_invoke_screen(i32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_ada4), Zero),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x91),
                Set32(Global(0x011d_ada4), At(2)),
                Set8(Member(2, 0x90), Zero),
                Answer(0x004d_c200, &[Sample(4)]),
                Answer(0x004d_c1f0, &[Sample(5)]),
                Answer(0x0070_3080, &[Sample(6)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_7280,
        control::trait_menu_do_click(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 0x50),
                Set32(Member(0, 0x4c), Zero),
                Set32(Global(0x011d_af64), Sample(5)),
                Answer(0x0078_77a0, &[Bits(0x80)]),
                Answer(0x0078_7780, &[Sample(12)]),
                Answer(0x007e_7850, &[Sample(13)]),
                Answer(0x0078_78d0, &[Sample(21)]),
                Answer(0x0070_0320, &[Sample(22)]),
                Answer(0x007e_71b0, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 0x50),
                Set32(Member(0, 0x4c), Zero),
                Set32(Global(0x011d_af64), Sample(5)),
                Set32(Global(0x011d_af70), Sample(14)),
                Set32(Global(0x0101_e568), Bits(1)),
                Set32(Global(0x0101_e56c), Bits(0xfff0_0001)),
                Answer(0x0078_77a0, &[Zero]),
                Answer(0x00a0_11b0, &[Bits(0x0033_0000)]),
                Answer(0x0078_78d0, &[Sample(21)]),
                Answer(0x0070_0320, &[Sample(22)]),
                Answer(0x007e_71b0, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 0x54),
                Set32(Member(0, 0x4c), Bits(0xc000_0000)),
                Set32(Global(0x011d_af64), Sample(5)),
                Set32(Global(0x011d_af70), Sample(14)),
                Set32(Global(0x0101_e568), Zero),
                Set32(Global(0x0101_e56c), Bits(0xb7f9_8000)),
                Set32(Member(0, 0x50), Bits(0x8000_0001)),
                Answer(0x0078_77a0, &[Zero]),
                Answer(0x00a0_11b0, &[Bits(0x8033_0000)]),
                Answer(0x0078_78d0, &[Sample(21)]),
                Answer(0x0070_0320, &[Sample(22)]),
                Answer(0x007e_71b0, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 0x54),
                Set32(Member(0, 0x4c), Bits(0xc000_0000)),
                Set32(Global(0x011d_af64), Sample(5)),
                Set32(Global(0x011d_af70), Sample(14)),
                Set32(Global(0x0101_e568), Zero),
                Set32(Global(0x0101_e56c), Bits(0xb7f9_8000)),
                Set32(Member(0, 0x50), Bits(1)),
                Answer(0x0078_77a0, &[Zero]),
                Answer(0x00a0_11b0, &[Bits(0x8033_0000)]),
                Answer(0x0078_7760, &[Sample(19)]),
                Answer(0x007e_7850, &[Sample(20)]),
                Answer(0x0078_78d0, &[Sample(21)]),
                Answer(0x0070_0320, &[Sample(22)]),
                Answer(0x007e_71b0, &[Sample(23)]),
            ],
            &[
                Arguments(&[At(0), Bits(5), Sample(2)]),
                Region(0, 0x50),
                Set32(Member(0, 0x4c), Zero),
                Set32(Global(0x011d_af64), Sample(5)),
                Answer(0x0070_6f30, &[Sample(3)]),
                Answer(0x0070_0320, &[Sample(7)]),
                Answer(0x0073_14c0, &[Sample(8)]),
                Answer(0x007e_71b0, &[Sample(9)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(6), Sample(2)]),
                Answer(0x007e_6e10, &[Sample(10)]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Bits(0x2006), Sample(2)])],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_8db0,
        control::tutorial_menu_do_click(Ptr, i32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1), Sample(2)]),
                Answer(0x007e_8e20, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(2), Sample(2)]),
                Answer(0x007e_8e40, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(3), Sample(2)]),
                Answer(0x007e_8d60, &[Sample(5)]),
            ],
            &[Arguments(&[Sample(0), Zero, Sample(2)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x007e_eb50, control::is_desired_attack_control_pressed(u32, u8, u32) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, Sample(2)]),
                Set32(Global(0x011d_ea0c), Sample(5)),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0087_7720, &[Sample(6)]),
            ],
            &[
                Arguments(&[Zero, Zero, Sample(2)]),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x004b_71d0, &[Bits(1)]),
                Answer(0x0071_7a40, &[Sample(12)]),
            ],
            &[
                Arguments(&[Bits(1), Zero, Sample(2)]),
                Set32(Global(0x011d_ea0c), Sample(5)),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0087_7720, &[Sample(6)]),
                Answer(0x00a2_3a50, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(1), Zero, Sample(2)]),
                Set32(Global(0x011d_ea0c), Sample(5)),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0087_7720, &[Sample(6)]),
                Answer(0x00a2_3a50, &[Zero]),
            ],
            &[
                Arguments(&[Bits(2), Zero, Sample(2)]),
                Set32(Global(0x011d_ea0c), Sample(5)),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0087_7720, &[Sample(6)]),
                Answer(0x00a2_4180, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(2), Zero, Sample(2)]),
                Set32(Global(0x011d_ea0c), Sample(5)),
                Set8(Global(0x011d_b0b2), Sample(9)),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0087_7720, &[Sample(6)]),
                Answer(0x00a2_4180, &[Zero]),
            ],
            &[
                Arguments(&[Bits(3), Zero, Sample(2)]),
                Set32(Global(0x011d_ea0c), Sample(5)),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0087_7720, &[Sample(6)]),
                Answer(0x00a2_4180, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(3), Zero, Sample(2)]),
                Set32(Global(0x011d_ea0c), Sample(5)),
                Set8(Global(0x011d_b0b3), Sample(11)),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0087_7720, &[Sample(6)]),
                Answer(0x00a2_4180, &[Zero]),
            ],
            &[
                Arguments(&[Bits(2), Zero, Sample(2)]),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x004b_71d0, &[Bits(1)]),
                Answer(0x0071_7a40, &[Sample(12)]),
            ],
            &[
                Arguments(&[Bits(3), Zero, Sample(2)]),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x004b_71d0, &[Bits(1)]),
                Answer(0x0071_7a40, &[Sample(12)]),
            ],
            &[
                Arguments(&[Zero, Bits(1), Sample(2)]),
                Answer(0x004b_7210, &[Sample(3)]),
                Answer(0x004b_71d0, &[Bits(1)]),
                Answer(0x0071_7a40, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_7830, control::invoke_get_milliseconds(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x29),
                    Set8(Member(0, 0x28), Bits(1)),
                    Answer(0x0082_5c00, &[Sample(1)]),
                    Answer(0x007f_7970, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x29),
                    Set8(Member(0, 0x28), Zero),
                    Answer(0x0082_5c00, &[Sample(1)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_7ee0, control::fo_rendered_menu_on_idle(Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x007f_af10, &[Zero])],
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x007f_af10, &[Bits(1)]),
                    Answer(0x0082_5c00, &[Sample(2)]),
                    Answer(0x007f_8320, &[Sample(3)]),
                    Answer(0x007f_a220, &[Sample(4)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_a220,
        control::fopipboymanager_invoke_check(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0070_3d50, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x4c0),
                Set32(Member(2, 0x4bc), Zero),
                Answer(0x0070_3d50, &[Zero]),
                Answer(0x004b_7210, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x4c0),
                Set32(Member(2, 0x4bc), Bits(3)),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Set32(Global(0x0101_2054), Sample(14)),
                Answer(0x0070_3d50, &[Zero]),
                Answer(0x004b_7210, &[At(2), Sample(4)]),
                Answer(0x0042_4940, &[Zero]),
                Answer(0x0095_0a60, &[Sample(7)]),
                Answer(0x0049_1040, &[Zero]),
                Answer(0x008e_eaa0, &[Sample(13)]),
                Answer(0x0084_d030, &[Sample(15)]),
                Answer(0x0049_1180, &[Sample(16)]),
                Answer(0x0049_3900, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x4c0),
                Set32(Member(2, 0x4bc), Bits(3)),
                Answer(0x0070_3d50, &[Zero]),
                Answer(0x004b_7210, &[At(2), Sample(4)]),
                Answer(0x0042_4940, &[Bits(4)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x4c0),
                Set32(Member(2, 0x4bc), Bits(3)),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Set32(Global(0x0101_2054), Sample(14)),
                Answer(0x0070_3d50, &[Zero]),
                Answer(0x004b_7210, &[At(2), Sample(4)]),
                Answer(0x0042_4940, &[Bits(0x80)]),
                Answer(0x0095_0a60, &[Sample(7)]),
                Answer(0x0049_1040, &[Bits(1)]),
                Answer(0x0048_f7f0, &[Sample(9)]),
                Answer(0x005f_2420, &[Zero]),
                Answer(0x0049_4710, &[Zero]),
                Answer(0x008e_eaa0, &[Sample(13)]),
                Answer(0x0084_d030, &[Sample(15)]),
                Answer(0x0049_1180, &[Sample(16)]),
                Answer(0x0049_3900, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x4c0),
                Set32(Member(2, 0x4bc), Bits(3)),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Set32(Global(0x0101_2054), Sample(14)),
                Answer(0x0070_3d50, &[Zero]),
                Answer(0x004b_7210, &[At(2), Sample(4)]),
                Answer(0x0042_4940, &[Bits(0x80)]),
                Answer(0x0095_0a60, &[Sample(7)]),
                Answer(0x0049_1040, &[Bits(1)]),
                Answer(0x0048_f7f0, &[Sample(9)]),
                Answer(0x005f_2420, &[Bits(1)]),
                Answer(0x008e_eaa0, &[Sample(13)]),
                Answer(0x0084_d030, &[Sample(15)]),
                Answer(0x0049_1180, &[Sample(16)]),
                Answer(0x0049_3900, &[Sample(17)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(2, 0x4c0),
                Set32(Member(2, 0x4bc), Bits(3)),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Set32(Global(0x0101_2054), Sample(14)),
                Answer(0x0070_3d50, &[Zero]),
                Answer(0x004b_7210, &[At(2), Sample(4)]),
                Answer(0x0042_4940, &[Bits(0x80)]),
                Answer(0x0095_0a60, &[Sample(7)]),
                Answer(0x0049_1040, &[Bits(1)]),
                Answer(0x0048_f7f0, &[Sample(9)]),
                Answer(0x005f_2420, &[Zero]),
                Answer(0x0049_4710, &[Bits(1)]),
                Answer(0x0049_4740, &[Sample(12)]),
                Answer(0x008e_eaa0, &[Sample(13)]),
                Answer(0x0084_d030, &[Sample(15)]),
                Answer(0x0049_1180, &[Sample(16)]),
                Answer(0x0049_3900, &[Sample(17)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_a7a0,
        control::fo_pipboy_manager_fade_light_effect(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x161),
                Set8(Member(0, 0x160), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x16c),
                Set8(Member(0, 0x160), Bits(1)),
                Answer(0x0082_5c00, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x16c),
                Set8(Member(0, 0x160), Bits(1)),
                Answer(0x0082_5c00, &[Sample(3)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_007fbee0() {
    Diff::new(entry!(
        0x007f_bee0,
        control::fo_rendered_menu_do_effect(Ptr, u32, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xd0),
                Set32(Global(0x011a_e5e8), Sample(6)),
                Set32(Global(0x011a_e5ec), Sample(8)),
                Set32(Global(0x011a_e5f0), Sample(10)),
                Set32(Global(0x0120_07e8), Sample(11)),
                Set32(Global(0x011a_e5f4), Sample(19)),
                Set8(Member(0, 0x4d), Zero),
                Set8(Member(0, 0x60), Zero),
                Set8(Member(0, 0x74), Zero),
                Set8(Member(0, 0x95), Zero),
                Set32(Global(0x0120_07f0), Sample(33)),
                Set32(Global(0x011a_e5f8), Sample(36)),
                Set32(Global(0x0120_07f4), Sample(38)),
                Set32(Global(0x0101_2054), Sample(40)),
                Set32(Global(0x0120_0800), Sample(42)),
                Set32(Global(0x0120_0804), Sample(44)),
                Set32(Global(0x0120_0808), Sample(46)),
                Set32(Global(0x0120_080c), Sample(48)),
                Set8(Member(0, 0x2a), Zero),
                Set32(Global(0x0120_07ec), Sample(57)),
                Answer(0x004b_7210, &[Sample(4)]),
                Answer(0x006e_5cc0, &[Sample(12)]),
                Answer(0x004b_c320, &[Sample(13)]),
                Answer(0x0066_b0d0, &[Sample(14), Sample(61)]),
                Answer(0x0070_5990, &[Bits(0x3430_0000)]),
                Answer(0x0071_7860, &[Sample(16)]),
                Answer(0x0043_c4b0, &[Sample(58)]),
                Answer(0x004e_3270, &[Sample(59)]),
                Answer(0x00b9_7550, &[Sample(60)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xd0),
                Set32(Global(0x011a_e5e8), Sample(6)),
                Set32(Global(0x011a_e5ec), Sample(8)),
                Set32(Global(0x011a_e5f0), Sample(10)),
                Set32(Global(0x0120_07e8), Sample(11)),
                Set32(Global(0x011a_e5f4), Sample(19)),
                Set8(Member(0, 0x4d), Zero),
                Set8(Member(0, 0x60), Zero),
                Set8(Member(0, 0x74), Zero),
                Set8(Member(0, 0x95), Zero),
                Set32(Global(0x0120_07f0), Sample(33)),
                Set32(Global(0x011a_e5f8), Sample(36)),
                Set32(Global(0x0120_07f4), Sample(38)),
                Set32(Global(0x0101_2054), Sample(40)),
                Set32(Global(0x0120_0800), Sample(42)),
                Set32(Global(0x0120_0804), Sample(44)),
                Set32(Global(0x0120_0808), Sample(46)),
                Set32(Global(0x0120_080c), Sample(48)),
                Set8(Member(0, 0x2a), Zero),
                Set32(Global(0x0120_07ec), Sample(57)),
                Answer(0x004b_7210, &[Sample(4)]),
                Answer(0x006e_5cc0, &[Sample(12)]),
                Answer(0x004b_c320, &[Sample(13)]),
                Answer(0x0066_b0d0, &[Sample(14), Sample(61)]),
                Answer(0x0070_5990, &[Zero]),
                Answer(0x00a0_11b0, &[Sample(18)]),
                Answer(0x0043_c4b0, &[Sample(58)]),
                Answer(0x004e_3270, &[Sample(59)]),
                Answer(0x00b9_7550, &[Sample(60)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xd0),
                Set32(Global(0x011a_e5e8), Sample(6)),
                Set32(Global(0x011a_e5ec), Sample(8)),
                Set32(Global(0x011a_e5f0), Sample(10)),
                Set32(Global(0x0120_07e8), Sample(11)),
                Set32(Global(0x011a_e5f4), Sample(19)),
                Set8(Member(0, 0x4d), Bits(1)),
                Set8(Member(0, 0x60), Zero),
                Set8(Member(0, 0x74), Zero),
                Set8(Member(0, 0x95), Zero),
                Set32(Global(0x0120_07f0), Sample(33)),
                Set32(Global(0x011a_e5f8), Sample(36)),
                Set32(Global(0x0120_07f4), Sample(38)),
                Set32(Global(0x0101_2054), Sample(40)),
                Set32(Global(0x0120_0800), Sample(42)),
                Set32(Global(0x0120_0804), Sample(44)),
                Set32(Global(0x0120_0808), Sample(46)),
                Set32(Global(0x0120_080c), Sample(48)),
                Set8(Member(0, 0x2a), Zero),
                Set32(Global(0x0120_07ec), Sample(57)),
                Answer(0x004b_7210, &[Sample(4)]),
                Answer(0x006e_5cc0, &[Sample(12)]),
                Answer(0x004b_c320, &[Sample(13)]),
                Answer(0x0066_b0d0, &[Sample(14), Sample(61)]),
                Answer(0x0070_5990, &[Zero]),
                Answer(0x00a0_11b0, &[Sample(18)]),
                Answer(0x0043_c4b0, &[Sample(58)]),
                Answer(0x004e_3270, &[Sample(59)]),
                Answer(0x00b9_7550, &[Sample(60)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xd0),
                Set32(Global(0x011a_e5e8), Sample(6)),
                Set32(Global(0x011a_e5ec), Sample(8)),
                Set32(Global(0x011a_e5f0), Sample(10)),
                Set32(Global(0x0120_07e8), Sample(11)),
                Set32(Global(0x011a_e5f4), Sample(19)),
                Set8(Member(0, 0x4d), Zero),
                Set8(Member(0, 0x60), Bits(1)),
                Set8(Member(0, 0x74), Zero),
                Set8(Member(0, 0x95), Zero),
                Set32(Global(0x0120_07f0), Sample(33)),
                Set32(Global(0x011a_e5f8), Sample(36)),
                Set32(Global(0x0120_07f4), Sample(38)),
                Set32(Global(0x0101_2054), Sample(40)),
                Set32(Global(0x0120_0800), Sample(42)),
                Set32(Global(0x0120_0804), Sample(44)),
                Set32(Global(0x0120_0808), Sample(46)),
                Set32(Global(0x0120_080c), Sample(48)),
                Set8(Member(0, 0x2a), Zero),
                Set32(Global(0x0120_07ec), Sample(57)),
                Answer(0x004b_7210, &[Sample(4)]),
                Answer(0x006e_5cc0, &[Sample(12)]),
                Answer(0x004b_c320, &[Sample(13)]),
                Answer(0x0066_b0d0, &[Sample(14), Sample(61)]),
                Answer(0x0070_5990, &[Zero]),
                Answer(0x00a0_11b0, &[Sample(18)]),
                Answer(0x0071_7860, &[Sample(23)]),
                Answer(0x0043_c4b0, &[Sample(58)]),
                Answer(0x004e_3270, &[Sample(59)]),
                Answer(0x00b9_7550, &[Sample(60)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xd0),
                Set32(Global(0x011a_e5e8), Sample(6)),
                Set32(Global(0x011a_e5ec), Sample(8)),
                Set32(Global(0x011a_e5f0), Sample(10)),
                Set32(Global(0x0120_07e8), Sample(11)),
                Set32(Global(0x011a_e5f4), Sample(19)),
                Set8(Member(0, 0x4d), Zero),
                Set8(Member(0, 0x60), Zero),
                Set8(Member(0, 0x74), Bits(1)),
                Set8(Member(0, 0x95), Zero),
                Set32(Global(0x0120_07f0), Sample(33)),
                Set32(Global(0x011a_e5f8), Sample(36)),
                Set32(Global(0x0120_07f4), Sample(38)),
                Set32(Global(0x0101_2054), Sample(40)),
                Set32(Global(0x0120_0800), Sample(42)),
                Set32(Global(0x0120_0804), Sample(44)),
                Set32(Global(0x0120_0808), Sample(46)),
                Set32(Global(0x0120_080c), Sample(48)),
                Set8(Member(0, 0x2a), Zero),
                Set32(Global(0x0120_07ec), Sample(57)),
                Answer(0x004b_7210, &[Sample(4)]),
                Answer(0x006e_5cc0, &[Sample(12)]),
                Answer(0x004b_c320, &[Sample(13)]),
                Answer(0x0066_b0d0, &[Sample(14), Sample(61)]),
                Answer(0x0070_5990, &[Zero]),
                Answer(0x00a0_11b0, &[Sample(18)]),
                Answer(0x0071_7860, &[Sample(26)]),
                Answer(0x0043_c4b0, &[Sample(58)]),
                Answer(0x004e_3270, &[Sample(59)]),
                Answer(0x00b9_7550, &[Sample(60)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xd0),
                Region(31, 4),
                Region(34, 4),
                Set32(Global(0x011a_e5e8), Sample(6)),
                Set32(Global(0x011a_e5ec), Sample(8)),
                Set32(Global(0x011a_e5f0), Sample(10)),
                Set32(Global(0x0120_07e8), Sample(11)),
                Set32(Global(0x011a_e5f4), Sample(19)),
                Set8(Member(0, 0x4d), Zero),
                Set8(Member(0, 0x60), Zero),
                Set8(Member(0, 0x74), Zero),
                Set8(Member(0, 0x95), Bits(0x80)),
                Set32(Global(0x0120_07f0), Sample(33)),
                Set32(Global(0x011a_e5f8), Sample(36)),
                Set32(Global(0x0120_07f4), Sample(38)),
                Set8(Global(0x0120_07f8), Sample(39)),
                Set32(Global(0x0120_0800), Sample(42)),
                Set32(Global(0x0120_0804), Sample(44)),
                Set32(Global(0x0120_0808), Sample(46)),
                Set32(Global(0x0120_080c), Sample(48)),
                Set8(Member(0, 0x2a), Zero),
                Set32(Global(0x0120_07ec), Sample(57)),
                Answer(0x004b_7210, &[Sample(4)]),
                Answer(0x006e_5cc0, &[Sample(12)]),
                Answer(0x004b_c320, &[Sample(13)]),
                Answer(0x0066_b0d0, &[Sample(14), Sample(61)]),
                Answer(0x0070_5990, &[Zero]),
                Answer(0x00a0_11b0, &[Sample(18)]),
                Answer(0x0040_3e20, &[At(31), At(34)]),
                Answer(0x0043_c4b0, &[Sample(58)]),
                Answer(0x004e_3270, &[Sample(59)]),
                Answer(0x00b9_7550, &[Sample(60)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xd0),
                Region(31, 4),
                Region(34, 4),
                Set32(Global(0x011a_e5e8), Sample(6)),
                Set32(Global(0x011a_e5ec), Sample(8)),
                Set32(Global(0x011a_e5f0), Sample(10)),
                Set32(Global(0x0120_07e8), Sample(11)),
                Set32(Global(0x011a_e5f4), Sample(19)),
                Set8(Member(0, 0x4d), Zero),
                Set8(Member(0, 0x60), Zero),
                Set8(Member(0, 0x74), Zero),
                Set8(Member(0, 0x95), Bits(0x80)),
                Set32(Global(0x0120_07f0), Sample(33)),
                Set32(Global(0x011a_e5f8), Sample(36)),
                Set32(Global(0x0120_07f4), Sample(38)),
                Set8(Global(0x0120_07f8), Sample(39)),
                Set32(Global(0x0120_0800), Sample(42)),
                Set32(Global(0x0120_0804), Sample(44)),
                Set32(Global(0x0120_0808), Sample(46)),
                Set32(Global(0x0120_080c), Sample(48)),
                Set8(Member(0, 0x2a), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Set32(Global(0x0120_07ec), Sample(57)),
                Answer(0x004b_7210, &[Sample(4)]),
                Answer(0x006e_5cc0, &[Sample(12)]),
                Answer(0x004b_c320, &[Sample(13)]),
                Answer(0x0066_b0d0, &[Sample(14), Sample(61)]),
                Answer(0x0070_5990, &[Zero]),
                Answer(0x00a0_11b0, &[Sample(18)]),
                Answer(0x0040_3e20, &[At(31), At(34)]),
                Answer(0x0071_7860, &[Sample(51), Sample(52)]),
                Answer(0x004e_3270, &[Sample(53), Sample(55), Sample(59)]),
                Answer(0x00b8_c3b0, &[Sample(54)]),
                Answer(0x007f_beb0, &[Sample(56)]),
                Answer(0x0043_c4b0, &[Sample(58)]),
                Answer(0x00b9_7550, &[Sample(60)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_c2d0,
        control::fo_rendered_menu_prepare_geometry(Ptr, u32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Answer(0x0043_8220, &[Sample(2)]),
                Answer(0x00a5_9d30, &[Sample(3), Zero, Zero]),
                Answer(0x0043_8230, &[Sample(5)]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0049_ed90, &[Sample(9)]),
                Answer(0x0043_9340, &[Sample(10)]),
                Answer(0x0043_9390, &[Sample(11)]),
                Answer(0x0043_9410, &[Sample(12)]),
                Answer(0x004a_f350, &[Sample(13)]),
                Answer(0x00a5_a040, &[Sample(16)]),
                Answer(0x0043_d410, &[Sample(17)]),
                Answer(0x00a5_9c60, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Answer(0x0043_8220, &[Sample(2)]),
                Answer(0x00a5_9d30, &[Sample(3), Bits(1), Zero]),
                Answer(0x0043_8230, &[Sample(5)]),
                Answer(0x004a_f350, &[Sample(13)]),
                Answer(0x00a5_a040, &[Sample(16)]),
                Answer(0x0043_d410, &[Sample(17)]),
                Answer(0x00a5_9c60, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Answer(0x0043_8220, &[Sample(2)]),
                Answer(0x00a5_9d30, &[Sample(3), Zero, Zero]),
                Answer(0x0043_8230, &[Sample(5)]),
                Answer(0x00aa_13e0, &[Bits(1)]),
                Answer(0x0043_91c0, &[Sample(8)]),
                Answer(0x0049_ed90, &[Sample(9)]),
                Answer(0x0043_9340, &[Sample(10)]),
                Answer(0x0043_9390, &[Sample(11)]),
                Answer(0x0043_9410, &[Sample(12)]),
                Answer(0x004a_f350, &[Sample(13)]),
                Answer(0x00a5_a040, &[Sample(16)]),
                Answer(0x0043_d410, &[Sample(17)]),
                Answer(0x00a5_9c60, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Answer(0x0043_8220, &[Sample(2)]),
                Answer(0x00a5_9d30, &[Sample(3), Zero, Bits(1)]),
                Answer(0x0043_8230, &[Sample(5)]),
                Answer(0x00aa_13e0, &[Zero]),
                Answer(0x0049_ed90, &[Sample(9)]),
                Answer(0x0043_9340, &[Sample(10)]),
                Answer(0x0043_9390, &[Sample(11)]),
                Answer(0x0043_9410, &[Sample(12)]),
                Answer(0x004a_f350, &[Sample(13)]),
                Answer(0x004b_c450, &[Sample(15)]),
                Answer(0x00a5_a040, &[Sample(16)]),
                Answer(0x0043_d410, &[Sample(17)]),
                Answer(0x00a5_9c60, &[Sample(18)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_f820, control::fo_rendered_terminal_on_idle(Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xed),
                    Set8(Member(0, 0xec), Bits(1)),
                    Set32(Global(0x011d_b63c), Zero),
                    Answer(0x004b_7210, &[Sample(6)]),
                    Answer(0x0071_81d0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xed),
                    Set8(Member(0, 0xec), Zero),
                    Answer(0x007f_af10, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xed),
                    Set8(Member(0, 0xec), Bits(1)),
                    Set32(Global(0x011d_b63c), Bits(1)),
                    Answer(0x007f_f8c0, &[Zero]),
                    Answer(0x004b_7210, &[Sample(6)]),
                    Answer(0x0071_81d0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xed),
                    Set8(Member(0, 0xec), Bits(1)),
                    Set32(Global(0x011d_b63c), Bits(1)),
                    Set32(Member(0, 0xe8), Zero),
                    Answer(0x007f_f8c0, &[Bits(1)]),
                    Answer(0x006d_2c40, &[Zero]),
                    Answer(0x004b_7210, &[Sample(6)]),
                    Answer(0x0071_81d0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xed),
                    Set8(Member(0, 0xec), Bits(1)),
                    Set32(Global(0x011d_b63c), Bits(1)),
                    Set32(Member(0, 0xe8), Bits(0x0030_3cd8)),
                    Answer(0x007f_f8c0, &[Bits(1)]),
                    Answer(0x006d_2c40, &[Bits(0xffd4_0000), Sample(8)]),
                    Answer(0x007f_af10, &[Sample(9)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_faf0,
        control::fo_rendered_terminal_fade_out(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xed),
                Set32(Global(0x011d_b63c), Bits(1)),
                Answer(0x007f_fb80, &[Sample(2)]),
                Answer(0x007f_fb60, &[Sample(3), Sample(5)]),
                Answer(0x00b4_dfd0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xed),
                Set32(Global(0x011d_b63c), Zero),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00713c00() {
    Diff::new(entry!(0x0071_3c00, control::interfacemanager_destruct()))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x0045_38a0, &[Sample(0)]),
                    Answer(0x0076_b610, &[Bits(1)]),
                    Answer(0x0045_38c0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x0045_38a0, &[Sample(0)]),
                    Answer(0x0076_b610, &[Zero, Zero, Bits(1)]),
                    Answer(0x007b_5390, &[Zero, Zero]),
                    Answer(0x0045_38c0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[]),
                    Region(2, 4),
                    Answer(0x0045_38a0, &[Sample(0)]),
                    Answer(0x0076_b610, &[Zero, Zero, Bits(1)]),
                    Answer(0x007b_5390, &[At(2), Zero]),
                    Slot(2, 0, &[Sample(3)]),
                    Answer(0x0045_38c0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0072_8420, control::recipe_menu_do_gamepad(Ptr, u32, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Zero, Sample(2)]),
                    Answer(0x0070_2450, &[Zero]),
                ],
                &[
                    Arguments(&[Zero, Zero, Sample(2)]),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                ],
                &[
                    Arguments(&[At(0), Bits(3), Sample(2)]),
                    Region(0, 4),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                    Slot(0, 0xc, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Bits(4), Sample(2)]),
                    Region(0, 4),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                    Slot(0, 0xc, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xd), Sample(2)]),
                    Region(0, 4),
                    Set8(Global(0x011d_8ea5), Sample(6)),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                    Slot(0, 0x10, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xe), Sample(2)]),
                    Region(0, 4),
                    Set8(Global(0x011d_8ea5), Sample(6)),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                    Slot(0, 0x10, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0073_b430, control::bookmenu_get_step(u32) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                SlotAt(Member(0, 0x94), 128, 0x10, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0075_3870,
        control::char_gen_menu_do_enter(Ptr, i32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(8), Zero]),
                Region(0, 0x54),
                Set32(Member(0, 0x50), Bits(0x4f80_1803)),
                Answer(0x00a0_11b0, &[Bits(0x4f80_1803)]),
            ],
            &[
                Arguments(&[At(0), Bits(8), Zero]),
                Region(0, 0x54),
                Set32(Member(0, 0x50), Bits(0x3f80_00b1)),
                Answer(0x00a0_11b0, &[Bits(0xbf80_0800), Sample(16)]),
                Answer(0x007e_1110, &[Sample(5), Sample(9)]),
                Answer(0x0066_e9f0, &[Sample(6)]),
                Answer(0x00a0_1350, &[Sample(8), Sample(12)]),
                Answer(0x0066_e9b0, &[Sample(10)]),
                Answer(0x0070_0320, &[Sample(13), Sample(14)]),
                Answer(0x0070_6f30, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xa), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x5c),
                SlotAt(Member(0, 0x58), 128, 0, &[Sample(18)]),
                Slot(0, 0x10, &[Sample(19)]),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x4008),
                Bits(0x3432_0000),
            ])],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0075_4460,
        control::chargenmenu_invoke_player_set_value(u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x55),
                Set32(Global(0x011d_920c), At(2)),
                Set8(Member(2, 0x54), Bits(1)),
                Set32(Member(2, 0x28), Bits(1)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x011d_9224), Sample(7)),
                Set32(Global(0x011d_9210), Sample(10)),
                Answer(0x00a0_11b0, &[Sample(11), Sample(12)]),
                Answer(0x0093_a850, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_920c), Zero),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x011d_9224), Sample(7)),
                Set32(Global(0x011d_9210), Sample(10)),
                Answer(0x00a0_11b0, &[Sample(11), Sample(12)]),
                Answer(0x0093_a850, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x55),
                Set32(Global(0x011d_920c), At(2)),
                Set8(Member(2, 0x54), Zero),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x011d_9224), Sample(7)),
                Set32(Global(0x011d_9210), Sample(10)),
                Answer(0x00a0_11b0, &[Sample(11), Sample(12)]),
                Answer(0x0093_a850, &[Sample(13)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x55),
                Region(5, 0xa8),
                Set32(Global(0x011d_920c), At(2)),
                Set8(Member(2, 0x54), Bits(0x80)),
                Set32(Member(2, 0x28), Zero),
                Set32(Global(0x011d_ea3c), At(5)),
                Set32(Global(0x011d_9224), Sample(7)),
                SlotAt(Member(5, 0xa4), 128, 0, &[Sample(6)]),
                Answer(0x00a0_11b0, &[Sample(8)]),
                Slot(5, 0x394, &[Sample(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_e0b0, control::container_menu_pickpocket_check(Ptr, u32, i32) -> bool))
        .goes_by_address(&[0x0064_3400])
        .with_paths(
            &[
                &[Arguments(&[Bits(0xffbf_ff28), Zero, Bits(1)])],
                &[Arguments(&[
                    Bits(0xffbf_ff28),
                    Bits(0x8000_0000),
                    Bits(0x8000_0001),
                ])],
                &[
                    Arguments(&[Bits(0xffbf_ff28), At(1), Bits(1)]),
                    Region(1, 4),
                    Slot(1, 0x230, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(1)]),
                    Region(1, 0xa8),
                    Region(5, 4),
                    Region(0, 0xfc),
                    Region(20, 0x104),
                    Set32(Global(0x011d_ea3c), At(5)),
                    Set32(Member(0, 0xf8), Bits(0x3430_00c8)),
                    Set8(Member(0, 0x88), Zero),
                    Slot(1, 0x230, &[Zero]),
                    SlotAt(Member(1, 0xa4), 128, 8, &[Sample(4)]),
                    Answer(0x0066_ef20, &[Sample(6)]),
                    Answer(0x0064_3400, &[Bits(1)]),
                    Slot(5, 0x47c, &[Sample(8)]),
                    Answer(0x0047_6c00, &[Sample(9)]),
                    Answer(0x00aa_5230, &[Zero]),
                    Answer(0x004d_5c60, &[Sample(13)]),
                    Answer(0x0041_81e0, &[Sample(19), At(20)]),
                    SlotAt(Member(20, 0x100), 129, 0xc, &[Sample(21)]),
                    Answer(0x0047_e040, &[Bits(2)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(1)]),
                    Region(1, 0xa8),
                    Region(5, 4),
                    Region(0, 0x8a),
                    Region(20, 0x104),
                    Set32(Global(0x011d_ea3c), At(5)),
                    Set32(Global(0x0101_62c0), Sample(15)),
                    Slot(1, 0x230, &[Zero]),
                    SlotAt(Member(1, 0xa4), 128, 8, &[Sample(4)]),
                    Answer(0x0066_ef20, &[Sample(6)]),
                    Answer(0x0064_3400, &[Bits(0xc000_0001)]),
                    Slot(5, 0x47c, &[Sample(8)]),
                    Answer(0x0047_6c00, &[Sample(9)]),
                    Answer(0x00aa_5230, &[Bits(0xd000_0000)]),
                    Answer(0x008c_00e0, &[Sample(14)]),
                    Answer(0x0040_3df0, &[Sample(16)]),
                    Answer(0x0070_52f0, &[Sample(17)]),
                    Answer(0x0041_81e0, &[Sample(19), At(20)]),
                    SlotAt(Member(20, 0x100), 129, 0xc, &[Sample(21)]),
                    Answer(0x0047_e040, &[Bits(2)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(1)]),
                    Region(1, 0xa8),
                    Region(5, 4),
                    Region(0, 0xfc),
                    Region(20, 0x104),
                    Set32(Global(0x011d_ea3c), At(5)),
                    Set32(Member(0, 0xf8), Bits(0xb430_00c8)),
                    Slot(1, 0x230, &[Zero]),
                    SlotAt(Member(1, 0xa4), 128, 8, &[Sample(4)]),
                    Answer(0x0066_ef20, &[Sample(6)]),
                    Answer(0x0064_3400, &[Bits(0xc000_0001)]),
                    Slot(5, 0x47c, &[Sample(8)]),
                    Answer(0x0047_6c00, &[Sample(9)]),
                    Answer(0x00aa_5230, &[Bits(0x5000_0000)]),
                    Answer(0x0041_81e0, &[Sample(19), At(20)]),
                    SlotAt(Member(20, 0x100), 129, 0xc, &[Sample(21)]),
                    Answer(0x0047_e040, &[Bits(2)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(1)]),
                    Region(1, 0xa8),
                    Region(5, 4),
                    Region(0, 0xfc),
                    Region(20, 0x104),
                    Set32(Global(0x011d_ea3c), At(5)),
                    Set32(Member(0, 0xf8), Bits(0xb430_00c8)),
                    Slot(1, 0x230, &[Zero]),
                    SlotAt(Member(1, 0xa4), 128, 8, &[Sample(4)]),
                    Answer(0x0066_ef20, &[Sample(6)]),
                    Answer(0x0064_3400, &[Bits(0xc000_0001)]),
                    Slot(5, 0x47c, &[Sample(8)]),
                    Answer(0x0047_6c00, &[Sample(9)]),
                    Answer(0x00aa_5230, &[Bits(0x5000_0000)]),
                    Answer(0x0041_81e0, &[Sample(19), At(20)]),
                    SlotAt(Member(20, 0x100), 129, 0xc, &[Sample(21)]),
                    Answer(0x0047_e040, &[Bits(4)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Bits(1)]),
                    Region(1, 0xa8),
                    Region(5, 4),
                    Region(0, 0xfc),
                    Region(20, 0x104),
                    Region(23, 4),
                    Set32(Global(0x011d_ea3c), At(5)),
                    Set32(Member(0, 0xf8), Bits(0xb430_00c8)),
                    Slot(1, 0x230, &[Zero]),
                    SlotAt(Member(1, 0xa4), 128, 8, &[Sample(4)]),
                    Answer(0x0066_ef20, &[Sample(6)]),
                    Answer(0x0064_3400, &[Bits(0xc000_0001)]),
                    Slot(5, 0x47c, &[Sample(8)]),
                    Answer(0x0047_6c00, &[Sample(9)]),
                    Answer(0x00aa_5230, &[Bits(0x5000_0000)]),
                    Answer(0x0041_81e0, &[Sample(19), At(20)]),
                    SlotAt(Member(20, 0x100), 129, 0xc, &[Sample(21)]),
                    Answer(0x0047_e040, &[Bits(0x8000_0004)]),
                    Answer(0x0040_3e20, &[At(23)]),
                    Answer(0x00ec_62c0, &[Sample(25)]),
                    Answer(0x0094_fd30, &[Sample(26)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_28c0, control::dialog_menu_do_gamepad(Ptr, i32, u32) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Zero, Sample(2)]),
                    Answer(0x0070_2450, &[Zero]),
                ],
                &[
                    Arguments(&[Zero, Zero, Sample(2)]),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                ],
                &[
                    Arguments(&[At(0), Bits(9), Sample(2)]),
                    Region(0, 8),
                    Set32(Global(0x011d_9500), Sample(4)),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                    Answer(0x00a0_1230, &[Bits(1)]),
                    Slot(0, 0xc, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Bits(9), Sample(2)]),
                    Region(0, 0x44),
                    Set32(Global(0x011d_9500), Sample(4)),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                    Answer(0x00a0_1230, &[Zero]),
                    SlotAt(Member(0, 0x40), 128, 4, &[Sample(8)]),
                    Slot(0, 0xc, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_00f0, control::hudmainmenu_update_offset(Ptr, Ptr) -> f64))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xa8),
                    Region(0, 0x6c),
                    Region(4, 4),
                    Region(5, 0xc),
                    Set32(Member(0, 0x68), At(4)),
                    SlotAt(Member(1, 0xa4), 128, 0xc, &[Sample(2)]),
                    Answer(0x0040_4010, &[Sample(3), Sample(10)]),
                    Slot(4, 0x148, &[At(5)]),
                    Answer(0x005e_58f0, &[Sample(8), Sample(9)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xa8),
                    Region(0, 0x6c),
                    Region(4, 4),
                    Set32(Member(0, 0x68), At(4)),
                    Set32(Global(0x011c_a278), Sample(6)),
                    SlotAt(Member(1, 0xa4), 128, 0xc, &[Sample(2)]),
                    Answer(0x0040_4010, &[Sample(3), Sample(10)]),
                    Slot(4, 0x148, &[Zero]),
                    Answer(0x005e_58f0, &[Sample(8), Sample(9)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0077_c440,
        control::hudmainmenu_update_global_2(u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(3, 4),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x011d_96c0), Zero),
                Set32(Member(3, 0), Bits(0x8000_0001)),
                Answer(0x0087_f9f0, &[Zero]),
                Answer(0x0043_d4d0, &[At(3)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 4),
                Region(4, 0x205),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Global(0x011d_96c0), At(4)),
                Set32(Member(3, 0), Bits(1)),
                Set8(Member(4, 0x204), Bits(1)),
                Answer(0x0087_f9f0, &[Zero]),
                Answer(0x0043_d4d0, &[At(3)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 4),
                Region(4, 0x205),
                Region(7, 0xc),
                Region(1, 0xa8),
                Set32(Global(0x011d_ea3c), At(1)),
                Set32(Global(0x011d_96c0), At(4)),
                Set32(Member(3, 0), Bits(1)),
                Set8(Member(4, 0x204), Zero),
                Answer(0x0087_f9f0, &[Zero]),
                Answer(0x0043_d4d0, &[At(3)]),
                Answer(0x0040_1000, &[At(7)]),
                SlotAt(Member(1, 0xa4), 128, 0xc, &[Sample(10)]),
                Answer(0x00ec_62c0, &[Sample(11)]),
                Answer(0x005a_e3d0, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0077_e4f0, control::hudmainmenu_invoke_global(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x6c),
                    Region(3, 0xc),
                    Region(0, 0x204),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Global(0x0101_6408), Sample(6)),
                    Set32(Global(0x0101_640c), Sample(7)),
                    Set32(Global(0x0107_3828), Zero),
                    Set32(Global(0x0107_382c), Zero),
                    Set32(Member(1, 0x68), Zero),
                    Set32(Global(0x0101_7a40), Sample(14)),
                    Set32(Global(0x0101_7a44), Sample(15)),
                    Set32(Global(0x011d_979c), Sample(19)),
                    Set32(Global(0x0101_6248), Sample(20)),
                    Set32(Member(0, 0x200), Zero),
                    Answer(0x008d_6f30, &[Sample(2)]),
                    Slot(1, 0x1f4, &[At(3)]),
                    Answer(0x0088_5560, &[Zero]),
                    Answer(0x008b_e7a0, &[Sample(10)]),
                    Answer(0x00ec_62c0, &[Sample(11)]),
                    Answer(0x0064_8a10, &[Sample(12)]),
                    Answer(0x00a0_11b0, &[Zero]),
                    Answer(0x00a0_7c60, &[Sample(21)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x6c),
                    Region(3, 0xc),
                    Region(13, 4),
                    Region(0, 0x204),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Global(0x0101_6408), Sample(6)),
                    Set32(Global(0x0101_640c), Sample(7)),
                    Set32(Global(0x0107_3828), Zero),
                    Set32(Global(0x0107_382c), Zero),
                    Set32(Member(1, 0x68), At(13)),
                    Set32(Global(0x011d_979c), Sample(19)),
                    Set32(Global(0x0101_6248), Sample(20)),
                    Set32(Member(0, 0x200), Zero),
                    Answer(0x008d_6f30, &[Sample(2)]),
                    Slot(1, 0x1f4, &[At(3)]),
                    Answer(0x0088_5560, &[Zero]),
                    Answer(0x008b_e7a0, &[Sample(10)]),
                    Answer(0x00ec_62c0, &[Sample(11)]),
                    Answer(0x0064_8a10, &[Sample(12)]),
                    Slot(13, 0x300, &[Sample(16)]),
                    Answer(0x00a0_11b0, &[Zero]),
                    Answer(0x00a0_7c60, &[Sample(21)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x6c),
                    Region(3, 0xc),
                    Region(13, 4),
                    Region(0, 0x204),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Global(0x0101_6408), Sample(6)),
                    Set32(Global(0x0101_640c), Sample(7)),
                    Set32(Global(0x0107_3828), Bits(0xe000_0001)),
                    Set32(Global(0x0107_382c), Bits(0x4007_244c)),
                    Set32(Member(1, 0x68), At(13)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Zero),
                    Set32(Member(0, 0x200), Zero),
                    Answer(0x008d_6f30, &[Sample(2)]),
                    Slot(1, 0x1f4, &[At(3)]),
                    Answer(0x0088_5560, &[Bits(0xff80_41c0)]),
                    Answer(0x008b_e7a0, &[Sample(10)]),
                    Answer(0x00ec_62c0, &[Sample(11)]),
                    Answer(0x0064_8a10, &[Sample(12)]),
                    Slot(13, 0x300, &[Sample(16)]),
                    Answer(0x00a0_11b0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x6c),
                    Region(3, 0xc),
                    Region(0, 0x204),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Global(0x0101_6408), Sample(6)),
                    Set32(Global(0x0101_640c), Sample(7)),
                    Set32(Global(0x0107_3828), Bits(0x1000_0000)),
                    Set32(Global(0x0107_382c), Bits(0xe000_1000)),
                    Set32(Member(1, 0x68), Zero),
                    Set32(Global(0x0101_7a40), Sample(14)),
                    Set32(Global(0x0101_7a44), Sample(15)),
                    Set32(Member(0, 0x200), Zero),
                    Answer(0x008d_6f30, &[Sample(2)]),
                    Slot(1, 0x1f4, &[At(3)]),
                    Answer(0x0088_5560, &[Bits(0x4000_a80c)]),
                    Answer(0x008b_e7a0, &[Sample(10)]),
                    Answer(0x00ec_62c0, &[Sample(11)]),
                    Answer(0x0064_8a10, &[Sample(12)]),
                    Answer(0x00a0_11b0, &[Bits(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x6c),
                    Region(3, 0xc),
                    Region(0, 0x204),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Global(0x0101_6408), Sample(6)),
                    Set32(Global(0x0101_640c), Sample(7)),
                    Set32(Global(0x0107_3828), Bits(2)),
                    Set32(Global(0x0107_382c), Bits(0x5000_0000)),
                    Set32(Member(1, 0x68), Zero),
                    Set32(Global(0x0101_7a40), Sample(14)),
                    Set32(Global(0x0101_7a44), Sample(15)),
                    Set32(Global(0x0101_2060), Bits(7)),
                    Set32(Global(0x0101_2064), Bits(0xe7f2_7400)),
                    Set32(Member(0, 0x200), Zero),
                    Answer(0x008d_6f30, &[Sample(2)]),
                    Slot(1, 0x1f4, &[At(3)]),
                    Answer(0x0088_5560, &[Bits(0x3f80_a431)]),
                    Answer(0x008b_e7a0, &[Sample(10)]),
                    Answer(0x00ec_62c0, &[Sample(11)]),
                    Answer(0x0064_8a10, &[Sample(12)]),
                    Answer(0x00a0_11b0, &[Bits(0x0022_b800)]),
                    Answer(0x00a0_7fc0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x6c),
                    Region(3, 0xc),
                    Region(0, 0x204),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Global(0x0101_6408), Sample(6)),
                    Set32(Global(0x0101_640c), Sample(7)),
                    Set32(Global(0x0107_3828), Bits(2)),
                    Set32(Global(0x0107_382c), Bits(0x5000_0000)),
                    Set32(Member(1, 0x68), Zero),
                    Set32(Global(0x0101_7a40), Sample(14)),
                    Set32(Global(0x0101_7a44), Sample(15)),
                    Set32(Global(0x011d_979c), Sample(19)),
                    Set32(Global(0x0101_6248), Sample(20)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x9c10_0000)),
                    Set32(Member(0, 0x200), Zero),
                    Answer(0x008d_6f30, &[Sample(2)]),
                    Slot(1, 0x1f4, &[At(3)]),
                    Answer(0x0088_5560, &[Bits(0x3f80_a1b1)]),
                    Answer(0x008b_e7a0, &[Sample(10)]),
                    Answer(0x00ec_62c0, &[Sample(11)]),
                    Answer(0x0064_8a10, &[Sample(12)]),
                    Answer(0x00a0_11b0, &[Bits(0x81)]),
                    Answer(0x00a0_7fc0, &[Bits(0x80)]),
                    Answer(0x00a0_7c60, &[Sample(25)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x6c),
                    Region(3, 0xc),
                    Region(0, 0x204),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Global(0x0101_6408), Sample(6)),
                    Set32(Global(0x0101_640c), Sample(7)),
                    Set32(Global(0x0107_3828), Bits(2)),
                    Set32(Global(0x0107_382c), Bits(0x5000_0000)),
                    Set32(Member(1, 0x68), Zero),
                    Set32(Global(0x0101_7a40), Sample(14)),
                    Set32(Global(0x0101_7a44), Sample(15)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0x2414_0000)),
                    Set32(Member(0, 0x200), Bits(0x0100_0000)),
                    Answer(0x008d_6f30, &[Sample(2)]),
                    Slot(1, 0x1f4, &[At(3)]),
                    Answer(0x0088_5560, &[Bits(0x3f80_a1b1)]),
                    Answer(0x008b_e7a0, &[Sample(10)]),
                    Answer(0x00ec_62c0, &[Sample(11)]),
                    Answer(0x0064_8a10, &[Sample(12)]),
                    Answer(0x00a0_11b0, &[Bits(0x8000_0081)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x6c),
                    Region(3, 0xc),
                    Region(0, 0x204),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set32(Global(0x0101_6408), Sample(6)),
                    Set32(Global(0x0101_640c), Sample(7)),
                    Set32(Global(0x0107_3828), Bits(2)),
                    Set32(Global(0x0107_382c), Bits(0x5000_0000)),
                    Set32(Member(1, 0x68), Zero),
                    Set32(Global(0x0101_7a40), Sample(14)),
                    Set32(Global(0x0101_7a44), Sample(15)),
                    Set32(Global(0x011d_979c), Sample(19)),
                    Set32(Global(0x0101_6248), Sample(20)),
                    Set32(Global(0x0101_2060), Zero),
                    Set32(Global(0x0101_2064), Bits(0xe435_0000)),
                    Set32(Member(0, 0x200), Bits(4)),
                    Answer(0x008d_6f30, &[Sample(2)]),
                    Slot(1, 0x1f4, &[At(3)]),
                    Answer(0x0088_5560, &[Bits(0x3f80_a1b1)]),
                    Answer(0x008b_e7a0, &[Sample(10)]),
                    Answer(0x00ec_62c0, &[Sample(11)]),
                    Answer(0x0064_8a10, &[Sample(12)]),
                    Answer(0x00a0_11b0, &[Bits(0x81)]),
                    Answer(0x00a0_7fc0, &[Bits(4)]),
                    Answer(0x00a0_7c60, &[Sample(25)]),
                    Answer(0x0043_d410, &[Sample(27)]),
                    Answer(0x0050_8100, &[Sample(28), Sample(30)]),
                    Answer(0x0075_9450, &[Sample(29)]),
                    Answer(0x00a3_28b0, &[Sample(31)]),
                    Answer(0x0056_c7f0, &[Sample(32)]),
                    Answer(0x0043_b4a0, &[Sample(33)]),
                    Answer(0x00a5_9c60, &[Sample(34)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_0f70, control::inventorymenu_read_global_first() -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0xa8),
                Set32(Global(0x011d_ea3c), At(0)),
                SlotAt(
                    Member(0, 0xa4),
                    128,
                    8,
                    &[
                        Bits(0x2000_0000),
                        Bits(0xc800_0000),
                        Zero,
                        Bits(0xe000_0000),
                        Zero,
                        Zero,
                    ],
                ),
                SlotAt(
                    Member(0, 0xa4),
                    128,
                    0x1c,
                    &[
                        Bits(1),
                        Bits(0xc000_0001),
                        Bits(0x8000_0001),
                        Bits(0xc000_0001),
                        Bits(0x8000_0001),
                        Bits(1),
                    ],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0078_23d0, control::inventory_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero, Sample(2)]),
                Answer(0x0070_2450, &[Zero]),
            ],
            &[
                Arguments(&[Zero, Zero, Sample(2)]),
                Answer(0x0070_2450, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2)]),
                Region(0, 0xbc),
                Answer(0x0070_2450, &[Bits(0x80)]),
                Answer(0x0070_1760, &[Sample(5)]),
                SlotAt(Member(0, 0xb8), 128, 4, &[Bits(1)]),
                Answer(0x0070_0320, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x10), Sample(2)]),
                Region(0, 0xbc),
                Answer(0x0070_2450, &[Bits(0x80)]),
                Answer(0x0070_1760, &[Sample(5)]),
                SlotAt(Member(0, 0xb8), 128, 4, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 4),
                Answer(0x0070_2450, &[Bits(0x80)]),
                Slot(0, 0xc, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_6170, control::levelupmenu_for_each(u32, u32)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_9ff0), Sample(4)),
                Set32(Global(0x011d_9fdc), Sample(8)),
                Slot(2, 0x48c, &[Sample(3)]),
                Answer(0x00a0_11b0, &[Sample(5)]),
                Slot(2, 0x394, &[Sample(6)]),
                Answer(0x00a0_12d0, &[Sample(7)]),
                Answer(0x0078_66e0, &[Sample(9)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0079_4d80, control::special_book_menu_get_total_points_used(Ptr) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 0xa8),
                Set32(Global(0x011d_ea3c), At(1)),
                SlotAt(
                    Member(1, 0xa4),
                    128,
                    0x1c,
                    &[
                        Sample(2),
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                    ],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0079_5390, control::lovetestermenu_set_offset(u32)))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(2, 0xa8),
                Region(4, 0x1d8),
                Region(6, 4),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_a2c8), At(4)),
                Set32(Member(0, 4), At(6)),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Bits(4)]),
                Slot(6, 0xf0, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0079_5580,
        control::lovetestermenu_invoke_offset(u32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Set32(Member(0, 0x24), Bits(u32::MAX)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Region(7, 0x4c),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_a2c8), At(7)),
                Set32(Member(7, 0x48), Zero),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Sample(3)]),
                Answer(0x0045_0f90, &[Sample(5)]),
                Answer(0x004b_71d0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(2)),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Sample(3)]),
                Answer(0x0045_0f90, &[Sample(5)]),
                Answer(0x004b_71d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Region(7, 0x50),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_a2c8), At(7)),
                Set32(Member(7, 0x48), Bits(8)),
                Set32(Member(7, 0x4c), Zero),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Sample(3)]),
                Answer(0x0045_0f90, &[Sample(5), Sample(10)]),
                Answer(0x004b_71d0, &[Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_007c6440() {
    Diff::new(entry!(0x007c_6440, control::special_book_menu_do_gamepad(Ptr, u32, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Zero, Sample(2)]),
                    Answer(0x0070_2450, &[Zero]),
                ],
                &[
                    Arguments(&[Zero, Zero, Sample(2)]),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                    Answer(0x007c_a030, &[Bits(u32::MAX)]),
                ],
                &[
                    Arguments(&[At(0), Bits(3), Sample(2)]),
                    Region(0, 0x5c),
                    Region(7, 0xa8),
                    Set32(Member(0, 0x58), Bits(1)),
                    Set32(Global(0x011d_ea3c), At(7)),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                    Answer(0x007c_a030, &[Bits(0x7fff_ffff)]),
                    Answer(0x0079_4d80, &[Zero]),
                    SlotAt(Member(7, 0xa4), 128, 0x1c, &[Zero]),
                    Slot(0, 0xc, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(3), Sample(2)]),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                    Answer(0x007c_a030, &[Bits(u32::MAX)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(0xa), Sample(2)]),
                    Region(7, 0xa8),
                    Set32(Global(0x011d_ea3c), At(7)),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                    Answer(0x007c_a030, &[Bits(0x7fff_ffff)]),
                    SlotAt(Member(7, 0xa4), 128, 0x1c, &[Bits(0x8000_0002)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(0xa), Sample(2)]),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                    Answer(0x007c_a030, &[Bits(u32::MAX)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xa), Sample(2)]),
                    Region(7, 0xa8),
                    Region(0, 4),
                    Set32(Global(0x011d_ea3c), At(7)),
                    Answer(0x0070_2450, &[Bits(0x80)]),
                    Answer(0x007c_a030, &[Bits(0x7fff_ffff)]),
                    SlotAt(Member(7, 0xa4), 128, 0x1c, &[Bits(2)]),
                    Slot(0, 0xc, &[Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007c_a4d0,
        control::specialbookmenu_set_offset(u32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x18),
            Region(2, 0xa8),
            Region(4, 0x194),
            Region(6, 4),
            Set32(Global(0x011d_ea3c), At(2)),
            Set32(Global(0x011d_aa38), At(4)),
            Set32(Member(0, 4), At(6)),
            SlotAt(Member(2, 0xa4), 128, 0x1c, &[Bits(4)]),
            Slot(6, 0xf0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007c_a700,
        control::specialbookmenu_invoke_offset(u32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Region(7, 0x4c),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_aa38), At(7)),
                Set32(Member(7, 0x48), Zero),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Sample(3)]),
                Answer(0x0045_0f90, &[Sample(5)]),
                Answer(0x004b_71d0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Set32(Global(0x011d_ea3c), At(2)),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Sample(3)]),
                Answer(0x0045_0f90, &[Sample(5)]),
                Answer(0x004b_71d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Region(7, 0x50),
                Set32(Member(0, 0x24), Zero),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_aa38), At(7)),
                Set32(Member(7, 0x48), Bits(8)),
                Set32(Member(7, 0x4c), Zero),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Sample(3)]),
                Answer(0x0045_0f90, &[Sample(5), Sample(10)]),
                Answer(0x004b_71d0, &[Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007c_a7a0,
        control::specialbookmenu_invoke_offset_2(u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Region(4, 0x5c),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_aa38), At(4)),
                Set32(Member(4, 0x48), Zero),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Zero]),
                Answer(0x0079_4d80, &[Sample(5)]),
                Answer(0x0045_0f90, &[Sample(8)]),
                Answer(0x004b_71d0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Region(4, 0x4c),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_aa38), At(4)),
                Set32(Member(4, 0x48), Zero),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Bits(0x4000_0000)]),
                Answer(0x0045_0f90, &[Sample(8)]),
                Answer(0x004b_71d0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_aa38), Zero),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Bits(0xc000_0000)]),
                Answer(0x0045_0f90, &[Sample(8)]),
                Answer(0x004b_71d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Region(4, 0x50),
                Set32(Member(0, 0x24), Zero),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_aa38), At(4)),
                Set32(Member(4, 0x48), Bits(8)),
                Set32(Member(4, 0x4c), Zero),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Bits(0x4000_0000)]),
                Answer(0x0045_0f90, &[Sample(8), Sample(12)]),
                Answer(0x004b_71d0, &[Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007c_e8f0, control::start_menu_waiting_for_control_remap_button_press(Ptr) -> bool)).with_paths(&[&[Arguments(&[Zero]), Answer(0x0070_2450, &[Zero])], &[Arguments(&[At(0)]), Region(0,0x118), Answer(0x0070_2450, &[Bits(1)]), Answer(0x004a_4080, &[Bits(1)]), SlotAt(Member(0,0x114),128,4, &[Sample(3)]), Answer(0x007d_7aa0, &[Sample(4)])], &[Arguments(&[Bits(0x3430_0000)]), Answer(0x0070_2450, &[Bits(1)]), Answer(0x004a_4080, &[Zero])]], false).run().assert_same();
    Diff::new(entry!(
        0x007c_f7e0,
        control::start_menu_do_enter(Ptr, u32, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x1b8),
                Set32(Member(2, 0x28), Zero),
                Set32(Member(0, 0x1b4), Bits(0x2000)),
                Answer(0x0072_42f0, &[Bits(4)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x004b_7210, &[Sample(8)]),
                Answer(0x0073_b020, &[Bits(0x0802_8948)]),
                Answer(0x00a0_1440, &[Bits(0x7f80_0042)]),
                Answer(0x007d_7580, &[Bits(0x80)]),
                Answer(0x007a_1910, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x1b8),
                Set32(Member(0, 0x1b4), Bits(0x2000)),
                Answer(0x0072_42f0, &[Bits(4)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x004b_7210, &[Sample(8)]),
                Answer(0x0073_b020, &[Bits(0x0802_8948)]),
                Answer(0x00a0_1440, &[Bits(0x7f80_0042)]),
                Answer(0x007d_7580, &[Bits(0x80)]),
                Answer(0x007a_1910, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x1b8),
                Set32(Member(2, 0x28), Bits(1)),
                Set32(Member(0, 0x1b4), Bits(0x2000)),
                Answer(0x0072_42f0, &[Bits(4), Bits(4)]),
                SlotAt(Member(0, 0x114), 128, 0, &[Sample(5)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x004b_7210, &[Sample(8)]),
                Answer(0x0073_b020, &[Bits(0x0802_8948)]),
                Answer(0x00a0_1440, &[Bits(0x7f80_0042)]),
                Answer(0x007d_7580, &[Bits(0x80)]),
                Answer(0x007a_1910, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x1b8),
                Set32(Member(2, 0x28), Bits(1)),
                Set32(Member(0, 0x1b4), Bits(0x2000)),
                Answer(0x0072_42f0, &[Zero, Bits(4)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x004b_7210, &[Sample(8)]),
                Answer(0x0073_b020, &[Bits(0x0802_8948)]),
                Answer(0x00a0_1440, &[Bits(0x7f80_0042)]),
                Answer(0x007d_7580, &[Bits(0x80)]),
                Answer(0x007a_1910, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x1b8),
                Set32(Member(2, 0x28), Bits(1)),
                Set32(Member(0, 0x1b4), Bits(0x2000)),
                Answer(0x0072_42f0, &[Zero, Zero]),
                Answer(0x007d_7580, &[Bits(0x80)]),
                Answer(0x007a_1910, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x1b8),
                Set32(Member(2, 0x28), Bits(1)),
                Set32(Member(0, 0x1b4), Bits(0x2000)),
                Answer(0x0072_42f0, &[Zero, Bits(8)]),
                Answer(0x004b_71d0, &[Bits(0x20)]),
                Answer(0x007d_4df0, &[Sample(12)]),
                Answer(0x007d_7580, &[Bits(0x80)]),
                Answer(0x007a_1910, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1), At(2)]),
                Region(2, 0x2c),
                Set32(Member(2, 0x28), Bits(1)),
                Answer(0x0072_42f0, &[Zero, Bits(8)]),
                Answer(0x004b_71d0, &[Bits(0x20)]),
                Answer(0x007d_4df0, &[Sample(12)]),
                Answer(0x007d_7580, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x1b8),
                Set32(Member(2, 0x28), Bits(1)),
                Set32(Member(0, 0x1b4), Bits(0x2000)),
                Answer(0x0072_42f0, &[Zero, Bits(8)]),
                Answer(0x004b_71d0, &[Bits(0x20)]),
                Answer(0x007d_4df0, &[Sample(12)]),
                Answer(0x007d_7580, &[Bits(8)]),
                Answer(0x007a_1910, &[Bits(0x2000)]),
                Answer(0x0070_0320, &[Sample(17)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_35c0, control::startmenu_read_global()))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0xe8),
                    Set32(Global(0x011d_aac0), At(0)),
                    SlotAt(Member(0, 0xe4), 128, 0x1c, &[Sample(1)]),
                    Answer(0x0040_3df0, &[Sample(2)]),
                    Answer(0x00a0_1350, &[Sample(4)]),
                    Answer(0x0075_f6f0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_62e0,
        control::startmenu_invoke_save_load_list_set_enabled(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Answer(0x007d_8810, &[Sample(1)]),
                SlotAt(Member(0, 0x174), 128, 4, &[Sample(2)]),
                Answer(0x007d_8d80, &[Sample(3)]),
                Answer(0x0070_0320, &[Sample(5)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0075_f6f0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x178),
                Answer(0x007d_8810, &[Sample(1)]),
                SlotAt(Member(0, 0x174), 128, 4, &[Sample(2)]),
                Answer(0x007d_8d80, &[Sample(3)]),
                Answer(0x0070_0320, &[Sample(5)]),
                Answer(0x004b_71d0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_3750,
        control::surgerymenu_invoke_fixed_string_construct(Ptr)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Set32(Global(0x011d_ae5c), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(3, 4),
                Region(0, 0xb0),
                Region(4, 4),
                Set32(Global(0x011d_ae5c), At(1)),
                Set32(Global(0x0101_6410), Sample(7)),
                Set32(Global(0x0101_7b70), Sample(11)),
                Set32(Global(0x0101_7b74), Sample(12)),
                Answer(0x0043_8170, &[Sample(2)]),
                Slot(1, 0x9c, &[At(3)]),
                Slot(3, 0x100, &[At(4)]),
                Answer(0x0043_81b0, &[Sample(5)]),
                Answer(0x004b_3ab0, &[Sample(8)]),
                Slot(4, 0x114, &[Sample(9)]),
                Answer(0x0082_5c00, &[Sample(10)]),
                Answer(0x0043_d410, &[Sample(13)]),
                Answer(0x00a5_9c60, &[Sample(14)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_4fe0,
        control::surgerymenu_invoke_fixed_string_construct_2(f32, f32, f32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Set32(Global(0x011d_ae5c), Zero),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(4, 4),
                Region(6, 4),
                Region(8, 4),
                Region(3, 4),
                Region(14, 4),
                Set32(Global(0x011d_ae5c), At(3)),
                Answer(0x0040_3e20, &[At(4), At(6), At(8), At(14)]),
                Answer(0x0043_8170, &[Sample(10), Sample(16)]),
                Slot(3, 0x9c, &[Sample(11), Sample(17)]),
                Answer(0x004b_c1f0, &[Sample(12)]),
                Answer(0x0043_81b0, &[Sample(13), Sample(19)]),
                Answer(0x0044_0490, &[Sample(18)]),
                Answer(0x0043_d410, &[Sample(20)]),
                Answer(0x00a5_9c60, &[Sample(21)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_5170,
        control::surgery_menu_shutdown_3d_elements()
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[]),
            Region(0, 4),
            Region(3, 4),
            Set32(Global(0x011d_ade8), Sample(1)),
            Set32(Global(0x011d_ae5c), Sample(4)),
            Set32(Global(0x011d_ea3c), Sample(10)),
            Answer(0x0045_0b80, &[At(0), At(3), Sample(6), Sample(8)]),
            Slot(0, 0xe8, &[Sample(2)]),
            Slot(3, 0xe8, &[Sample(5)]),
            Answer(0x00b5_d180, &[Sample(7), Sample(9)]),
            Answer(0x0095_0c20, &[Sample(11)]),
            Answer(0x005d_9660, &[Sample(12)]),
            Answer(0x00a5_b230, &[Sample(13)]),
            Answer(0x00a5_a040, &[Sample(14)]),
            Answer(0x0066_b0d0, &[Sample(15), Sample(16), Sample(17)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_f740,
        control::forenderedterminal_invoke_menu_light(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(7, 4),
                Answer(0x0068_38b0, &[Bits(1), Sample(2), Sample(5)]),
                Answer(0x0045_0f90, &[Sample(3)]),
                Answer(0x0043_d410, &[Sample(4)]),
                Answer(0x00a5_9c60, &[Sample(6)]),
                Answer(0x0045_0b80, &[At(7)]),
                Answer(0x0055_85e0, &[Sample(8)]),
                Slot(7, 0xe8, &[Sample(9)]),
                Answer(0x007f_b0b0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(7, 4),
                Answer(0x0068_38b0, &[Zero]),
                Answer(0x0045_0b80, &[At(7)]),
                Answer(0x0055_85e0, &[Sample(8)]),
                Slot(7, 0xe8, &[Sample(9)]),
                Answer(0x007f_b0b0, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00726df0() {
    Diff::new(entry!(0x0072_6df0, control::recipe_menu_recipe_menu(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x101),
                Set32(Global(0x011d_8e98), Sample(7)),
                Set32(Global(0x011d_8e9c), Sample(9)),
                Set32(Global(0x011d_8ea0), Sample(11)),
                Set32(Global(0x011d_8e94), Sample(12)),
                Set32(Global(0x011d_8ea8), Sample(14)),
                Answer(0x00a1_c4a0, &[Sample(1)]),
                Answer(0x0072_99a0, &[Sample(3)]),
                Answer(0x0072_a7c0, &[Sample(4)]),
                Answer(0x0072_b210, &[Sample(5)]),
                Answer(0x00a0_1860, &[Sample(6), Sample(8), Sample(10)]),
                Answer(0x0072_6f10, &[Sample(15)]),
                Answer(0x0084_54f0, &[Sample(16)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_77f0, control::computers_menu_computers_menu(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xfc),
                Answer(0x00a1_c4a0, &[Sample(1)]),
                Answer(0x0075_9f90, &[Sample(3)]),
                Answer(0x0096_a2d0, &[Sample(4)]),
                Answer(0x0040_37b0, &[Sample(5)]),
                Answer(0x00ec_782f, &[Sample(6)]),
                Answer(0x0040_3d30, &[Sample(7)]),
                Answer(0x0075_96d0, &[Sample(8)]),
                Answer(0x00ad_9060, &[Sample(14)]),
                Answer(0x00ae_5680, &[Sample(15), Sample(18), Sample(21)]),
                Answer(0x0041_8900, &[Sample(16), Sample(19), Sample(22)]),
                Answer(0x0048_3710, &[Sample(17), Sample(20), Sample(23)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_fa00, control::inventory_menu_inventory_menu(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xb8),
                Set32(Global(0x011d_9eb4), Sample(6)),
                Set32(Global(0x011d_9eb0), Sample(8)),
                Set32(Global(0x011d_9eac), Sample(10)),
                Set32(Global(0x011d_9eb8), Sample(12)),
                Set32(Global(0x011d_9ebc), Sample(14)),
                Answer(0x00a1_c4a0, &[Sample(1)]),
                Answer(0x0073_0810, &[Sample(3)]),
                Answer(0x0096_a2d0, &[Sample(4)]),
                Answer(
                    0x00a0_1860,
                    &[Sample(5), Sample(7), Sample(9), Sample(11), Sample(13)],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_6780, control::menu_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_af6c), Sample(6)),
                Set32(Global(0x011d_af60), Sample(8)),
                Set32(Global(0x011d_af58), Sample(10)),
                Set32(Global(0x011d_af64), Sample(12)),
                Set32(Global(0x011d_af68), Sample(14)),
                Set32(Global(0x011d_af78), Sample(16)),
                Set32(Global(0x011d_af5c), Sample(18)),
                Set32(Global(0x011d_af70), Sample(20)),
                Answer(0x00a1_c4a0, &[Sample(1)]),
                Answer(0x0078_6bb0, &[Sample(3)]),
                Answer(0x0096_a2d0, &[Sample(4)]),
                Answer(
                    0x00a0_0940,
                    &[
                        Sample(5),
                        Sample(7),
                        Sample(9),
                        Sample(11),
                        Sample(13),
                        Sample(15),
                        Sample(17),
                        Sample(19),
                    ],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_7880,
        control::update_offset(Ptr, f32, f32, f32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x4c),
            Answer(0x0082_5c00, &[Sample(9)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_b100,
        control::forenderedmenu_update_b_distort_active(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xa0),
            Answer(0x0082_5c00, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_b250,
        control::forenderedmenu_update_b_vert_hold_active(Ptr, f32, f32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x74),
            Set32(Global(0x0101_6978), Sample(5)),
            Set32(Global(0x0101_697c), Sample(6)),
            Answer(0x0082_5c00, &[Sample(8)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_b2b0,
        control::forenderedmenu_update_b_shudder_active(Ptr, f32, f32, f32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x8c),
            Answer(0x0082_5c00, &[Sample(8)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_b530,
        control::forenderedmenu_update_float_function(Ptr, f32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(2, 4),
            Region(5, 4),
            Region(0, 0x94),
            Region(8, 4),
            Answer(0x0040_3e20, &[At(2), At(5), At(8)]),
            Answer(0x00c5_d320, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_ecc0, control::update_time(Ptr)))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x164),
                Answer(0x0082_5c00, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}
