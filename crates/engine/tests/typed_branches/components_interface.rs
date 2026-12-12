use super::*;
use engine_typed::interface::{components, INTERFACE};

#[test]
fn conditions_from_00700110() {
    Diff::new(entry!(
        0x0070_0110,
        components::animating_text_force_finish(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0070_00b0, &[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2a),
                Set8(Member(0, 0x29), Bits(1)),
                Answer(0x0070_00b0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2a),
                Set8(Member(0, 0x29), Zero),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0), Bits(0x8000_0000)),
                Set32(Member(0, 0x24), Bits(1)),
                Answer(0x0070_00b0, &[Bits(0x80)]),
                Answer(0x0070_00d0, &[Zero]),
                Answer(0x00a0_a270, &[Sample(5)]),
                Answer(0x0044_a670, &[Sample(10)]),
                Answer(0x0040_1460, &[Sample(11)]),
                Answer(0x00a0_a300, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2a),
                Set8(Member(0, 0x29), Zero),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0), Bits(0x8000_0000)),
                Set32(Member(0, 0x24), Bits(1)),
                Answer(0x0070_00b0, &[Bits(0x80)]),
                Answer(0x0044_a670, &[Sample(10)]),
                Answer(0x0040_1460, &[Sample(11)]),
                Answer(0x00a0_a300, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2a),
                Set8(Member(0, 0x29), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(0, 0), Zero),
                Set32(Member(0, 0x24), Bits(1)),
                Answer(0x0070_00b0, &[Bits(0x80)]),
                Answer(0x0070_00d0, &[Bits(0x80)]),
                Answer(0x00a0_a270, &[Sample(8)]),
                Answer(0x0044_a670, &[Sample(10)]),
                Answer(0x0040_1460, &[Sample(11)]),
                Answer(0x00a0_a300, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2a),
                Set8(Member(0, 0x29), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Set32(Member(0, 8), Zero),
                Answer(0x0070_00b0, &[Bits(0x80)]),
                Answer(0x0070_00d0, &[Bits(0x80)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_5e00,
        components::interfacemanager_invoke_string_list_set_limit(Ptr, i32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Bits(0x8000_0001)]),
                Region(0, 0xa0),
                Answer(0x0045_ce80, &[Sample(3), Sample(4)]),
                Answer(0x0071_77c0, &[Sample(6)]),
                Answer(0x00a0_12d0, &[Sample(7), Sample(9), Sample(11), Sample(13)]),
                Answer(0x0071_7820, &[Sample(8)]),
                Answer(0x0071_5d40, &[Sample(10)]),
                Answer(0x0071_5da0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0001), Bits(0x8000_0001)]),
                Region(0, 0xa0),
                Answer(0x0071_77c0, &[Sample(6)]),
                Answer(0x00a0_12d0, &[Sample(7), Sample(9), Sample(11), Sample(13)]),
                Answer(0x0071_7820, &[Sample(8)]),
                Answer(0x0071_5d40, &[Sample(10)]),
                Answer(0x0071_5da0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 0xa0),
                Answer(0x0045_ce80, &[Sample(3), Sample(4)]),
                Answer(0x0071_77c0, &[Sample(6)]),
                Answer(0x00a0_12d0, &[Sample(7), Sample(9), Sample(11), Sample(13)]),
                Answer(0x0071_7820, &[Sample(8)]),
                Answer(0x0071_5d40, &[Sample(10)]),
                Answer(0x0071_5da0, &[Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_4950, components::list_box_actor_value_is_selected(Ptr, u32) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(Global(0x011d_92a8), Zero),
                    Set32(Global(0x011d_92a4), Sample(4)),
                    Answer(0x00a0_0940, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(Global(0x011d_92a8), Bits(1)),
                    Set32(Global(0x011d_92a4), Zero),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Set32(Global(0x011d_92a8), Zero),
                    Set32(Global(0x011d_92a4), Sample(4)),
                    Answer(0x00a0_0940, &[Bits(0x800)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Set32(Global(0x011d_92a8), Zero),
                    Set32(Global(0x011d_92a4), Sample(4)),
                    Answer(0x00a0_0940, &[Bits(1)]),
                    Answer(0x00a0_1230, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_7ea0, components::computers_menu_close()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_9334), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_9334), At(0)),
                    Set32(Global(0x0101_6264), Sample(2)),
                    Answer(0x007f_fe40, &[Sample(1)]),
                    Answer(0x00a0_12d0, &[Sample(4)]),
                    Answer(0x004b_7210, &[Sample(5), Sample(7), Sample(11)]),
                    Answer(0x0070_7af0, &[Bits(1), Sample(8), Sample(12)]),
                    Answer(0x0063_d040, &[Zero]),
                    Answer(0x0056_c7f0, &[Zero]),
                    Answer(0x00ec_43fb, &[Sample(13)]),
                    Answer(0x007f_faf0, &[Sample(14)]),
                    Answer(0x0070_0320, &[Sample(15)]),
                    Answer(0x00a1_d910, &[Sample(16)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_9334), At(0)),
                    Set32(Global(0x0101_6264), Sample(2)),
                    Answer(0x007f_fe40, &[Sample(1)]),
                    Answer(0x00a0_12d0, &[Sample(4)]),
                    Answer(0x004b_7210, &[Sample(5)]),
                    Answer(0x0070_7af0, &[Zero]),
                    Answer(0x0070_0320, &[Sample(15)]),
                    Answer(0x00a1_d910, &[Sample(16)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_9334), At(0)),
                    Set32(Global(0x0101_6264), Sample(2)),
                    Answer(0x007f_fe40, &[Sample(1)]),
                    Answer(0x00a0_12d0, &[Sample(4)]),
                    Answer(0x004b_7210, &[Sample(5), Sample(7)]),
                    Answer(0x0070_7af0, &[Bits(0x8000_0000), Sample(8)]),
                    Answer(0x0063_d040, &[Zero]),
                    Answer(0x0056_c7f0, &[Bits(8)]),
                    Answer(0x0070_0320, &[Sample(15)]),
                    Answer(0x00a1_d910, &[Sample(16)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0075_9470,
        components::computersmenu_invoke_note_name_object(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xec),
                Answer(0x0075_9f50, &[Sample(3)]),
                Answer(
                    0x0070_0320,
                    &[
                        Sample(5),
                        Sample(7),
                        Sample(8),
                        Sample(10),
                        Sample(14),
                        Sample(16),
                    ],
                ),
                Answer(0x0075_9540, &[Bits(1)]),
                Answer(0x005e_9160, &[Sample(17)]),
                Answer(0x0040_8da0, &[Sample(18)]),
                Answer(0x00a0_1350, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xec),
                Answer(0x0075_9f50, &[Sample(3)]),
                Answer(0x0070_0320, &[Sample(5), Sample(7), Sample(8), Sample(10)]),
                Answer(0x0075_9540, &[Zero]),
                Answer(0x005e_9160, &[Sample(17)]),
                Answer(0x0040_8da0, &[Sample(18)]),
                Answer(0x00a0_1350, &[Sample(19)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0075_96a0,
        components::computersmenu_invoke_enabled_text(u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1), Sample(1)]),
                Answer(0x00a0_0940, &[Sample(2)]),
                Answer(0x0070_0320, &[Sample(3)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0075_a610, components::list_box_terminal_menu_item_highlight(Ptr, u32) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero]), Answer(0x0075_ab20, &[Zero])],
            &[
                Arguments(&[Zero, Bits(0x8000_0000)]),
                Answer(0x0075_ab20, &[Bits(0x80)]),
                Answer(0x0072_42f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Answer(0x0075_ab20, &[Bits(0x80)]),
                Answer(0x0075_abd0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x14),
                Answer(0x0075_ab20, &[Bits(0x80)]),
                Answer(0x0072_42f0, &[Bits(0x80)]),
                Answer(0x00a0_0940, &[Sample(4)]),
                Answer(0x00a0_1230, &[Bits(1)]),
                Answer(0x0075_abd0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_ab20, components::list_box_terminal_menu_item_is_enabled(Ptr) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Global(0x011d_93dc), Zero),
                    Set32(Global(0x011d_93d8), Sample(3)),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x00a0_0940, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Global(0x011d_93dc), Bits(1)),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Global(0x011d_93dc), Zero),
                    Set32(Global(0x011d_93d8), Sample(3)),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x00a0_0940, &[Sample(2)]),
                    Answer(0x00a0_1230, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_cfc0, components::container_menu_first_pass_filter_func(u32) -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Bits(1)]), Set32(Global(0x011d_93f8), Zero)],
                &[
                    Arguments(&[Zero]),
                    Region(1, 0x84),
                    Set32(Global(0x011d_93f8), At(1)),
                    Set32(Member(1, 0x80), Bits(4)),
                    Set32(Global(0x011d_ea3c), Sample(4)),
                    Answer(0x008a_1710, &[Sample(5)]),
                    Answer(0x0047_4a40, &[Sample(6)]),
                    Answer(0x0058_ff60, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x84),
                    Set32(Global(0x011d_93f8), At(1)),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(1, 0x80), Bits(4)),
                    Set32(Global(0x011d_ea3c), Sample(4)),
                    Answer(0x008a_1710, &[Sample(5)]),
                    Answer(0x0047_4a40, &[Sample(6)]),
                    Answer(0x0058_ff60, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x84),
                    Set32(Global(0x011d_93f8), At(1)),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(1, 0x80), Bits(0x804)),
                    Answer(0x0048_0db0, &[Zero]),
                    Answer(0x00ec_43fb, &[Zero]),
                    Answer(0x0040_1170, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x84),
                    Set32(Global(0x011d_93f8), At(1)),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(1, 0x80), Bits(0x804)),
                    Answer(0x0048_0db0, &[Zero]),
                    Answer(0x00ec_43fb, &[Zero]),
                    Answer(0x0040_1170, &[Bits(0x28), Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x84),
                    Set32(Global(0x011d_93f8), At(1)),
                    Set32(Member(0, 8), Zero),
                    Set32(Member(1, 0x80), Bits(0x804)),
                    Answer(0x0048_0db0, &[Zero]),
                    Answer(0x00ec_43fb, &[Zero]),
                    Answer(0x0040_1170, &[Bits(0x28), Bits(0x29)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x84),
                    Set32(Global(0x011d_93f8), At(1)),
                    Set32(Member(0, 8), Bits(0x1000_0000)),
                    Set32(Member(1, 0x80), Bits(0x804)),
                    Answer(0x0048_0db0, &[Zero]),
                    Answer(0x00ec_43fb, &[Zero]),
                    Answer(0x0040_1170, &[Bits(0x28), Bits(0x29)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x84),
                    Set32(Global(0x011d_93f8), At(1)),
                    Set32(Member(0, 8), Bits(1)),
                    Set32(Member(1, 0x80), Bits(0x804)),
                    Answer(0x0048_0db0, &[Bits(0x1000_0000)]),
                    Answer(0x00ec_43fb, &[Zero]),
                    Answer(0x0040_1170, &[Bits(0x28), Bits(0x29)]),
                    Answer(0x0048_0d90, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x84),
                    Set32(Global(0x011d_93f8), At(1)),
                    Set32(Member(0, 8), Bits(0x4000_0000)),
                    Set32(Member(1, 0x80), Bits(0x804)),
                    Answer(0x0048_0db0, &[Bits(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x28), Bits(0x29)]),
                    Answer(0x0048_0d90, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x84),
                    Set32(Global(0x011d_93f8), At(1)),
                    Set32(Member(0, 8), Bits(1)),
                    Set32(Member(1, 0x80), Bits(0x804)),
                    Answer(0x0048_0db0, &[Zero]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x28), Bits(0x39)]),
                    Answer(0x0048_cee0, &[Bits(1)]),
                    Answer(0x0047_bcf0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x84),
                    Set32(Global(0x011d_93f8), At(1)),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Set32(Member(1, 0x80), Bits(0x804)),
                    Answer(0x0048_0db0, &[Bits(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x29), Bits(0x39)]),
                    Answer(0x0048_0d90, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x84),
                    Set32(Global(0x011d_93f8), At(1)),
                    Set32(Member(0, 8), Bits(1)),
                    Set32(Member(1, 0x80), Bits(0x804)),
                    Answer(0x0048_0db0, &[Bits(1)]),
                    Answer(0x00ec_43fb, &[Bits(1)]),
                    Answer(0x0040_1170, &[Bits(0x29), Bits(0x29)]),
                    Answer(0x0048_0d90, &[Bits(1)]),
                    Answer(0x0048_cee0, &[Bits(1)]),
                    Answer(0x004c_94d0, &[Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0076_a540,
        components::hacking_menu_transition_to_computers_menu(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x198),
                Set32(Member(0, 0x194), Zero),
                Answer(0x0070_0320, &[Sample(2)]),
                Answer(0x00a1_d910, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x19c),
                Set32(Member(0, 0x194), Bits(1)),
                Answer(0x0070_0320, &[Sample(2)]),
                Answer(0x00a1_d910, &[Sample(3)]),
                Answer(0x0075_7b70, &[Sample(6)]),
                Answer(0x00a0_3c90, &[Sample(7)]),
                Answer(0x0086_7a20, &[Sample(8)]),
                Answer(0x00a0_4200, &[Sample(9)]),
                Answer(0x0070_7ad0, &[Sample(10)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x005b_5e40, &[Sample(12)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0098_4f60, &[Sample(15)]),
                Answer(0x0056_c7f0, &[Sample(16)]),
                Answer(0x0070_5fc0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x19c),
                Set32(Member(0, 0x194), Bits(1)),
                Answer(0x0070_0320, &[Sample(2)]),
                Answer(0x00a1_d910, &[Sample(3)]),
                Answer(0x0075_7b70, &[Sample(6)]),
                Answer(0x00a0_3c90, &[Sample(7)]),
                Answer(0x0086_7a20, &[Sample(8)]),
                Answer(0x00a0_4200, &[Sample(9)]),
                Answer(0x0070_7ad0, &[Sample(10)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0098_4f60, &[Sample(15)]),
                Answer(0x0056_c7f0, &[Sample(16)]),
                Answer(0x0070_5fc0, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x19c),
                Set32(Member(0, 0x194), Bits(1)),
                Answer(0x0070_0320, &[Sample(2)]),
                Answer(0x00a1_d910, &[Sample(3)]),
                Answer(0x0075_7b70, &[Sample(6)]),
                Answer(0x00a0_3c90, &[Sample(7)]),
                Answer(0x0086_7a20, &[Sample(8)]),
                Answer(0x00a0_4200, &[Sample(9)]),
                Answer(0x0070_7ad0, &[Sample(10)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x005b_5e40, &[Sample(12)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0070_5fe0, &[Sample(14)]),
                Answer(0x0098_4f60, &[Sample(15)]),
                Answer(0x0056_c7f0, &[Sample(16)]),
                Answer(0x0070_5fc0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0077_5670,
        components::hud_main_menu_hide_subtitle(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(2, 0x9c),
                Region(0, 0x1ac),
                Set32(Global(0x011d_96c0), At(2)),
                Answer(0x0070_2680, &[Zero]),
                Answer(0x00a0_1350, &[Sample(4)]),
                Answer(0x0070_0320, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(2, 0x9c),
                Region(0, 0x1ac),
                Set32(Global(0x011d_96c0), At(2)),
                Answer(0x0070_2680, &[Bits(1)]),
                Answer(0x0070_0320, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0077_f3c0,
        components::hud_main_menu_set_gun_scope_visible(u8)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Set32(Global(0x011d_96c0), Zero)],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_96c0), Bits(0x8000_0000)),
                Set32(Global(0x011d_9770), Bits(1)),
                Answer(0x0045_bc00, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_96c0), Bits(0x8000_0000)),
                Set32(Global(0x011d_9770), Zero),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x1fd),
                Set32(Global(0x011d_96c0), At(1)),
                Set32(Global(0x011d_9770), Bits(0x8000_0000)),
                Answer(0x0045_bc00, &[Bits(0x2000_0000)]),
                Answer(0x0045_0f90, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_51d0, components::level_up_menu_close()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_9fdc), Zero),
                    Answer(0x0077_da30, &[Sample(0)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 8),
                    Set32(Global(0x011d_9fdc), At(1)),
                    Set32(Global(0x011d_ea3c), Sample(2)),
                    Answer(0x0077_da30, &[Sample(0)]),
                    Answer(0x0046_4e10, &[Sample(3), Sample(6)]),
                    Answer(0x008d_5270, &[Sample(4)]),
                    Answer(0x0073_14c0, &[Sample(5)]),
                    Answer(0x008d_51f0, &[Bits(1)]),
                    Answer(0x008c_3c40, &[Sample(8)]),
                    Answer(0x007d_f4e0, &[Sample(9)]),
                    Answer(0x007d_f5d0, &[Sample(10)]),
                    Answer(0x0070_0320, &[Sample(12)]),
                    Answer(0x00a1_d910, &[Sample(13)]),
                ],
                &[
                    Arguments(&[]),
                    Region(1, 8),
                    Set32(Global(0x011d_9fdc), At(1)),
                    Set32(Global(0x011d_ea3c), Sample(2)),
                    Answer(0x0077_da30, &[Sample(0)]),
                    Answer(0x0046_4e10, &[Sample(3), Sample(6)]),
                    Answer(0x008d_5270, &[Sample(4)]),
                    Answer(0x0073_14c0, &[Sample(5)]),
                    Answer(0x008d_51f0, &[Zero]),
                    Answer(0x007d_f4e0, &[Sample(9)]),
                    Answer(0x007d_f5d0, &[Sample(10)]),
                    Answer(0x0070_0320, &[Sample(12)]),
                    Answer(0x00a1_d910, &[Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0078_6200,
        components::level_up_menu_reset_perks_func(u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_9fe0), Sample(2)),
                Answer(0x00a0_1230, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_9fe0), Sample(2)),
                Set32(Global(0x011d_9fdc), Sample(5)),
                Answer(0x00a0_1230, &[Bits(1)]),
                Answer(0x0070_0320, &[Sample(4)]),
                Answer(0x0078_67a0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_69e0, components::levelupmenu_query_flag_test(Ptr, i32) -> u8))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0040_3e60, &[Zero]),
                    Answer(0x0040_6d70, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(u32::MAX)]),
                    Answer(0x0040_3e60, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0040_3e60, &[Bits(1)]),
                    Answer(0x0040_6d70, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0040_3e60, &[Bits(1)]),
                    Answer(0x0040_6d70, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0078_aec0,
        components::loadingmenu_invoke_skip_test(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Set32(Global(0x011d_df38), Zero),
                Set32(Global(0x011d_a16c), Sample(5)),
                Set32(Global(0x011d_a170), Sample(7)),
                Set32(Global(0x011d_a168), Zero),
                Answer(0x0078_d670, &[Sample(3)]),
                Answer(0x00a0_12d0, &[Sample(6)]),
                Answer(0x0071_5c60, &[Sample(8)]),
                Answer(0x0040_3df0, &[Sample(11), Sample(14), Sample(17)]),
                Answer(0x00a0_1350, &[Sample(13), Sample(16), Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Set32(Global(0x011d_df38), Bits(0x8000_0000)),
                Set32(Global(0x011d_a16c), Sample(5)),
                Set32(Global(0x011d_a170), Sample(7)),
                Set32(Global(0x011d_a168), Zero),
                Answer(0x0042_ce10, &[Bits(1)]),
                Answer(0x00a0_12d0, &[Sample(6)]),
                Answer(0x0071_5c60, &[Sample(8)]),
                Answer(0x0040_3df0, &[Sample(11), Sample(14), Sample(17)]),
                Answer(0x00a0_1350, &[Sample(13), Sample(16), Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x68),
                Set32(Global(0x011d_df38), Bits(0x8000_0000)),
                Set32(Global(0x011d_a16c), Sample(5)),
                Set32(Global(0x011d_a170), Sample(7)),
                Set32(Global(0x011d_a168), Bits(0x8000_0000)),
                Answer(0x0042_ce10, &[Bits(1)]),
                Answer(0x00a0_12d0, &[Sample(6)]),
                Answer(0x0071_5c60, &[Sample(8)]),
                Answer(0x005e_c330, &[Sample(10)]),
                Answer(0x00a0_1350, &[Sample(13), Sample(16), Sample(19)]),
                Answer(0x0040_3df0, &[Sample(14), Sample(17)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_007a8df0() {
    Diff::new(entry!(0x007a_8df0, components::message_menu_close()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_a4f0), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_a4f0), At(0)),
                    Answer(0x0070_0320, &[Sample(2)]),
                    Answer(0x0070_7ad0, &[Zero]),
                    Answer(0x00a1_d910, &[Sample(5)]),
                    Answer(0x0070_50d0, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_a4f0), At(0)),
                    Answer(0x0070_0320, &[Sample(2)]),
                    Answer(0x0070_7ad0, &[Bits(1)]),
                    Answer(0x00a1_d9e0, &[Sample(4)]),
                    Answer(0x0070_50d0, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_a4f0), At(0)),
                    Answer(0x0070_0320, &[Sample(2)]),
                    Answer(0x0070_7ad0, &[Zero]),
                    Answer(0x00a1_d910, &[Sample(5)]),
                    Answer(0x0070_50d0, &[Bits(1)]),
                    Answer(0x004a_4040, &[Zero]),
                    Answer(0x0070_5110, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_92a0, components::messagemenu_read_global_entry_list() -> Ptr))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(2, 0x14),
                    Set32(Global(0x011d_a544), Bits(5)),
                    Set32(Global(0x011d_a4f4), Bits(4)),
                    Set32(Global(0x011d_a540), At(2)),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_a544), Bits(0x8000_0004)),
                    Set32(Global(0x011d_a4f4), Bits(0x8000_0004)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_b0a0, components::messagemenu_query_std_string_inside(u32, u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Zero, Bits(0xfff7_ffdf), Bits(0xfff0_0000), Sample(3), Bits(0xfff4_0001)]), Answer(0x0044_ab90, &[Bits(0x10)]), Answer(0x0044_a970, &[Sample(6)]), Answer(0x007a_b250, &[Sample(7)])], &[Arguments(&[At(0), Bits(0x45b0_9b02), Bits(0xfbf8_0000), Sample(3), Bits(0x3b94_0001)]), Region(0,0x1c), Set32(Member(0,0x14),Bits(0x00a0_9b02)), Set32(Global(0x0101_73f0),Bits(0x8150_0000)), Answer(0x0044_ab90, &[Zero]), Answer(0x00ec_30e8, &[Sample(9)]), Answer(0x0044_a970, &[Sample(13), Sample(14), Sample(20)]), Answer(0x0044_d580, &[Sample(15)]), Answer(0x0044_a8d0, &[Bits(1)]), Answer(0x0044_ccd0, &[Sample(21)]), Answer(0x0044_a880, &[Sample(22)])], &[Arguments(&[At(0), Bits(0x45b0_9b02), Bits(0xfbf8_0000), Sample(3), Bits(0x3394_0001)]), Region(0,0x1c), Set32(Member(0,0x14),Bits(0x80a0_9b02)), Set32(Global(0x0101_73f0),Bits(0x8150_0000)), Answer(0x0044_ab90, &[Zero]), Answer(0x0044_a970, &[Sample(13), Sample(14), Sample(20)]), Answer(0x0044_d580, &[Sample(15)]), Answer(0x0044_a8d0, &[Bits(1)]), Answer(0x0044_ccd0, &[Sample(21)]), Answer(0x0044_a880, &[Sample(22)])], &[Arguments(&[At(0), Bits(0x41a0_9b02), Bits(0x3af0_0000), Sample(3), Bits(0x3394_0001)]), Region(0,0x1c), Set32(Member(0,0x14),Bits(0x8000_9b02)), Set32(Global(0x0101_73f0),Bits(0x8150_0000)), Answer(0x0044_ab90, &[Zero]), Answer(0x0044_a970, &[Sample(13), Sample(14), Sample(20)]), Answer(0x0044_d580, &[Sample(15)]), Answer(0x0044_a8d0, &[Bits(1)]), Answer(0x0044_ccd0, &[Sample(21)]), Answer(0x0044_a880, &[Sample(22)])], &[Arguments(&[At(0), Bits(0x41a0_9b02), Bits(0x3af0_0000), Sample(3), Bits(0x1b94_0001)]), Region(0,0x1c), Set32(Member(0,0x14),Bits(0x8000_9b02)), Set32(Global(0x0101_73f0),Bits(0x2150_0000)), Answer(0x0044_ab90, &[Zero]), Answer(0x00ec_30b0, &[Sample(11)]), Answer(0x0044_a970, &[Sample(13), Sample(14), Sample(20)]), Answer(0x0044_d580, &[Sample(15)]), Answer(0x0044_a8d0, &[Bits(1)]), Answer(0x0044_ccd0, &[Sample(21)]), Answer(0x0044_a880, &[Sample(22)])], &[Arguments(&[At(0), Bits(0x41a0_9b02), Bits(0x3af0_0000), Sample(3), Bits(0x9b94_0001)]), Region(0,0x1c), Set32(Member(0,0x14),Bits(0x8000_9b02)), Set32(Global(0x0101_73f0),Bits(0xa150_0000)), Answer(0x0044_ab90, &[Zero]), Answer(0x00ec_30b0, &[Sample(11)]), Answer(0x0044_a8d0, &[Bits(1)]), Answer(0x0044_a970, &[Sample(17), Sample(18), Sample(20)]), Answer(0x0044_d580, &[Sample(19)]), Answer(0x0044_ccd0, &[Sample(21)]), Answer(0x0044_a880, &[Sample(22)])], &[Arguments(&[At(0), Bits(0x51a8_9b02), Bits(0x2000_0000), Sample(3), Zero]), Region(0,0x1c), Set32(Member(0,0x14),Bits(0x8000_9b02)), Set32(Global(0x0101_73f0),Bits(0x45d0_be85)), Answer(0x0044_ab90, &[Zero]), Answer(0x00ec_30b0, &[Sample(11)]), Answer(0x0044_a970, &[Sample(13), Sample(14)]), Answer(0x0044_d580, &[Sample(15)]), Answer(0x0044_a8d0, &[Zero])], &[Arguments(&[At(0), Bits(0xb1a8_9b02), Zero, Sample(3), Zero]), Region(0,0x18), Set32(Member(0,0x14),Bits(0xe000_9b02)), Set32(Global(0x0101_73f0),Bits(0x45d0_be85)), Answer(0x0044_ab90, &[Zero]), Answer(0x00ec_30b0, &[Sample(11)])]], false).run().assert_same();
    Diff::new(entry!(
        0x007a_e1b0,
        components::race_sex_menu_do_down_click(Ptr, i32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x69), At(2)]),
                Region(0, 0xc8),
                Region(2, 0x2c),
                Answer(0x007d_cc00, &[Bits(4)]),
                Answer(0x007b_41c0, &[Sample(7)]),
                Answer(0x007b_3740, &[Sample(9)]),
                Answer(0x004b_7210, &[Sample(11)]),
                Answer(0x0076_97f0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(0x3432_0000)]),
                Region(0, 0xbc),
                Answer(0x004b_7210, &[Sample(11)]),
                Answer(0x0076_97f0, &[Sample(12)]),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x8000_0001),
                Bits(0x3432_0000),
            ])],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007b_4180,
        components::racesexmenu_invoke_in_order(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x00a0_0940, &[Sample(2)]),
                Answer(0x00a0_12d0, &[Sample(3)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007b_51f0, components::race_sex_menu_randomize()))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_a634), Zero)],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_a634), Bits(2)),
                    Answer(0x0070_3fa0, &[Bits(0x80)]),
                    Answer(0x007a_dc30, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0xdc),
                    Set32(Global(0x011d_a634), At(0)),
                    Answer(0x0070_3fa0, &[Bits(1)]),
                    Answer(0x0060_1830, &[Sample(4)]),
                    Answer(0x007a_dc60, &[Sample(5), Sample(10), Sample(11)]),
                    Answer(0x007b_18f0, &[Sample(6), Sample(7)]),
                    Answer(0x007b_1e70, &[Sample(8)]),
                    Answer(0x007b_25a0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007c_2420,
        components::slotmachinemenu_initialize_globals()
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[]), Set32(Global(0x011d_a9a4), Zero)],
            &[
                Arguments(&[]),
                Region(0, 0x2c),
                Region(3, 0x2c),
                Set32(Global(0x011d_a9a4), At(0)),
                Set32(Global(0x0102_3cd8), Sample(2)),
                Answer(0x004b_7210, &[At(3)]),
                Answer(0x00a0_12d0, &[Sample(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007c_abb0,
        components::specialbookmenu_invoke_in_order(u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x55),
                Set32(Global(0x011d_aa38), At(1)),
                Set8(Member(1, 0x54), Zero),
            ],
            &[Arguments(&[Sample(0)]), Set32(Global(0x011d_aa38), Zero)],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x55),
                Set32(Global(0x011d_aa38), At(1)),
                Set8(Member(1, 0x54), Bits(1)),
                Answer(0x007c_9dc0, &[Sample(3)]),
                Answer(0x007c_acd0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007c_abf0,
        components::specialbookmenu_invoke_in_order_2(u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x55),
                Set32(Global(0x011d_aa38), At(1)),
                Set8(Member(1, 0x54), Zero),
            ],
            &[Arguments(&[Sample(0)]), Set32(Global(0x011d_aa38), Zero)],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x55),
                Set32(Global(0x011d_aa38), At(1)),
                Set8(Member(1, 0x54), Bits(1)),
                Answer(0x007c_9dc0, &[Sample(3)]),
                Answer(0x007c_acd0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x007c_f5e0, components::start_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Sample(2)])],
            &[
                Arguments(&[Zero, Bits(0xa), Sample(2)]),
                Answer(0x004a_4080, &[Bits(1)]),
                Answer(0x0075_f6f0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 0x40),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x00a0_1230, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 0x40),
                Set32(Global(0x011d_aab4), Zero),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x00a0_1230, &[Bits(1)]),
                Answer(0x0045_7fe0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 0x40),
                Set32(Global(0x011d_aab4), Bits(0xffff_fedb)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x00a0_1230, &[Bits(2)]),
                Answer(0x0045_7fe0, &[Bits(0x1002_20d2), Sample(12)]),
                Answer(0x004b_7210, &[Sample(9)]),
                Answer(0x0071_7de0, &[Sample(10)]),
                Answer(0x007d_0e40, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007c_f8e0,
        components::start_menu_do_leave(Ptr, i32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x64), Zero]),
                Region(0, 0x70),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0072_42f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x70),
                Set32(Member(0, 0x6c), Zero),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0072_42f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 0x70),
                Set32(Member(0, 0x6c), Zero),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0072_42f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x64), Bits(1)]),
                Region(0, 0x70),
                Answer(0x00a0_11b0, &[Sample(4)]),
                Answer(0x00a0_12d0, &[Sample(5)]),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0072_42f0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x70),
                Set32(Member(0, 0x6c), Zero),
                Answer(0x004b_71d0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x70),
                Set32(Member(0, 0x6c), Zero),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0072_42f0, &[Bits(1)]),
                Answer(0x007d_4df0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x70),
                Set32(Member(0, 0x6c), Bits(1)),
                Answer(0x004b_71d0, &[Zero]),
                Answer(0x0072_42f0, &[Zero]),
                Answer(0x0070_0320, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007c_fd60, components::start_menu_do_key(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(Global(0x011d_a0c0), Zero),
                    Answer(0x004a_4080, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(Global(0x011d_a0c0), Sample(2)),
                    Answer(0x004a_4080, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Set32(Global(0x011d_a0c0), Bits(1)),
                    Answer(0x004a_4080, &[Bits(1)]),
                    Answer(0x0078_aa90, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_0440, components::startmenu_read_global()))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(1, 0x4c),
                    Set32(Global(0x011d_aac0), At(1)),
                    Answer(0x0070_edf0, &[Bits(1)]),
                    Answer(0x0040_3df0, &[Sample(2)]),
                    Answer(0x00a0_1350, &[Sample(4)]),
                    Answer(0x007d_48a0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x0070_edf0, &[Zero]),
                    Answer(0x007c_e7a0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_0490, components::startmenu_read_global_2()))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x4c),
                    Set32(Global(0x011d_aac0), At(0)),
                    Answer(0x0040_3df0, &[Sample(1)]),
                    Answer(0x00a0_1350, &[Sample(3)]),
                    Answer(0x007d_48a0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_0a10, components::startmenu_read_global_3()))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x4c),
                    Set32(Global(0x011d_aac0), At(0)),
                    Answer(0x0040_3df0, &[Sample(1)]),
                    Answer(0x00a0_1350, &[Sample(3)]),
                    Answer(0x004a_4040, &[Zero]),
                    Answer(0x007d_48a0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x4c),
                    Set32(Global(0x011d_aac0), At(0)),
                    Answer(0x0040_3df0, &[Sample(1)]),
                    Answer(0x00a0_1350, &[Sample(3)]),
                    Answer(0x004a_4040, &[Bits(1)]),
                    Answer(0x007d_48a0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_0c50, components::startmenu_read_global_4()))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Set32(Global(0x0101_2054), Sample(1)),
                    Answer(0x007d_61e0, &[Sample(2)]),
                    Answer(0x0075_f6f0, &[Sample(3)]),
                    Answer(0x007d_6030, &[Zero]),
                    Answer(0x007d_6160, &[Sample(5)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Set32(Global(0x0101_2054), Sample(1)),
                    Answer(0x007d_61e0, &[Sample(2)]),
                    Answer(0x0075_f6f0, &[Sample(3)]),
                    Answer(0x007d_6030, &[Bits(1)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_007d0cb0() {
    Diff::new(entry!(0x007d_0cb0, components::startmenu_read_global_5()))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x1cc),
                    Set32(Global(0x011d_aac0), At(0)),
                    Set32(Member(0, 0x1c8), Zero),
                    Answer(0x004a_4080, &[Bits(1)]),
                    Answer(0x0040_3df0, &[Sample(2)]),
                    Answer(0x00a0_1350, &[Sample(4)]),
                    Answer(0x0070_0320, &[Sample(5)]),
                    Answer(0x004b_71d0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x6c),
                    Set32(Global(0x011d_aac0), At(0)),
                    Answer(0x004a_4080, &[Bits(1)]),
                    Answer(0x0040_3df0, &[Sample(2)]),
                    Answer(0x00a0_1350, &[Sample(4)]),
                    Answer(0x0070_0320, &[Sample(5)]),
                    Answer(0x004b_71d0, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x1cc),
                    Set32(Global(0x011d_aac0), At(0)),
                    Set32(Member(0, 0x1c8), Bits(3)),
                    Answer(0x004a_4080, &[Bits(1)]),
                    Answer(0x0040_3df0, &[Sample(2)]),
                    Answer(0x00a0_1350, &[Sample(4)]),
                    Answer(0x0070_0320, &[Sample(5), Sample(9)]),
                    Answer(0x004b_71d0, &[Bits(0x80)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_11d0,
        components::startmenu_update_setting_value_slot(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(2)),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x005b_e4d0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Answer(0x005b_e4d0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(3, 4),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x0043_d4d0, &[At(3)]),
                Answer(0x007d_1240, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_1260,
        components::startmenu_update_setting_value_slot_2(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(2)),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x007d_1340, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Answer(0x007d_1340, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(3, 4),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Set32(Global(0x011d_ea3c), Sample(6)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x0043_d4d0, &[At(3)]),
                Answer(0x007d_12d0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_13a0,
        components::startmenu_update_argument(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(1)),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x004d_1360, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Answer(0x004d_1360, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x007d_1400, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_1440,
        components::startmenu_update_setting_set_bool(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(1)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x0045_4af0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Answer(0x0045_4af0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x004d_e2d0, &[Sample(4)]),
                Answer(0x0045_03f0, &[Sample(5)]),
                Answer(0x007d_14c0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_1510,
        components::startmenu_update_setting(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(1)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x004d_e2d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_1570,
        components::startmenu_update_setting_2(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(1)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x004d_e2d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_15d0,
        components::startmenu_update_setting_3(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(1)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x004d_e2d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_1630,
        components::startmenu_update_setting_4(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(1)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x004d_e2d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_1690,
        components::startmenu_update_setting_5(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(1)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x004d_e2d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_16f0,
        components::startmenu_update_setting_6(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(1)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x004d_e2d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_1b40,
        components::startmenu_update_setting_set_int(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(1)),
                Set32(Global(0x0126_efc4), Sample(5)),
                Answer(0x004a_4080, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Set32(Global(0x0126_efc4), Sample(5)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Set32(Global(0x0126_efc4), Sample(5)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x0045_ce80, &[Sample(4)]),
                Answer(0x0075_f6f0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_2e50,
        components::startmenu_update_setting_7(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(1)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Answer(0x0045_4af0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x004d_e2d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_2fc0,
        components::startmenu_update_interface_manager_getter(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(1)),
                Set32(Global(0x011d_ea0c), Sample(13)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x004b_7210, &[Sample(9), Sample(11), Sample(17)]),
                Answer(0x007d_30d0, &[Sample(10), Sample(12), Sample(18)]),
                Answer(0x0087_7720, &[Sample(14), Sample(16)]),
                Answer(0x0054_07b0, &[Sample(15)]),
                Answer(0x007d_30b0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Set32(Global(0x011d_ea0c), Sample(13)),
                Answer(0x004b_7210, &[Sample(9), Sample(11), Sample(17)]),
                Answer(0x007d_30d0, &[Sample(10), Sample(12), Sample(18)]),
                Answer(0x0087_7720, &[Sample(14), Sample(16)]),
                Answer(0x0054_07b0, &[Sample(15)]),
                Answer(0x007d_30b0, &[Sample(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(1, 0x1d4),
                Set32(Global(0x011d_aac0), At(1)),
                Set32(Member(1, 0x1cc), Bits(1)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x004b_7210, &[Sample(4)]),
                Answer(0x0071_9740, &[Sample(5)]),
                Answer(0x0070_0320, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(1, 0x1d0),
                Set32(Global(0x011d_aac0), At(1)),
                Set32(Member(1, 0x1cc), Zero),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x004b_7210, &[Sample(4)]),
                Answer(0x0071_9740, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_30e0,
        components::startmenu_update_setting_set_bool_2(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Bits(1)),
                Answer(0x004a_4080, &[Zero]),
                Answer(0x0045_4af0, &[Sample(7)]),
                Answer(0x00a2_5920, &[Sample(8)]),
                Answer(0x007d_3170, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011d_aac0), Zero),
                Answer(0x0045_4af0, &[Sample(7)]),
                Answer(0x00a2_5920, &[Sample(8)]),
                Answer(0x007d_3170, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Global(0x011d_aac0), Bits(0x8000_0000)),
                Answer(0x004a_4080, &[Bits(0x80)]),
                Answer(0x004d_e2d0, &[Sample(4)]),
                Answer(0x0045_4af0, &[Sample(5)]),
                Answer(0x007d_30b0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_3190,
        components::start_menu_confirm_continue()
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(0, 4),
                Region(1, 4),
                Set32(Global(0x011d_e134), At(0)),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Bits(1)),
                Answer(0x0084_6b30, &[Bits(1)]),
                Answer(0x0040_3df0, &[Sample(5), Sample(6)]),
                Answer(0x0070_3e80, &[Sample(7)]),
                Answer(0x007d_0e40, &[Sample(13)]),
            ],
            &[
                Arguments(&[]),
                Region(0, 4),
                Set32(Global(0x011d_e134), At(0)),
                Set32(Member(0, 0), Zero),
                Answer(0x0085_1330, &[Sample(3)]),
                Answer(0x0040_3df0, &[Sample(10), Sample(11)]),
                Answer(0x0070_3e80, &[Sample(12)]),
                Answer(0x007d_0e40, &[Sample(13)]),
            ],
            &[
                Arguments(&[]),
                Region(0, 4),
                Region(1, 4),
                Set32(Global(0x011d_e134), At(0)),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Zero),
                Answer(0x0085_1330, &[Sample(3)]),
                Answer(0x0040_3df0, &[Sample(10), Sample(11)]),
                Answer(0x0070_3e80, &[Sample(12)]),
                Answer(0x007d_0e40, &[Sample(13)]),
            ],
            &[
                Arguments(&[]),
                Region(0, 4),
                Region(1, 4),
                Set32(Global(0x011d_e134), At(0)),
                Set32(Member(0, 0), At(1)),
                Set32(Member(1, 0), Bits(0x8000_0000)),
                Answer(0x0084_6b30, &[Zero]),
                Answer(0x00af_59e0, &[Sample(8)]),
                Answer(0x0084_67b0, &[Sample(9)]),
                Answer(0x007d_0e40, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_007d4040() {
    Diff::new(entry!(0x007d_4040, components::startmenu_test_list_count(u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Set32(Global(0x011d_aac0), Zero)],
                &[
                    Arguments(&[Zero]),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x004a_4080, &[Zero]),
                    Answer(0x0072_6c40, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x004a_4080, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Zero]),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x004a_4080, &[Zero]),
                    Answer(0x0072_6c40, &[Bits(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_4bc0,
        components::startmenu_invoke_list_count(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0101_2054), Sample(5)),
                Answer(0x0072_6c40, &[Zero]),
                Answer(0x0040_3df0, &[Sample(2)]),
                Answer(0x0076_4430, &[Sample(3)]),
                Answer(0x007d_7bd0, &[Sample(4)]),
                Answer(0x007d_61e0, &[Sample(6), Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x0101_2054), Sample(5)),
                Answer(0x0072_6c40, &[Bits(1)]),
                Answer(0x007d_7bd0, &[Sample(4)]),
                Answer(0x007d_61e0, &[Sample(6), Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_6030, components::startmenu_test_interface_active(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1cc),
                    Set32(Member(0, 0x1c8), Bits(0xff)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1cc),
                    Set32(Member(0, 0x1c8), Zero),
                    Set32(Global(0x011d_ea0c), Sample(3)),
                    Answer(0x004b_71d0, &[Zero]),
                    Answer(0x0087_7720, &[Sample(4)]),
                    Answer(0x007d_60b0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1cc),
                    Set32(Member(0, 0x1c8), Zero),
                    Answer(0x004b_71d0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1cc),
                    Set32(Member(0, 0x1c8), Bits(3)),
                    Answer(0x004b_71d0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1cc),
                    Set32(Member(0, 0x1c8), Zero),
                    Set32(Global(0x011d_ea0c), Sample(3)),
                    Answer(0x004b_71d0, &[Zero]),
                    Answer(0x0087_7720, &[Sample(4)]),
                    Answer(0x007d_60b0, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_6990,
        components::startmenu_invoke_start_menu_instance(u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Bits(1)])],
            &[
                Arguments(&[Zero]),
                Region(1, 0x1c0),
                Set32(Global(0x011d_aac0), At(1)),
                Set32(Member(1, 0x1bc), Zero),
            ],
            &[Arguments(&[Zero]), Set32(Global(0x011d_aac0), Zero)],
            &[
                Arguments(&[Zero]),
                Region(1, 0x1c0),
                Set32(Global(0x011d_aac0), At(1)),
                Set32(Member(1, 0x1bc), Bits(1)),
                Answer(0x004a_4080, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_69d0, components::startmenu_read_global_6()))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x0075_f6f0, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_6c30, components::startmenu_read_global_7()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_aac0), At(0)),
                    Answer(0x004b_71d0, &[Sample(1), Sample(4)]),
                    Answer(0x0070_0320, &[Sample(3)]),
                    Answer(0x007d_30b0, &[Sample(5)]),
                    Answer(0x004a_4080, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_aac0), At(0)),
                    Answer(0x004b_71d0, &[Sample(1), Sample(4)]),
                    Answer(0x0070_0320, &[Sample(3)]),
                    Answer(0x007d_30b0, &[Sample(5)]),
                    Answer(0x004a_4080, &[Bits(1)]),
                    Answer(0x007d_0e40, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_6d70, components::startmenu_read_global_8()))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea0c), Sample(8)),
                    Set32(Global(0x011d_aac0), Zero),
                    Answer(0x0045_d180, &[Sample(0), Sample(2)]),
                    Answer(0x0071_7e50, &[Sample(1), Sample(5)]),
                    Answer(0x005e_01b0, &[Sample(3), Bits(1)]),
                    Answer(0x004d_e490, &[Sample(4), Sample(6)]),
                    Answer(0x0087_7720, &[Sample(9)]),
                    Answer(0x00a2_2e10, &[Sample(10)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x0045_d180, &[Sample(0), Sample(2)]),
                    Answer(0x0071_7e50, &[Sample(1), Sample(5)]),
                    Answer(0x005e_01b0, &[Sample(3), Zero]),
                    Answer(0x004d_e490, &[Sample(4), Sample(6)]),
                    Answer(0x004c_69f0, &[Sample(17), Sample(18)]),
                    Answer(0x0070_3e80, &[Sample(19)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea0c), Sample(8)),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x0045_d180, &[Sample(0), Sample(2)]),
                    Answer(0x0071_7e50, &[Sample(1), Sample(5)]),
                    Answer(0x005e_01b0, &[Sample(3), Bits(1)]),
                    Answer(0x004d_e490, &[Sample(4), Sample(6)]),
                    Answer(0x0087_7720, &[Sample(9)]),
                    Answer(0x00a2_2e10, &[Sample(10)]),
                    Answer(0x004a_4080, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea0c), Sample(8)),
                    Set32(Global(0x011d_aac0), Bits(1)),
                    Answer(0x0045_d180, &[Sample(0), Sample(2)]),
                    Answer(0x0071_7e50, &[Sample(1), Sample(5)]),
                    Answer(0x005e_01b0, &[Sample(3), Bits(1)]),
                    Answer(0x004d_e490, &[Sample(4), Sample(6)]),
                    Answer(0x0087_7720, &[Sample(9)]),
                    Answer(0x00a2_2e10, &[Sample(10)]),
                    Answer(0x004a_4080, &[Bits(1)]),
                    Answer(0x004c_69f0, &[Sample(13), Sample(14)]),
                    Answer(0x0070_3e80, &[Sample(15)]),
                    Answer(0x0075_f6f0, &[Sample(16)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_8d60, components::tutorial_menu_close()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_b088), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_b088), At(0)),
                    Answer(0x0070_0320, &[Sample(2)]),
                    Answer(0x0070_7ad0, &[Zero]),
                    Answer(0x00a1_d910, &[Sample(5)]),
                    Answer(0x007d_0e40, &[Sample(6)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 8),
                    Set32(Global(0x011d_b088), At(0)),
                    Answer(0x0070_0320, &[Sample(2)]),
                    Answer(0x0070_7ad0, &[Bits(1)]),
                    Answer(0x00a1_d9e0, &[Sample(4)]),
                    Answer(0x007d_0e40, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x007f_4830, components::vats_menu_vats_menu_render_template(u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_b0d4), Zero),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_b0d4), Bits(1)),
                Answer(0x00a1_ddb0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(4)]),
                Answer(0x0070_37e0, &[Sample(5)]),
                Answer(0x007e_bd50, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_b0d4), Bits(1)),
                Answer(0x00a1_ddb0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_4890, components::vatsmenu_query_tile_from_path(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00a0_8b20, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x00a0_8b20, &[Zero]),
                    Answer(0x005b_5e40, &[Sample(3)]),
                    Answer(0x0070_37e0, &[Sample(4)]),
                    Answer(0x007e_bd50, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_0070ad30() {
    Diff::new(entry!(0x0070_ad30, components::interfacemanager_destruct()))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 4),
                    Set32(Global(0x011d_a0c4), At(0)),
                    Slot(0, 0, &[Sample(1)]),
                ],
                &[Arguments(&[]), Set32(Global(0x011d_a0c4), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0075_83f0, components::computers_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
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
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 0xc0),
                Answer(0x0070_2450, &[Bits(0x80)]),
                Answer(0x00a0_40a0, &[Bits(1)]),
                Slot(0, 0xc, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 0x34),
                Answer(0x0070_2450, &[Bits(0x80)]),
                Answer(0x00a0_40a0, &[Zero]),
                Answer(0x0075_8a80, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0076_b560,
        components::hacking_menu_terminal_io_terminal_io(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(1, 4),
                Set32(Member(0, 0x2c), At(1)),
                Set32(Member(0, 0x30), Zero),
                Slot(1, 0, &[Sample(2)]),
                Answer(0x0072_6cf0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(0, 0x30), Zero),
                Answer(0x0072_6cf0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(3, 4),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(0, 0x30), At(3)),
                Slot(3, 0, &[Sample(4)]),
                Answer(0x0072_6cf0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0077_f270,
        components::hudmainmenu_initialize_globals()
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[]), Set32(Global(0x011d_96c0), Zero)],
            &[
                Arguments(&[]),
                Set32(Global(0x011d_96c0), Bits(0x8000_0000)),
                Set32(Global(0x011d_9770), Bits(1)),
                Answer(0x0045_bc00, &[Zero]),
            ],
            &[
                Arguments(&[]),
                Set32(Global(0x011d_96c0), Bits(0x8000_0000)),
                Set32(Global(0x011d_9770), Zero),
            ],
            &[
                Arguments(&[]),
                Region(1, 4),
                Region(0, 0x1fd),
                Set32(Global(0x011d_96c0), At(0)),
                Set32(Global(0x011d_9770), At(1)),
                Answer(0x0045_bc00, &[Bits(0x8000_0000)]),
                Answer(0x0043_b4a0, &[Sample(3)]),
                Slot(1, 0xe8, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_6570,
        components::levelupmenu_for_each(u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Set32(Global(0x011d_9fe0), Sample(2)),
                Answer(0x00a0_1230, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(4, 4),
                Set32(Global(0x011d_9fe0), Sample(2)),
                Set32(Global(0x011d_ea3c), At(4)),
                Answer(0x00a0_1230, &[Bits(0x80)]),
                Slot(4, 0x4a0, &[Sample(5)]),
                Slot(4, 0x498, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_83b0,
        components::levelupmenu_construct(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(2)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x0078_8260, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0000), Bits(1)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x0078_8260, &[Sample(7)]),
            ],
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0079_5780,
        components::lovetestermenu_set_menu_instance(u32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(1, 0x20c),
            Region(0, 0x10),
            Region(3, 4),
            Set32(Global(0x011d_a2c8), At(1)),
            Set32(Member(0, 0xc), At(3)),
            Slot(3, 0xf0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007c_6c50, components::special_book_menu_do_key(Ptr, u32) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x8000_0001)]),
                    Region(0, 4),
                    Slot(0, 0xc, &[Sample(2)]),
                ],
                &[Arguments(&[Bits(0x3430_0000), Bits(1)])],
                &[
                    Arguments(&[At(0), Bits(0x8000_0003)]),
                    Region(0, 4),
                    Slot(0, 0x38, &[Sample(3)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007c_a860,
        components::specialbookmenu_set_special_book_menu(u32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(1, 0x1c4),
            Region(0, 0x10),
            Region(3, 4),
            Set32(Global(0x011d_aa38), At(1)),
            Set32(Member(0, 0xc), At(3)),
            Slot(3, 0xf0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007c_a8a0,
        components::specialbookmenu_set_special_book_menu_2(u32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(1, 0x1c8),
            Region(0, 0x10),
            Region(3, 4),
            Set32(Global(0x011d_aa38), At(1)),
            Set32(Member(0, 0xc), At(3)),
            Slot(3, 0xf0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_8ee0, components::startmenu_query(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x007d_8700, &[Sample(1)]),
                Slot(0, 0x14, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_a110, components::construct(Ptr, u32, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Bits(2)]),
                    Region(0, 0x10),
                    Slot(0, 4, &[Sample(6)]),
                    Answer(0x007d_a1a0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000), Bits(1)]),
                    Region(0, 0x10),
                    Slot(0, 4, &[Sample(6)]),
                    Answer(0x007d_a1a0, &[Sample(7)]),
                ],
                &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_0070ec20() {
    Diff::new(entry!(
        0x0070_ec20,
        components::interfacemanager_set_stride(Ptr, i32, i32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(0x3cc), Bits(0x0924_9227)]),
            Region(0, 0x1ba5),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_33b0,
        components::interfacemanager_initialize_stride(Ptr, u32, f32, f32, f32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(0x2aaa_aaac), Sample(2), Sample(3), Sample(4)]),
            Region(0, 0x1c),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_4bb0,
        components::interfacemanager_update_render_state(u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x011f_fa0c), Sample(1)),
            Answer(0x00b9_84f0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_4bd0,
        components::interfacemanager_set_render_counter(u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x011f_fa10), Sample(1)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_4c20,
        components::interfacemanager_update_render_state_2(u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x011f_fa20), Sample(1)),
            Answer(0x00b9_8480, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_4c40,
        components::interfacemanager_update_render_state_3(u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x011f_fa28), Sample(1)),
            Answer(0x00b9_8540, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0077_f970, components::hudmainmenu_construct(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x006b_3eb0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_f9a0, components::hudmainmenu_clear(Ptr)))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0084_54f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_8850, components::messagemenu_message_menu_entry(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x50),
                Answer(
                    0x0040_37b0,
                    &[Sample(1), Sample(2), Sample(3), Sample(4), Sample(5)],
                ),
                Answer(0x00a0_1860, &[Sample(14)]),
                Answer(0x004b_7210, &[Sample(15)]),
                Answer(0x004f_d400, &[Sample(16)]),
                Answer(0x00a0_11b0, &[Sample(17)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_6eb0, components::list_box_option_ptr_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x2e),
                Answer(0x0072_40c0, &[Sample(1)]),
                Answer(0x0096_a2d0, &[Sample(2)]),
                Answer(0x007a_1950, &[Sample(13)]),
                Answer(0x0072_1130, &[Sample(14)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_7c60, components::list_box_file_entry_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x2e),
                Answer(0x0072_40c0, &[Sample(1)]),
                Answer(0x0096_a2d0, &[Sample(2)]),
                Answer(0x007a_1950, &[Sample(13)]),
                Answer(0x0072_1130, &[Sample(14)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_86f0,
        components::fopipboymanager_initialize_stride(Ptr, u32, u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(4), Sample(2), Sample(3)]),
            Region(0, 0x138),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_00728cd0() {
    Diff::new(entry!(0x0072_8cd0, components::recipemenu_query_string_text(u32, u32) -> i32))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(2, 8),
                Region(1, 8),
                Region(5, 8),
                Set32(Member(0, 4), At(2)),
                Set32(Member(1, 4), At(5)),
                Answer(0x00ec_43fb, &[Sample(4), Sample(7)]),
                Answer(0x0040_8da0, &[Sample(8), Sample(9)]),
                Answer(0x0046_9880, &[Sample(10)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_b2a0, components::hudmainmenu_get_record(Ptr) -> Ptr))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_970c), Sample(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_b2c0, components::hudmainmenu_get_record_2(Ptr) -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_9710), Sample(1)),
                Set32(Global(0x011d_970c), Sample(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0078_afa0,
        components::loadingmenu_invoke_argument(Ptr, u8)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0045_8080, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_5f50,
        components::start_menu_failed_save_callback_function()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011d_aac0), Sample(0)),
            Answer(0x0075_f6f0, &[Sample(1)]),
            Answer(0x007a_a480, &[Sample(2)]),
            Answer(0x0070_4000, &[Sample(3)]),
            Answer(0x007d_0e40, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_9010,
        components::tutorial_menu_update_prev_next(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x50),
            Answer(0x0070_0320, &[Sample(3), Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_d620,
        components::forenderedmenuracesex_invoke_offset(Ptr, u32)
    ))
    .family(&INTERFACE)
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
        0x007f_df10,
        components::ni_pointer_invoke_offset(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0066_b0d0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}
