use super::*;
use engine_typed::interface::{framed, INTERFACE};

#[test]
fn conditions_from_006ffda0() {
    Diff::new(entry!(0x006f_fda0, framed::animatingtext_update_free(Ptr)))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2a),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0040_1030, &[Sample(2)]),
                    Answer(0x0040_48e0, &[Sample(4)]),
                    Answer(0x005a_aee0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2a),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0040_1030, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0071_3da0,
        framed::interface_manager_add_tile_to_update_list(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0099_62f0, &[Zero]),
                Answer(0x007c_b2e0, &[Sample(3)]),
            ],
            &[Arguments(&[Sample(0), Zero])],
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0099_62f0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_3de0,
        framed::interfacemanager_update_array_find_index(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0071_9b20, &[Zero]),
                Answer(0x009a_4320, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0071_9b20, &[Bits(u32::MAX)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_6010,
        framed::interfacemanager_update_hud_forget_reference(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(1)]),
            Region(0, 0x104),
            Set32(Member(0, 0xf0), Zero),
            Set32(Member(0, 0xf4), Zero),
            Set32(Member(0, 0xf8), Bits(1)),
            Set32(Member(0, 0xfc), Zero),
            Set32(Member(0, 0x100), Zero),
            Answer(0x0077_8b40, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_7600,
        framed::interfacemanager_update_object(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xca),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Set8(Member(0, 0xc9), Zero),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Set32(Global(0x011d_ea3c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xca),
                Set32(Global(0x011d_ea3c), Bits(0x10)),
                Set8(Member(0, 0xc9), Bits(0x80)),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Answer(0x0045_16b0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xca),
                Set32(Global(0x011d_ea3c), Bits(0x10)),
                Set8(Member(0, 0xc9), Bits(0x80)),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Answer(0x0045_16b0, &[Zero]),
                Answer(0x0071_7660, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0071_8ab0, framed::interface_manager_get_current_imagespace_mod(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0070_23c0, &[Zero]),
                Answer(0x004a_4040, &[Bits(1)]),
                Answer(0x0048_39c0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Answer(0x0070_23c0, &[Zero]),
                Answer(0x004a_4040, &[Zero]),
                Answer(0x0096_7ae0, &[Zero]),
                Answer(0x004b_7210, &[Sample(8)]),
                Answer(0x0058_6150, &[Sample(9)]),
                Answer(0x00a0_3da0, &[Zero]),
                Answer(0x0048_39c0, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Answer(0x0070_23c0, &[Zero]),
                Answer(0x004a_4040, &[Zero]),
                Answer(0x0096_7ae0, &[Bits(1)]),
                Answer(0x0048_39c0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Answer(0x0070_23c0, &[Bits(0x3f6)]),
                Answer(0x004a_4040, &[Zero]),
                Answer(0x0096_7ae0, &[Zero]),
                Answer(0x0048_39c0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(4)),
                Answer(0x0070_23c0, &[Zero]),
                Answer(0x004a_4040, &[Zero]),
                Answer(0x0096_7ae0, &[Zero]),
                Answer(0x004b_7210, &[Sample(8)]),
                Answer(0x0058_6150, &[Sample(9)]),
                Answer(0x00a0_3da0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_8db0,
        framed::interfacemanager_update_operator_new(Ptr, u32, u32, u32, u32, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                ]),
                Region(7, 4),
                Region(10, 4),
                Region(0, 0x10),
                Set32(Member(7, 0), Zero),
                Answer(0x0043_d4d0, &[At(7), At(10)]),
                Answer(0x0071_8e90, &[Sample(9)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x004e_d8c0, &[Sample(14)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                ]),
                Region(7, 4),
                Region(0, 0x10),
                Set32(Member(7, 0), Bits(0x8000_0000)),
                Answer(0x0043_d4d0, &[At(7)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x004e_d8c0, &[Sample(14)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                ]),
                Region(7, 4),
                Region(0, 0x10),
                Set32(Member(7, 0), Bits(0x8000_0000)),
                Answer(0x0043_d4d0, &[At(7)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0071_92e0, &[Sample(13)]),
                Answer(0x004e_d8c0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_8ee0,
        framed::interfacemanager_update_operator_new_2(Ptr, u32, u32, u32, u32, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(2)),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x004e_d8c0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x8000_0001)),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x004e_d8c0, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0071_8e90, &[Sample(8)]),
                Answer(0x0071_9250, &[Sample(9)]),
                Answer(0x004e_d8c0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0071_8fb0, framed::system_color_manager_find(Ptr, u32) -> u32))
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
                    Region(7, 4),
                    Set32(Member(0, 0), Bits(0x1000_0000)),
                    Set32(Member(3, 0), Zero),
                    Set32(Member(7, 0), Bits(1)),
                    Answer(0x0057_cbe0, &[At(3), At(7)]),
                    Answer(0x007f_a950, &[Sample(9)]),
                    Answer(0x00a0_1860, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Region(3, 4),
                    Region(7, 4),
                    Set32(Member(0, 0), Bits(0x1000_0000)),
                    Set32(Member(3, 0), Bits(0x0800_0000)),
                    Set32(Member(7, 0), Bits(1)),
                    Answer(0x0057_cbe0, &[At(3), At(7)]),
                    Answer(0x007f_a950, &[Sample(5), Sample(9)]),
                    Answer(0x00a0_1860, &[Bits(0x8000_0000), Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0073_b2f0,
        framed::bookmenu_update_book_test(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x34),
                Answer(0x0040_9700, &[Bits(1)]),
                Answer(
                    0x0070_0320,
                    &[Sample(5), Sample(10), Sample(13), Sample(14)],
                ),
                Answer(0x0073_b430, &[Sample(6), Sample(11)]),
                Answer(0x00a0_1350, &[Sample(7)]),
                Answer(0x0040_c0e0, &[Sample(12)]),
                Answer(0x0040_37d0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x34),
                Answer(0x0040_9700, &[Zero]),
                Answer(
                    0x0070_0320,
                    &[Sample(5), Sample(10), Sample(13), Sample(14)],
                ),
                Answer(0x0073_b430, &[Sample(6), Sample(11)]),
                Answer(0x00a0_1350, &[Sample(7)]),
                Answer(0x0040_c0e0, &[Sample(12)]),
                Answer(0x0040_37d0, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0x34),
                Answer(0x0040_9700, &[Zero]),
                Answer(
                    0x0070_0320,
                    &[Sample(5), Sample(10), Sample(13), Sample(14)],
                ),
                Answer(0x0073_b430, &[Sample(6), Sample(11)]),
                Answer(0x00a0_1350, &[Sample(7)]),
                Answer(0x0073_b460, &[Zero]),
                Answer(0x0040_c0e0, &[Sample(12)]),
                Answer(0x0040_37d0, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0073_b500, framed::book_menu_use_workbook(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Answer(0x0040_c0e0, &[Sample(1)]),
                    Answer(0x00b0_0260, &[Sample(2)]),
                    Answer(0x0040_37b0, &[Sample(3)]),
                    Answer(0x00af_f300, &[Sample(4)]),
                    Answer(0x0089_05f0, &[Zero]),
                    Answer(0x0070_3c00, &[Sample(6)]),
                    Answer(0x0040_37d0, &[Sample(13), Sample(15)]),
                    Answer(0x00af_f240, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Answer(0x0040_c0e0, &[Sample(1)]),
                    Answer(0x00b0_0260, &[Sample(2)]),
                    Answer(0x0040_37b0, &[Sample(3)]),
                    Answer(0x00af_f300, &[Sample(4)]),
                    Answer(0x0089_05f0, &[Bits(0x80)]),
                    Answer(0x00af_f7c0, &[Sample(7)]),
                    Answer(0x0040_48e0, &[Sample(8)]),
                    Answer(0x00a0_1350, &[Sample(10)]),
                    Answer(0x0070_0320, &[Sample(11), Sample(12)]),
                    Answer(0x0040_37d0, &[Sample(13), Sample(15)]),
                    Answer(0x00af_f240, &[Sample(14)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_8470, framed::computers_menu_do_idle(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc1),
                    Set8(Member(0, 0xc0), Bits(1)),
                    Answer(0x004b_7210, &[Sample(2)]),
                    Answer(0x0071_8840, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xec),
                    Set8(Member(0, 0xc0), Zero),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0xb0), Zero),
                    Set32(Global(0x011d_93c4), Sample(11)),
                    Set32(Member(0, 0xa0), Zero),
                    Answer(0x0075_98d0, &[Sample(6)]),
                    Answer(0x0075_85a0, &[Sample(7)]),
                    Answer(0x0062_0b80, &[Zero]),
                    Answer(0x0045_7fe0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xec),
                    Set8(Member(0, 0xc0), Bits(1)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0xb0), Zero),
                    Set32(Global(0x011d_93c4), Sample(11)),
                    Set32(Member(0, 0xa0), Zero),
                    Answer(0x004b_7210, &[Sample(2)]),
                    Answer(0x0071_8840, &[Bits(1)]),
                    Answer(0x0075_98d0, &[Sample(6)]),
                    Answer(0x0075_85a0, &[Sample(7)]),
                    Answer(0x0062_0b80, &[Zero]),
                    Answer(0x0045_7fe0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc1),
                    Set8(Member(0, 0xc0), Bits(1)),
                    Set32(Member(0, 0x24), Bits(2)),
                    Answer(0x004b_7210, &[Sample(2)]),
                    Answer(0x0071_8840, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xec),
                    Set8(Member(0, 0xc0), Bits(1)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0xa0), Zero),
                    Answer(0x004b_7210, &[Sample(2)]),
                    Answer(0x0071_8840, &[Bits(1)]),
                    Answer(0x0075_98d0, &[Sample(6)]),
                    Answer(0x0075_85a0, &[Sample(7)]),
                    Answer(0x0062_0b80, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xec),
                    Set8(Member(0, 0xc0), Bits(1)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0xb0), Bits(0x4000_0000)),
                    Set8(Member(0, 0xc1), Zero),
                    Set32(Member(0, 0xa0), Zero),
                    Answer(0x004b_7210, &[Sample(2)]),
                    Answer(0x0071_8840, &[Bits(1)]),
                    Answer(0x0075_98d0, &[Sample(6)]),
                    Answer(0x0075_85a0, &[Sample(7)]),
                    Answer(0x0062_0b80, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xec),
                    Set8(Member(0, 0xc0), Bits(1)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0xb0), Bits(1)),
                    Set32(Global(0x011d_93c4), Zero),
                    Set32(Member(0, 0xa0), Zero),
                    Answer(0x004b_7210, &[Sample(2)]),
                    Answer(0x0071_8840, &[Bits(1)]),
                    Answer(0x0075_98d0, &[Sample(6)]),
                    Answer(0x0075_85a0, &[Sample(7)]),
                    Answer(0x0062_0b80, &[Zero]),
                    Answer(0x0045_7fe0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xec),
                    Set8(Member(0, 0xc0), Bits(1)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0xb0), Bits(0x8000_0000)),
                    Set32(Member(0, 0xa0), Zero),
                    Answer(0x004b_7210, &[Sample(2)]),
                    Answer(0x0071_8840, &[Bits(1)]),
                    Answer(0x0075_98d0, &[Sample(6)]),
                    Answer(0x0075_85a0, &[Sample(7)]),
                    Answer(0x0062_0b80, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xec),
                    Set8(Member(0, 0xc0), Bits(1)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0xb0), Bits(1)),
                    Set32(Global(0x011d_93c4), Zero),
                    Set32(Member(0, 0xa0), Zero),
                    Answer(0x004b_7210, &[Sample(2)]),
                    Answer(0x0071_8840, &[Bits(1)]),
                    Answer(0x0075_98d0, &[Sample(6)]),
                    Answer(0x0075_85a0, &[Sample(7)]),
                    Answer(0x0062_0b80, &[Zero]),
                    Answer(0x0045_7fe0, &[Bits(1)]),
                    Answer(0x0075_8d30, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xec),
                    Set8(Member(0, 0xc0), Bits(1)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0xb0), Bits(0x4000_0000)),
                    Set8(Member(0, 0xc1), Bits(1)),
                    Set32(Member(0, 0xa0), Zero),
                    Answer(0x004b_7210, &[Sample(2)]),
                    Answer(0x0071_8840, &[Bits(1)]),
                    Answer(0x0075_98d0, &[Sample(6)]),
                    Answer(0x0075_85a0, &[Sample(7)]),
                    Answer(0x0062_0b80, &[Zero]),
                    Answer(0x0073_14c0, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xec),
                    Set8(Member(0, 0xc0), Bits(1)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0xb0), Bits(0x4000_0000)),
                    Set8(Member(0, 0xc1), Bits(1)),
                    Set32(Member(0, 0xa0), Bits(1)),
                    Answer(0x004b_7210, &[Sample(2)]),
                    Answer(0x0071_8840, &[Bits(1)]),
                    Answer(0x0075_98d0, &[Sample(6)]),
                    Answer(0x0075_85a0, &[Sample(7)]),
                    Answer(0x0062_0b80, &[Zero]),
                    Answer(0x0073_14c0, &[Sample(15)]),
                    Answer(0x0045_7fe0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xec),
                    Set8(Member(0, 0xc0), Bits(1)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(0, 0xb0), Bits(0x4000_0000)),
                    Set8(Member(0, 0xc1), Bits(1)),
                    Set32(Member(0, 0xa0), Bits(2)),
                    Answer(0x004b_7210, &[Sample(2)]),
                    Answer(0x0071_8840, &[Bits(1)]),
                    Answer(0x0075_98d0, &[Sample(6)]),
                    Answer(0x0075_85a0, &[Sample(7)]),
                    Answer(0x0062_0b80, &[Zero]),
                    Answer(0x0073_14c0, &[Sample(15)]),
                    Answer(0x0045_7fe0, &[Bits(3)]),
                    Answer(0x0070_0320, &[Sample(19)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0075_9850,
        framed::computersmenu_invoke_text_list_is_empty(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0076_b610, &[Bits(1)])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0076_b610, &[Zero, Zero, Bits(1)]),
                Answer(0x007b_5390, &[Zero, Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0076_b610, &[Zero, Zero, Bits(1)]),
                Answer(0x007b_5390, &[Bits(0x8000_0000), Zero]),
                Answer(0x0075_98a0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0075_9da0,
        framed::computers_menu_animating_text_manager_add_item(Ptr, u32, u32, u32, i32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1), Sample(2), Sample(3), Bits(u32::MAX)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0075_9eb0, &[Sample(6)]),
                Answer(0x006f_fe80, &[Sample(7)]),
                Answer(0x004e_d8c0, &[Sample(8)]),
                Answer(0x0072_6db0, &[Sample(14)]),
            ],
            &[
                Arguments(&[Zero, Sample(1), Sample(2), Sample(3), Bits(u32::MAX)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x006f_fe80, &[Sample(7)]),
                Answer(0x004e_d8c0, &[Sample(8)]),
                Answer(0x0072_6db0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(0x8fff_ffff)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x006f_fe80, &[Sample(7)]),
                Answer(0x007b_5330, &[Sample(12)]),
                Answer(0x0072_6db0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(0x8fff_ffff)]),
                Region(0, 4),
                Set32(Member(0, 0), Zero),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x006f_fe80, &[Sample(7)]),
                Answer(0x004e_d8c0, &[Sample(13)]),
                Answer(0x0072_6db0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(2)),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x006f_fe80, &[Sample(7)]),
                Answer(0x007b_52d0, &[Bits(2)]),
                Answer(0x007b_5330, &[Sample(12)]),
                Answer(0x0072_6db0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(1)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(2)),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x006f_fe80, &[Sample(7)]),
                Answer(0x007b_52d0, &[Zero]),
                Answer(0x004e_d8c0, &[Sample(13)]),
                Answer(0x0072_6db0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(2)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(2)),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x006f_fe80, &[Sample(7)]),
                Answer(0x007b_52d0, &[Bits(0x8000_0000), Bits(0x20)]),
                Answer(0x007b_5330, &[Sample(12)]),
                Answer(0x0072_6db0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(2)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(2)),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x006f_fe80, &[Sample(7)]),
                Answer(0x007b_52d0, &[Bits(0x8000_0000), Zero]),
                Answer(0x004e_d8c0, &[Sample(13)]),
                Answer(0x0072_6db0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0075_f8e0,
        framed::credits_menu_attach_tile_by_id(Ptr, i32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1), Sample(2)]), Region(0, 0x2c)],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x8000_0001),
                Sample(2),
            ])],
            &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x30)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0076_1760,
        framed::creditsmenu_destruct(Ptr, u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x004b_9900, &[Sample(3), Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00764200() {
    Diff::new(entry!(0x0076_4200, framed::dialog_menu_set_pause(Ptr, u8)))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x138),
                    Set8(Member(0, 0x131), Bits(1)),
                    Answer(0x00ad_8830, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x132),
                    Set8(Member(0, 0x131), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x132),
                    Set8(Member(0, 0x131), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x138),
                    Set8(Member(0, 0x131), Zero),
                    Answer(0x00ad_88b0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0076_4290,
        framed::dialog_menu_debug_reset_said_once_flags()
    ))
    .with_paths(
        &[
            &[Arguments(&[]), Set32(Global(0x011d_9510), Zero)],
            &[
                Arguments(&[]),
                Region(0, 0x74),
                Region(3, 0x26),
                Set32(Global(0x011d_9510), At(0)),
                Answer(0x0083_e370, &[Sample(2)]),
                Answer(0x0083_e4c0, &[At(3), Zero]),
                Answer(0x0083_e3e0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0076_8a10, framed::hacking_menu_common_positions(Ptr, u32, u32) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Zero, Bits(1)])],
                &[Arguments(&[Sample(0), Bits(0x8000_0000), Zero])],
                &[
                    Arguments(&[Sample(0), At(1), At(2)]),
                    Region(1, 2),
                    Region(2, 2),
                    Set8(Member(1, 0), Bits(0x80)),
                    Set8(Member(2, 0), Zero),
                    Set8(Member(1, 1), Bits(0x80)),
                    Set8(Member(2, 1), Zero),
                    Answer(0x0044_a670, &[Sample(3), Sample(4)]),
                    Answer(0x0042_f5a0, &[Bits(2)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x3431_0000), Bits(0x3432_0000)]),
                    Answer(0x0044_a670, &[Sample(3), Sample(4)]),
                    Answer(0x0042_f5a0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1), At(2)]),
                    Region(1, 1),
                    Region(2, 1),
                    Set8(Member(1, 0), Zero),
                    Set8(Member(2, 0), Zero),
                    Answer(0x0044_a670, &[Sample(3), Sample(4)]),
                    Answer(0x0042_f5a0, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_5e20, framed::level_up_menu_do_idle(Ptr)))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Set32(Member(0, 0x24), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Set32(Member(0, 0x24), Bits(4)),
                    Answer(0x0052_5430, &[Zero]),
                    Answer(0x004a_4040, &[Zero]),
                    Answer(0x0045_3a70, &[Sample(4)]),
                    Answer(0x00ad_7550, &[Sample(5)]),
                    Answer(0x00ad_8830, &[Sample(6)]),
                    Answer(0x0048_3710, &[Sample(7)]),
                    Answer(0x00a1_dc20, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Set32(Member(0, 0x24), Bits(4)),
                    Answer(0x0052_5430, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x28),
                    Set32(Member(0, 0x24), Bits(4)),
                    Answer(0x0052_5430, &[Zero]),
                    Answer(0x004a_4040, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0078_8260,
        framed::levelupmenu_invoke_placement_new(Ptr, u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Bits(1)]),
                Answer(0x0040_3ba0, &[Sample(4), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
                Answer(0x0040_3ba0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_adc0,
        framed::loadingmenu_invoke_minimum(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero]),
                Region(2, 4),
                Region(5, 4),
                Set32(Member(2, 0), Zero),
                Set32(Member(5, 0), Bits(0x7f32_0021)),
                Answer(0x0043_d4d0, &[At(2), At(5)]),
                Answer(0x0045_8110, &[Bits(1)]),
                Answer(0x005a_e380, &[Bits(0x7f9a_0020)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(2, 4),
                Region(0, 0x1ec),
                Set32(Member(2, 0), Bits(0x7f32_0021)),
                Set32(Member(0, 0x1e8), Zero),
                Answer(0x0043_d4d0, &[At(2)]),
                Answer(0x0045_8110, &[Zero]),
                Answer(0x005a_e380, &[Bits(0x7f9a_0020)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(2, 4),
                Region(0, 0x1ec),
                Set32(Member(2, 0), Bits(0x7f32_0021)),
                Set32(Member(0, 0x1e8), Bits(0x0002_0000)),
                Answer(0x0043_d4d0, &[At(2)]),
                Answer(0x0045_8110, &[Zero]),
                Answer(0x0078_a930, &[Bits(0x80)]),
                Answer(0x005a_e380, &[Bits(0x7f9a_0020)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(2, 4),
                Region(0, 0x1ec),
                Region(9, 4),
                Set32(Member(2, 0), Bits(0x7f32_0021)),
                Set32(Member(0, 0x1e8), Bits(0x0002_0000)),
                Answer(0x0043_d4d0, &[At(2), At(9)]),
                Answer(0x0045_8110, &[Zero]),
                Answer(0x0078_a930, &[Zero]),
                Answer(0x0042_f5a0, &[Bits(0x7f32_0021)]),
                Answer(0x005a_e380, &[Bits(0x7f9a_0020)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(2, 4),
                Region(0, 0x1ec),
                Region(1, 0xc),
                Region(15, 0x24),
                Set32(Member(2, 0), Bits(0x401)),
                Set32(Member(0, 0x1e8), Bits(0x0004_0000)),
                Set32(Member(1, 8), Bits(2)),
                Set32(Member(1, 4), At(15)),
                Answer(0x0043_d4d0, &[At(2)]),
                Answer(0x0045_8110, &[Zero]),
                Answer(0x0078_a930, &[Bits(1)]),
                Answer(0x005a_e380, &[Bits(0x3ff)]),
                Answer(0x005a_00a0, &[Bits(4), Bits(8)]),
                Answer(0x0078_ab20, &[Bits(0x20), Bits(2)]),
                Answer(0x0090_5820, &[Sample(18), Sample(23)]),
                Answer(0x009a_4320, &[Sample(19), Sample(24)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(2, 4),
                Region(0, 0x1ec),
                Region(1, 0xc),
                Set32(Member(2, 0), Bits(1)),
                Set32(Member(0, 0x1e8), Zero),
                Set32(Member(1, 8), Zero),
                Answer(0x0043_d4d0, &[At(2)]),
                Answer(0x0045_8110, &[Zero]),
                Answer(0x005a_e380, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1)]),
                Region(2, 4),
                Region(5, 4),
                Region(1, 0xc),
                Region(15, 0x24),
                Set32(Member(2, 0), Bits(0x02c9_8441)),
                Set32(Member(5, 0), Bits(0x02c9_8441)),
                Set32(Member(1, 8), Bits(0x4000_0000)),
                Set32(Member(1, 4), At(15)),
                Answer(0x0043_d4d0, &[At(2), At(5)]),
                Answer(0x0045_8110, &[Bits(4)]),
                Answer(0x005a_e380, &[Bits(0x02c9_8440)]),
                Answer(0x005a_00a0, &[Bits(4), Bits(8)]),
                Answer(0x0078_ab20, &[Zero, Bits(2)]),
                Answer(0x009a_4320, &[Sample(19), Sample(24)]),
                Answer(0x0090_5820, &[Sample(23)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_d6b0,
        framed::loadingmenu_update_process_value(u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(2, 8),
                Set32(Global(0x011d_a168), At(2)),
                Set8(Global(0x011c_abb8), Sample(9)),
                Answer(0x0078_d670, &[Sample(1)]),
                Answer(0x0044_edb0, &[Sample(3)]),
                Answer(0x0086_5df0, &[Sample(5)]),
                Answer(0x0086_5e50, &[Sample(6), Sample(7), Sample(8), Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_a168), Zero),
                Set8(Global(0x011c_abb8), Sample(9)),
                Answer(0x0078_d670, &[Sample(1)]),
                Answer(0x0086_5df0, &[Sample(5)]),
                Answer(0x0086_5e50, &[Sample(6), Sample(7), Sample(8), Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_d770,
        framed::loadingmenu_update_load_form_id(u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(9, 4),
                Set32(Global(0x011d_a168), Sample(6)),
                Set32(Member(9, 0), Zero),
                Set32(Global(0x011d_a170), Zero),
                Set32(Global(0x011d_a16c), Sample(12)),
                Set32(Global(0x011d_a0c0), Zero),
                Answer(0x0086_48a0, &[Sample(1)]),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0086_4980, &[Sample(4), Sample(7), Sample(8), Sample(13)]),
                Answer(0x0060_c8e0, &[Sample(5)]),
                Answer(0x0043_d4d0, &[At(9)]),
                Answer(0x005c_25e0, &[Sample(14)]),
                Answer(0x0045_81c0, &[Sample(19)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(9, 4),
                Set32(Global(0x011d_a168), Sample(6)),
                Set32(Member(9, 0), Zero),
                Set32(Global(0x011d_a170), Zero),
                Set32(Global(0x011d_a16c), Sample(12)),
                Set32(Global(0x011d_a0c0), Zero),
                Answer(0x0086_48a0, &[Sample(1)]),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0086_4980, &[Sample(4), Sample(7), Sample(8), Sample(13)]),
                Answer(0x0043_d4d0, &[At(9)]),
                Answer(0x005c_25e0, &[Sample(14)]),
                Answer(0x0045_81c0, &[Sample(19)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(9, 4),
                Set32(Global(0x011d_a168), Sample(6)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Global(0x011d_a170), Zero),
                Set32(Global(0x011d_a0c0), Zero),
                Answer(0x0086_48a0, &[Sample(1)]),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0086_4980, &[Sample(4), Sample(7), Sample(8), Sample(13)]),
                Answer(0x0043_d4d0, &[At(9)]),
                Answer(0x005c_25e0, &[Sample(14)]),
                Answer(0x0045_81c0, &[Sample(19)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(9, 4),
                Region(15, 0x58),
                Set32(Global(0x011d_a168), Sample(6)),
                Set32(Member(9, 0), Zero),
                Set32(Global(0x011d_a170), Zero),
                Set32(Global(0x011d_a16c), Sample(12)),
                Set32(Global(0x011d_a0c0), At(15)),
                Answer(0x0086_48a0, &[Sample(1)]),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Zero]),
                Answer(0x0086_4980, &[Sample(4), Sample(7), Sample(8), Sample(13)]),
                Answer(0x0043_d4d0, &[At(9)]),
                Answer(0x005c_25e0, &[Sample(14)]),
                Answer(0x0070_0320, &[Sample(17)]),
                Answer(0x0045_8080, &[Sample(18)]),
                Answer(0x0045_81c0, &[Sample(19)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0079_4d30, framed::lovetestermenu_query_hardcore(Ptr) -> i32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x48), Bits(8)),
                    Answer(0x004b_71d0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4c),
                    Set32(Member(0, 0x48), Bits(0x8000_0008)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4c),
                    Set32(Member(0, 0x48), Bits(0x4000_0008)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4c),
                    Set32(Member(0, 0x48), Bits(4)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007a_a480,
        framed::messagemenu_initialize_globals()
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011d_a544), Zero),
                Set32(Global(0x011d_a4f4), Sample(8)),
                Answer(0x0084_54f0, &[Sample(7)]),
            ],
            &[
                Arguments(&[]),
                Region(1, 4),
                Region(4, 4),
                Set32(Global(0x011d_a544), Bits(2)),
                Set32(Member(1, 0), Zero),
                Set32(Member(4, 0), Bits(1)),
                Set32(Global(0x011d_a4f4), Sample(8)),
                Answer(0x006a_7ad0, &[At(1), At(4)]),
                Answer(0x007a_a500, &[Sample(6)]),
                Answer(0x0084_54f0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007a_a530,
        framed::message_menu_clear_message_queue_head()
    ))
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(2, 4),
                Set32(Global(0x011d_a4f4), Sample(1)),
                Set32(Member(2, 0), Zero),
                Answer(0x007a_92a0, &[Bits(1), Zero]),
                Answer(0x006a_7ad0, &[At(2)]),
                Answer(0x006b_f8f0, &[Sample(5)]),
                Answer(0x007a_8df0, &[Sample(7)]),
            ],
            &[
                Arguments(&[]),
                Answer(0x007a_92a0, &[Zero, Zero]),
                Answer(0x007a_8df0, &[Sample(7)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Set32(Global(0x011d_a4f4), Sample(1)),
                Set32(Member(2, 0), Bits(1)),
                Answer(0x007a_92a0, &[Bits(0x8000_0000), Zero]),
                Answer(0x006a_7ad0, &[At(2)]),
                Answer(0x007a_a500, &[Sample(4)]),
                Answer(0x006b_f8f0, &[Sample(5)]),
                Answer(0x007a_8df0, &[Sample(7)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Set32(Global(0x011d_a4f4), Sample(1)),
                Set32(Member(2, 0), Zero),
                Set32(Global(0x011d_a4f0), Zero),
                Answer(0x007a_92a0, &[Bits(0x8000_0000), Bits(1)]),
                Answer(0x006a_7ad0, &[At(2)]),
                Answer(0x006b_f8f0, &[Sample(5)]),
            ],
            &[
                Arguments(&[]),
                Region(2, 4),
                Set32(Global(0x011d_a4f4), Sample(1)),
                Set32(Member(2, 0), Zero),
                Set32(Global(0x011d_a4f0), Bits(1)),
                Answer(0x007a_92a0, &[Bits(0x8000_0000), Bits(1)]),
                Answer(0x006a_7ad0, &[At(2)]),
                Answer(0x006b_f8f0, &[Sample(5)]),
                Answer(0x007a_92e0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007a_f520,
        framed::race_sex_menu_validate_hair_option_list(Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x0040_6f60])
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Answer(0x007b_4210, &[Zero]),
                Answer(0x005f_0cc0, &[Zero]),
                Answer(0x0040_37b0, &[Sample(5)]),
                Answer(0x0040_3df0, &[Sample(6)]),
                Answer(0x0040_6f60, &[Sample(7)]),
                Answer(0x007b_3d50, &[Sample(8)]),
                Answer(0x0040_37d0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Answer(0x007b_4210, &[Zero]),
                Answer(0x005f_0cc0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Answer(0x007b_4210, &[Bits(1)]),
                Answer(0x005f_0cc0, &[Bits(1)]),
                Answer(0x007b_3dd0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007b_1ae0,
        framed::racesexmenu_invoke_player_node_getter(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Answer(0x0095_0bb0, &[Sample(2)]),
                Answer(0x0045_0b80, &[Sample(3), Sample(6)]),
                Answer(0x00b5_d9f0, &[Sample(4)]),
                Answer(0x0043_d410, &[Sample(5)]),
                Answer(0x00a5_9c60, &[Sample(7)]),
                Answer(0x004b_7210, &[Sample(8), Sample(10)]),
                Answer(0x0070_7af0, &[Bits(1), Sample(11)]),
                Answer(0x007f_d660, &[Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Answer(0x0095_0bb0, &[Sample(2)]),
                Answer(0x0045_0b80, &[Sample(3), Sample(6)]),
                Answer(0x00b5_d9f0, &[Sample(4)]),
                Answer(0x0043_d410, &[Sample(5)]),
                Answer(0x00a5_9c60, &[Sample(7)]),
                Answer(0x004b_7210, &[Sample(8)]),
                Answer(0x0070_7af0, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007b_3d50, framed::menu_option_list_insert_menu_option(Ptr, i32, u32, u32, u32) -> Ptr)).family(&LEAVES).with_paths(&[&[Arguments(&[Zero, Bits(0x8000_0000), Zero, Sample(3), Sample(4)]), Set32(Global(0x011d_a634),Bits(1))], &[Arguments(&[Zero, Bits(0x8000_0000), Bits(0x2000_0000), Sample(3), Sample(4)]), Region(5,0x7c), Set32(Global(0x011d_a634),At(5)), Set32(Member(5,0x78),Zero)], &[Arguments(&[At(0), Bits(0x8000_0000), Bits(0x2000_0000), Sample(3), Sample(4)]), Region(5,0x7c), Region(0,0x18), Set32(Global(0x011d_a634),At(5)), Set32(Member(5,0x78),Bits(0x2000_0000)), Set32(Member(0,0x14),Zero)], &[Arguments(&[At(0), Bits(0x8000_0000), Bits(0x2000_0000), Sample(3), Sample(4)]), Region(5,0x7c), Region(0,0x18), Set32(Global(0x011d_a634),At(5)), Set32(Member(5,0x78),Bits(0x2000_0000)), Set32(Member(0,0x14),Bits(0x8000_0000)), Set32(Member(0,0),Zero), Answer(0x007b_4650, &[Sample(11)])], &[Arguments(&[At(0), Bits(0x8000_0001), Bits(0x2000_0000), Sample(3), Sample(4)]), Region(5,0x7c), Region(0,0x18), Set32(Global(0x011d_a634),At(5)), Set32(Member(5,0x78),Bits(0x2000_0000)), Set32(Member(0,0x14),Bits(0x8000_0000)), Set32(Member(0,0),Bits(4)), Answer(0x007b_52d0, &[Zero]), Answer(0x007b_4650, &[Sample(11)])], &[Arguments(&[At(0), Bits(0x8000_0001), Bits(0x2000_0000), Sample(3), Sample(4)]), Region(5,0x7c), Region(0,0x18), Set32(Global(0x011d_a634),At(5)), Set32(Member(5,0x78),Bits(0x2000_0000)), Set32(Member(0,0x14),Bits(0x8000_0000)), Set32(Member(0,0),Bits(4)), Answer(0x007b_52d0, &[Bits(0x4000_0000), Zero]), Answer(0x007b_4650, &[Sample(11)])], &[Arguments(&[At(0), Bits(2), Bits(0x2000_0000), Sample(3), Sample(4)]), Region(5,0x7c), Region(0,0x18), Set32(Global(0x011d_a634),At(5)), Set32(Member(5,0x78),Bits(0x2000_0000)), Set32(Member(0,0x14),Bits(0x8000_0000)), Set32(Member(0,0),Bits(4)), Answer(0x007b_52d0, &[Bits(0xc000_0000), Bits(0x4000_0000)]), Answer(0x007b_4650, &[Sample(11)])]], false).run().assert_same();
    Diff::new(entry!(0x007c_b5b0, framed::startmenu_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Global(0x011d_e134), Sample(10)),
                    Set32(Global(0x011d_aac0), Sample(12)),
                    Answer(0x004a_4080, &[Bits(1)]),
                    Answer(0x0045_0410, &[Sample(3)]),
                    Answer(0x0077_e430, &[Sample(4)]),
                    Answer(0x0045_3a70, &[Sample(5)]),
                    Answer(0x0070_bc00, &[Sample(6)]),
                    Answer(0x0070_edf0, &[Zero]),
                    Answer(0x0085_1540, &[Sample(11)]),
                    Answer(0x004e_d900, &[Sample(13)]),
                    Answer(0x007c_b710, &[Sample(14)]),
                    Answer(0x007c_b7a0, &[Sample(15)]),
                    Answer(0x0045_cec0, &[Sample(16)]),
                    Answer(0x007d_7d30, &[Sample(17)]),
                    Answer(0x0076_43c0, &[Sample(18)]),
                    Answer(
                        0x007c_b560,
                        &[Sample(19), Sample(20), Sample(21), Sample(22)],
                    ),
                    Answer(0x00a1_c520, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Global(0x011d_e134), Sample(10)),
                    Set32(Global(0x011d_aac0), Sample(12)),
                    Answer(0x004a_4080, &[Zero]),
                    Answer(0x0045_3a70, &[Sample(5)]),
                    Answer(0x0070_bc00, &[Sample(6)]),
                    Answer(0x0070_edf0, &[Zero]),
                    Answer(0x0085_1540, &[Sample(11)]),
                    Answer(0x004e_d900, &[Sample(13)]),
                    Answer(0x007c_b710, &[Sample(14)]),
                    Answer(0x007c_b7a0, &[Sample(15)]),
                    Answer(0x0045_cec0, &[Sample(16)]),
                    Answer(0x007d_7d30, &[Sample(17)]),
                    Answer(0x0076_43c0, &[Sample(18)]),
                    Answer(
                        0x007c_b560,
                        &[Sample(19), Sample(20), Sample(21), Sample(22)],
                    ),
                    Answer(0x00a1_c520, &[Sample(23)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Global(0x011d_e134), Sample(10)),
                    Set32(Global(0x011d_aac0), Sample(12)),
                    Answer(0x004a_4080, &[Zero]),
                    Answer(0x0045_3a70, &[Sample(5)]),
                    Answer(0x0070_bc00, &[Sample(6)]),
                    Answer(0x0070_edf0, &[Bits(1)]),
                    Answer(0x0076_1460, &[Sample(8)]),
                    Answer(0x0083_0680, &[Sample(9)]),
                    Answer(0x0085_1540, &[Sample(11)]),
                    Answer(0x004e_d900, &[Sample(13)]),
                    Answer(0x007c_b710, &[Sample(14)]),
                    Answer(0x007c_b7a0, &[Sample(15)]),
                    Answer(0x0045_cec0, &[Sample(16)]),
                    Answer(0x007d_7d30, &[Sample(17)]),
                    Answer(0x0076_43c0, &[Sample(18)]),
                    Answer(
                        0x007c_b560,
                        &[Sample(19), Sample(20), Sample(21), Sample(22)],
                    ),
                    Answer(0x00a1_c520, &[Sample(23)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_3b60, framed::start_menu_prep_save_load(Ptr)))
        .goes_by_address(&[0x007d_8450])
        .goes_by_address(&[0x007d_7da0])
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1d4),
                    Set32(Global(0x0101_2054), Sample(8)),
                    Answer(0x007d_6e70, &[Bits(1)]),
                    Answer(0x007d_7da0, &[Sample(2)]),
                    Answer(0x0040_3df0, &[Sample(3), Sample(11)]),
                    Answer(0x00a0_1350, &[Sample(4), Sample(13)]),
                    Answer(0x0070_0320, &[Sample(6), Sample(15)]),
                    Answer(0x007d_8810, &[Sample(7)]),
                    Answer(0x007d_61e0, &[Sample(9), Sample(10)]),
                    Answer(0x0075_f6f0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000)]),
                    Answer(0x007d_6e70, &[Zero]),
                    Answer(0x007d_8450, &[Sample(17)]),
                    Answer(0x007d_3c70, &[Sample(18)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_007d4c50() {
    Diff::new(entry!(
        0x007d_4c50,
        framed::startmenu_invoke_close_message_menu(i32, i32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(u32::MAX), Zero, Sample(2), Sample(3)]),
                Set32(Global(0x011d_aac0), Sample(5)),
                Answer(0x00b0_08d0, &[Sample(7)]),
                Answer(0x00ec_acb2, &[Sample(8)]),
                Answer(0x0076_4430, &[Sample(9)]),
            ],
            &[
                Arguments(&[Zero, Sample(1), Sample(2), Sample(3)]),
                Set32(Global(0x011d_aac0), Sample(5)),
                Answer(0x00b0_08d0, &[Sample(7)]),
                Answer(0x00ec_acb2, &[Sample(8)]),
                Answer(0x0076_4430, &[Sample(9)]),
            ],
            &[
                Arguments(&[Bits(u32::MAX), Bits(u32::MAX), Sample(2), Sample(3)]),
                Set32(Global(0x011d_aac0), Sample(5)),
                Answer(0x0070_4000, &[Sample(4)]),
                Answer(0x007d_4bc0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_4ce0,
        framed::start_menu_display_option(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000), Zero]),
                Answer(0x007a_22d0, &[Zero]),
            ],
            &[Arguments(&[Sample(0), Zero, Zero])],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x24),
                Set32(Member(1, 0x14), Bits(0xa010_1041)),
                Set32(Member(1, 0x1c), Bits(2)),
                Set32(Member(1, 0x20), Bits(1)),
                Answer(0x007a_22d0, &[Bits(0x0008_0000)]),
                Answer(0x0070_0320, &[Sample(7), Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x2c),
                Set32(Member(1, 0x14), Bits(0xa010_1041)),
                Set32(Member(1, 0x1c), Bits(0x0020_0002)),
                Set32(Member(1, 0x20), Bits(1)),
                Set32(Member(1, 0x28), Bits(0x8808_0000)),
                Answer(0x007a_22d0, &[Bits(0x0008_0000)]),
                Answer(0x0070_0320, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x2c),
                Set32(Member(1, 0x14), Bits(0xa210_1041)),
                Set32(Member(1, 0x1c), Bits(0x0020_0002)),
                Set32(Member(1, 0x20), Bits(1)),
                Set32(Member(1, 0x28), Zero),
                Answer(0x007a_22d0, &[Bits(0x0008_0000)]),
                Answer(0x0070_0320, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x2c),
                Set32(Member(1, 0x14), Bits(0x6210_1041)),
                Set32(Member(1, 0x1c), Bits(0x0020_0002)),
                Set32(Member(1, 0x20), Bits(1)),
                Set32(Member(1, 0x28), Bits(1)),
                Answer(0x007a_22d0, &[Bits(0x0008_0000)]),
                Answer(0x0070_0320, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x2c),
                Region(8, 0x14),
                Set32(Member(1, 0x14), Bits(4)),
                Set32(Member(1, 0x1c), Bits(0x0020_0002)),
                Set32(Member(1, 0x20), Bits(0x8000_0001)),
                Set32(Member(1, 0x28), At(8)),
                Answer(0x007a_22d0, &[Bits(0x0008_0000)]),
                Answer(0x00a0_1350, &[Sample(10)]),
                Answer(0x0070_0320, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x2c),
                Region(8, 0x14),
                Set32(Member(1, 0x14), Bits(4)),
                Set32(Member(1, 0x1c), Zero),
                Set32(Member(1, 0x20), Bits(0x8000_0001)),
                Set32(Member(1, 0x28), At(8)),
                Answer(0x007a_22d0, &[Bits(0x0008_0000)]),
                Answer(0x00a0_1350, &[Sample(10)]),
                Answer(0x0070_0320, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x24),
                Set32(Member(1, 0x14), Zero),
                Set32(Member(1, 0x1c), Bits(2)),
                Set32(Member(1, 0x20), Bits(0x8000_0001)),
                Answer(0x007a_22d0, &[Bits(0x0008_0000)]),
                Answer(0x0070_0320, &[Sample(7), Sample(12)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x24),
                Set32(Member(1, 0x14), Bits(0x8000_0000)),
                Set32(Member(1, 0x1c), Bits(2)),
                Set32(Member(1, 0x20), Bits(0x8000_0001)),
                Answer(0x007a_22d0, &[Bits(0x0008_0000)]),
                Answer(0x0070_0320, &[Sample(7), Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_5f80,
        framed::start_menu_hide_options_container(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Set32(Global(0x0101_2054), Sample(4)),
                Answer(0x0070_0320, &[Sample(2), Sample(10), Sample(12)]),
                Answer(0x007d_74f0, &[Sample(3)]),
                Answer(0x007d_61e0, &[Sample(5)]),
                Answer(0x004a_4080, &[Bits(1)]),
                Answer(0x0073_14c0, &[Sample(7)]),
                Answer(0x0075_f6f0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Global(0x0101_2054), Sample(4)),
                Answer(0x0070_0320, &[Sample(2)]),
                Answer(0x007d_74f0, &[Sample(3)]),
                Answer(0x007d_61e0, &[Sample(5)]),
                Answer(0x004a_4080, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_67b0,
        framed::start_menu_initialize_save_load_list_item(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x0040_6f60])
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)])],
            &[Arguments(&[Bits(1), Zero])],
            &[
                Arguments(&[Bits(1), Bits(1)]),
                Answer(0x00a0_0940, &[Sample(2), Sample(22)]),
                Answer(0x00a0_1230, &[Zero]),
                Answer(0x0084_6af0, &[Zero]),
                Answer(0x0084_6ad0, &[Zero]),
                Answer(0x0084_6b10, &[Zero]),
                Answer(0x0040_37b0, &[Sample(13)]),
                Answer(0x007d_6950, &[Sample(14)]),
                Answer(0x0040_6f60, &[Sample(15)]),
                Answer(0x00a0_1350, &[Sample(16), Sample(21)]),
                Answer(0x0040_37d0, &[Sample(17)]),
                Answer(0x0084_6b30, &[Zero]),
                Answer(0x007d_6970, &[Sample(20)]),
                Answer(0x0070_0320, &[Sample(23)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(1)]),
                Answer(0x00a0_0940, &[Sample(2)]),
                Answer(0x00a0_1230, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(1)]),
                Answer(0x00a0_0940, &[Sample(2), Sample(22)]),
                Answer(0x00a0_1230, &[Zero]),
                Answer(0x0084_6af0, &[Bits(1)]),
                Answer(0x0040_3df0, &[Sample(5)]),
                Answer(0x00a0_1350, &[Sample(6), Sample(21)]),
                Answer(0x0084_6b30, &[Zero]),
                Answer(0x007d_6970, &[Sample(20)]),
                Answer(0x0070_0320, &[Sample(23)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(1)]),
                Answer(0x00a0_0940, &[Sample(2), Sample(22)]),
                Answer(0x00a0_1230, &[Zero]),
                Answer(0x0084_6af0, &[Zero]),
                Answer(0x0084_6ad0, &[Bits(1)]),
                Answer(0x0040_3df0, &[Sample(8)]),
                Answer(0x00a0_1350, &[Sample(9), Sample(21)]),
                Answer(0x0084_6b30, &[Zero]),
                Answer(0x007d_6970, &[Sample(20)]),
                Answer(0x0070_0320, &[Sample(23)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(1)]),
                Answer(0x00a0_0940, &[Sample(2), Sample(22)]),
                Answer(0x00a0_1230, &[Zero]),
                Answer(0x0084_6af0, &[Zero]),
                Answer(0x0084_6ad0, &[Zero]),
                Answer(0x0084_6b10, &[Bits(1)]),
                Answer(0x0040_3df0, &[Sample(11)]),
                Answer(0x00a0_1350, &[Sample(12), Sample(21)]),
                Answer(0x0084_6b30, &[Zero]),
                Answer(0x007d_6970, &[Sample(20)]),
                Answer(0x0070_0320, &[Sample(23)]),
            ],
            &[
                Arguments(&[Bits(1), Bits(1)]),
                Answer(0x00a0_0940, &[Sample(2), Sample(22)]),
                Answer(0x00a0_1230, &[Zero]),
                Answer(0x0084_6af0, &[Zero]),
                Answer(0x0084_6ad0, &[Bits(1)]),
                Answer(0x0040_3df0, &[Sample(8), Sample(19)]),
                Answer(0x00a0_1350, &[Sample(9), Sample(21)]),
                Answer(0x0084_6b30, &[Bits(1)]),
                Answer(0x0070_0320, &[Sample(23)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_6c90, framed::start_menu_end_credits(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x004a_4080, &[Bits(1)])],
                &[
                    Arguments(&[Sample(0)]),
                    Set8(Global(0x011d_aacd), Sample(10)),
                    Set32(Global(0x011c_3f3c), Sample(11)),
                    Answer(0x004a_4080, &[Zero]),
                    Answer(0x0083_0750, &[Zero]),
                    Answer(0x0075_f6f0, &[Sample(8), Sample(9)]),
                    Answer(0x0046_dce0, &[Sample(12)]),
                    Answer(0x0078_cfc0, &[Sample(13)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Set8(Global(0x011d_aacd), Sample(10)),
                    Set32(Global(0x011c_3f3c), Sample(11)),
                    Answer(0x004a_4080, &[Zero]),
                    Answer(0x0083_0750, &[Bits(1)]),
                    Answer(0x0040_3d30, &[Sample(3)]),
                    Answer(0x0040_6d00, &[Sample(4)]),
                    Answer(0x0076_1460, &[Sample(5)]),
                    Answer(0x0083_00c0, &[Sample(6)]),
                    Answer(0x0083_04c0, &[Sample(7)]),
                    Answer(0x0075_f6f0, &[Sample(8), Sample(9)]),
                    Answer(0x0046_dce0, &[Sample(12)]),
                    Answer(0x0078_cfc0, &[Sample(13)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_9e80,
        framed::startmenu_invoke_array_element_destroy(Ptr, u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x005a_a3f0, &[Sample(3), Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_a1a0,
        framed::start_menu_invoke_place(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Sample(1), Zero])],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Bits(1)]),
                Answer(0x007d_a240, &[Sample(4), Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(2)]),
                Answer(0x006e_6da0, &[Bits(1), Zero]),
                Answer(0x007d_a240, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007e_5540, framed::surgerymenu_get_limit(Ptr, i32) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Bits(0x4000_0000)])],
                &[Arguments(&[Sample(0), Zero])],
                &[Arguments(&[Sample(0), Bits(0x60)])],
                &[Arguments(&[Sample(0), Bits(0x40)])],
                &[Arguments(&[Sample(0), Bits(0x20)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007e_71b0,
        framed::trait_menu_update_point_counter(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Member(0, 0x50), Bits(0xffff_fffe)),
                Set32(Member(0, 0x4c), Bits(0xffff_fffd)),
                Answer(0x0040_3df0, &[Sample(3)]),
                Answer(0x0040_6d00, &[Sample(4)]),
                Answer(0x00a0_1350, &[Sample(6)]),
                Answer(0x0070_0320, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x54),
                Set32(Member(0, 0x50), Zero),
                Set32(Member(0, 0x4c), Bits(0xffff_fffd)),
                Answer(0x0040_3df0, &[Sample(3)]),
                Answer(0x0040_6d00, &[Sample(4)]),
                Answer(0x00a0_1350, &[Sample(6)]),
                Answer(0x0070_0320, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_7ce0, framed::fo_pipboy_manager_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0070_5ea0, &[Bits(1)]),
                    Answer(0x0070_3610, &[Sample(3)]),
                    Answer(0x0048_3710, &[Sample(4)]),
                    Answer(0x00ec_5fce, &[Sample(5), Sample(6), Sample(7)]),
                    Answer(0x0045_cec0, &[Sample(8), Sample(9), Sample(10), Sample(11)]),
                    Answer(0x007f_ad10, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0070_5ea0, &[Zero]),
                    Answer(0x0048_3710, &[Sample(4)]),
                    Answer(0x00ec_5fce, &[Sample(5), Sample(6), Sample(7)]),
                    Answer(0x0045_cec0, &[Sample(8), Sample(9), Sample(10), Sample(11)]),
                    Answer(0x007f_ad10, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_7f40,
        framed::fo_pipboy_manager_reset_colors(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0041_4430, &[Sample(1)]),
                Answer(0x0071_8b60, &[Sample(2)]),
                Answer(0x0071_9060, &[Bits(1)]),
                Answer(0x007f_7fe0, &[Sample(4)]),
                Answer(0x007f_7fb0, &[Sample(5)]),
                Answer(0x007f_9840, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0041_4430, &[Sample(1)]),
                Answer(0x0071_8b60, &[Sample(2)]),
                Answer(0x0071_9060, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_8010,
        framed::fo_pipboy_manager_on_menu_open(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0097_4d90, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Region(15, 4),
                Region(17, 4),
                Set8(Global(0x011d_890a), Sample(4)),
                Set8(Global(0x011d_b378), Sample(5)),
                Set32(Global(0x0101_6248), Sample(14)),
                Answer(0x0097_4d90, &[Bits(0x80)]),
                Answer(0x007f_a8d0, &[Sample(2)]),
                Answer(0x007f_7f40, &[Sample(3)]),
                Answer(0x0070_2c80, &[Sample(6)]),
                Answer(0x00ad_88f0, &[Sample(7)]),
                Answer(0x00ad_8d10, &[Sample(8)]),
                Answer(0x0045_3a70, &[Sample(9)]),
                Answer(0x00ad_7550, &[Sample(10)]),
                Answer(0x0041_8900, &[Sample(11)]),
                Answer(0x0048_3710, &[Sample(12)]),
                Answer(0x00ad_8830, &[Sample(13)]),
                Answer(0x0040_3e20, &[At(15), At(17)]),
                Answer(0x007f_b150, &[Sample(19)]),
                Answer(0x007f_b040, &[Sample(20)]),
                Answer(0x005d_2860, &[Sample(21)]),
                Answer(0x0052_9c90, &[Sample(22)]),
                Answer(0x007f_8160, &[Sample(23)]),
                Answer(0x004d_e8c0, &[Sample(24)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_a010,
        framed::fopipboymanager_invoke_pipboy_state(Ptr, u32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)]), Answer(0x0097_4d90, &[Zero])],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x100),
                Set32(Member(0, 0xf4), Bits(1)),
                Set32(Member(0, 0xf8), Bits(1)),
                Set32(Member(0, 0xfc), Bits(1)),
                Answer(0x0097_4d90, &[Bits(2)]),
                Answer(0x0045_0f90, &[Sample(4), Sample(6), Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x100),
                Set32(Member(0, 0xf4), Zero),
                Set32(Member(0, 0xf8), Bits(1)),
                Set32(Member(0, 0xfc), Bits(1)),
                Answer(0x0097_4d90, &[Bits(2)]),
                Answer(0x0045_0f90, &[Sample(6), Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x104),
                Set32(Member(0, 0xf4), Zero),
                Set32(Member(0, 0xf8), Bits(1)),
                Set32(Member(0, 0xfc), Bits(1)),
                Set32(Member(0, 0x100), Bits(1)),
                Answer(0x0097_4d90, &[Bits(2)]),
                Answer(0x0045_0f90, &[Sample(6), Sample(8), Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x104),
                Set32(Member(0, 0xf4), Zero),
                Set32(Member(0, 0xf8), Bits(1)),
                Set32(Member(0, 0xfc), Bits(1)),
                Set32(Member(0, 0x100), Zero),
                Answer(0x0097_4d90, &[Bits(2)]),
                Answer(0x0045_0f90, &[Sample(6), Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_e950,
        framed::forendered_menu_race_sex_light_button(Ptr, u32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xf8),
                Set32(Member(0, 0xe8), Bits(1)),
                Set32(Member(0, 0xec), Bits(1)),
                Set32(Member(0, 0xf0), Bits(1)),
                Set32(Member(0, 0xf4), Bits(1)),
                Answer(0x0045_0f90, &[Sample(3), Sample(5), Sample(7), Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xf8),
                Set32(Member(0, 0xe8), Zero),
                Set32(Member(0, 0xec), Bits(1)),
                Set32(Member(0, 0xf0), Bits(1)),
                Set32(Member(0, 0xf4), Bits(1)),
                Answer(0x0045_0f90, &[Sample(5), Sample(7), Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_00714f70() {
    Diff::new(entry!(0x0071_4f70, framed::interface_manager_get_enter_stack(Ptr, u32) -> u32))
        .family(&INTERFACE)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x128)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_8020, framed::hacking_menu_clear_entry(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x118),
                Answer(0x0075_9f20, &[Sample(1)]),
                Answer(0x0070_0320, &[Sample(3), Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0077_8a90,
        framed::hud_main_menu_display_water_health(i32, u32, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Bits(4), Bits(8)]),
            Region(4, 0x4c),
            Set32(Global(0x011d_96c0), At(4)),
            Answer(0x00ec_623a, &[Sample(3)]),
            Answer(0x00a0_1350, &[Sample(6), Sample(9)]),
            Answer(0x0040_3df0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_5150, framed::levelupmenu_is_true_ov2(Ptr, u32) -> bool))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0068_0c60, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x007a_b000, framed::messagemenu_query_frame_bytes(u32, u32, u32, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x007a_b230, &[Sample(4)]),
            Answer(0x007a_b050, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007c_fd20,
        framed::start_menu_update_can_load_status(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x1d4),
            Answer(0x0070_0320, &[Sample(3), Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_68a0,
        framed::vatsmenu_invoke_convert_4_a3_e00(u32, u32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x004a_3e00, &[Sample(2)]),
            Answer(0x004a_3f90, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_007181d0() {
    Diff::new(entry!(
        0x0071_81d0,
        framed::interface_manager_enter_rendered_menu(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x170),
                Set32(Member(0, 0x16c), Bits(1)),
                Answer(0x0097_4d90, &[Bits(1)]),
                Slot(1, 0x30, &[Sample(4)]),
                Answer(0x0096_11e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x170),
                Set32(Member(0, 0x16c), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x170),
                Set32(Member(0, 0x16c), Zero),
                Answer(0x0097_4d90, &[Zero]),
                Slot(1, 0x24, &[Sample(3)]),
                Slot(1, 0x30, &[Sample(4)]),
                Answer(0x0096_11e0, &[Bits(0x0200_0000), Sample(7)]),
                Answer(0x0070_0320, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x170),
                Region(9, 4),
                Set32(Member(0, 0x16c), At(9)),
                Answer(0x007f_ae70, &[Sample(10)]),
                Slot(9, 0x34, &[Sample(11)]),
                Answer(0x0070_4370, &[Bits(0x3439_0000)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x170),
                Region(9, 4),
                Set32(Member(0, 0x16c), At(9)),
                Answer(0x007f_ae70, &[Sample(10)]),
                Slot(9, 0x34, &[Sample(11)]),
                Answer(0x0070_4370, &[Bits(0xb439_0000)]),
                Answer(0x0071_82b0, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0071_9010, framed::interfacemanager_destruct(Ptr)))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Answer(0x0076_b610, &[Bits(1)])],
                &[
                    Arguments(&[Sample(0)]),
                    Region(2, 4),
                    Answer(0x0076_b610, &[Zero, Zero, Bits(1)]),
                    Answer(0x007b_5390, &[At(2), Zero]),
                    Slot(2, 0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0073_b0f0,
        framed::book_menu_do_click(Ptr, i32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(0x1f), Sample(2)]),
                Answer(0x0073_b480, &[Sample(3)]),
            ],
            &[Arguments(&[Zero, Bits(0x8000_001f), Sample(2)])],
            &[
                Arguments(&[At(0), Bits(0x20), Sample(2)]),
                Region(0, 0x34),
                Region(7, 4),
                Set32(Global(0x011d_ea3c), At(7)),
                Answer(0x005d_43c0, &[Sample(5)]),
                Answer(0x0041_8770, &[Sample(6)]),
                Slot(7, 0x3d0, &[Sample(8)]),
                Answer(0x0073_b480, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0075_d430, framed::container_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0xb), Sample(2)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Zero),
                Set32(Member(0, 0x24), Zero),
            ],
            &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x84)],
            &[
                Arguments(&[At(0), Bits(0xb), Sample(2)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Zero),
                Set32(Member(0, 0x24), Bits(1)),
                Slot(0, 0xc, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xa), Sample(2)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Zero),
                Answer(0x0075_b750, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0076_40a0, framed::dialog_menu_service_end(u32)))
        .with_paths(
            &[
                &[Arguments(&[Bits(1)]), Set32(Global(0x011d_9510), Zero)],
                &[
                    Arguments(&[Zero]),
                    Region(1, 0x139),
                    Set32(Global(0x011d_9510), At(1)),
                    Answer(0x00a1_db20, &[Sample(14)]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Region(1, 0x139),
                    Region(4, 0x7d),
                    Set32(Global(0x011d_9510), At(1)),
                    Set32(Global(0x011d_ea3c), Sample(3)),
                    Set32(Member(1, 0x80), At(4)),
                    Answer(0x0061_a720, &[Sample(5)]),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x0061_9d00, &[Sample(7)]),
                    Answer(0x0083_db00, &[Zero]),
                    Answer(0x0083_e0c0, &[Sample(9)]),
                    Answer(0x0083_e170, &[Sample(10)]),
                    Slot(4, 0x264, &[Sample(11)]),
                    Answer(0x00a1_db20, &[Sample(14)]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Region(1, 0x139),
                    Region(4, 0x7d),
                    Set32(Global(0x011d_9510), At(1)),
                    Set32(Global(0x011d_ea3c), Sample(3)),
                    Set32(Member(1, 0x80), At(4)),
                    Answer(0x0061_a720, &[Sample(5)]),
                    Answer(0x0040_1000, &[Zero]),
                    Answer(0x0083_e0c0, &[Sample(9)]),
                    Answer(0x0083_e170, &[Sample(10)]),
                    Slot(4, 0x264, &[Sample(11)]),
                    Answer(0x00a1_db20, &[Sample(14)]),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Region(1, 0x139),
                    Region(4, 0x7d),
                    Set32(Global(0x011d_9510), At(1)),
                    Set32(Global(0x011d_ea3c), Sample(3)),
                    Set32(Member(1, 0x80), At(4)),
                    Answer(0x0061_a720, &[Sample(5)]),
                    Answer(0x0040_1000, &[Bits(0x8000_0000)]),
                    Answer(0x0061_9d00, &[Sample(7)]),
                    Answer(0x0083_db00, &[Bits(1)]),
                    Answer(0x0083_e0c0, &[Sample(9)]),
                    Answer(0x0083_e170, &[Sample(10)]),
                    Slot(4, 0x264, &[Sample(11)]),
                    Answer(0x0042_5ff0, &[Sample(13)]),
                    Answer(0x00a1_db20, &[Sample(14)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_f2f0, framed::hudmainmenu_invoke_global(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Bits(1)]), Set32(Global(0x011d_96c0), Zero)],
                &[
                    Arguments(&[Bits(1)]),
                    Set32(Global(0x011d_96c0), Bits(0x80)),
                    Set32(Global(0x011d_9770), Zero),
                ],
                &[
                    Arguments(&[Bits(1)]),
                    Set32(Global(0x011d_96c0), Bits(0x80)),
                    Set32(Global(0x011d_9770), Bits(0x8000_0000)),
                    Answer(0x0077_f270, &[Sample(3)]),
                    Answer(0x0048_cee0, &[Zero]),
                ],
                &[
                    Arguments(&[Zero]),
                    Set32(Global(0x011d_96c0), Bits(0x80)),
                    Set32(Global(0x011d_9770), Bits(0x8000_0000)),
                    Answer(0x0077_f270, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Set32(Global(0x011d_96c0), Bits(0x80)),
                    Set32(Global(0x011d_9770), At(2)),
                    Set32(Global(0x011c_3b3c), Sample(6)),
                    Answer(0x0077_f270, &[Sample(3)]),
                    Answer(0x0048_cee0, &[Bits(0x1000_0000)]),
                    Slot(0, 0x14, &[Sample(5)]),
                    Answer(0x0044_7080, &[Sample(7)]),
                    Slot(2, 0xdc, &[Sample(8)]),
                    Answer(0x0045_0f90, &[Sample(9)]),
                    Answer(0x0043_d410, &[Sample(10)]),
                    Answer(0x00a5_9c60, &[Sample(11)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_6110, framed::level_up_menu_do_gamepad_up_event(Ptr, u32, u32) -> u8))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero, Sample(2)])],
                &[
                    Arguments(&[At(0), Bits(0xb), Sample(2)]),
                    Region(0, 0x4c),
                    Answer(0x00a0_1230, &[Bits(1)]),
                    Answer(0x0070_6f30, &[Sample(5)]),
                    Slot(0, 0xc, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xb), Sample(2)]),
                    Region(0, 0x4c),
                    Answer(0x00a0_1230, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007c_a530,
        framed::specialbookmenu_invoke_special_book_menu(u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x1b4),
                Region(0, 8),
                Region(4, 4),
                Set32(Global(0x011d_aa38), At(1)),
                Set32(Member(1, 0x58), Zero),
                Set32(Member(0, 4), At(4)),
                Answer(0x0079_4d80, &[Bits(0xffff_fffd)]),
                Slot(4, 0xfc, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x5c),
                Region(0, 8),
                Set32(Global(0x011d_aa38), At(1)),
                Set32(Member(1, 0x58), Zero),
                Set32(Member(0, 4), Bits(0x3434_0000)),
                Answer(0x0079_4d80, &[Bits(0x7fff_fffd)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x1b8),
                Region(0, 8),
                Region(4, 4),
                Set32(Global(0x011d_aa38), At(1)),
                Set32(Member(1, 0x58), Bits(0x2a00_4502)),
                Set32(Member(0, 4), At(4)),
                Answer(0x0079_4d80, &[Bits(0x2a00_4501)]),
                Slot(4, 0xf0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x1bc),
                Region(0, 8),
                Region(4, 4),
                Set32(Global(0x011d_aa38), At(1)),
                Set32(Member(1, 0x58), Bits(0x2a00_4501)),
                Set32(Member(0, 4), At(4)),
                Answer(0x0079_4d80, &[Bits(0x2a00_4501)]),
                Slot(4, 0xf0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_007182b0() {
    Diff::new(entry!(
        0x0071_82b0,
        framed::interfacemanager_update_record(u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0045_38a0, &[Sample(1)]),
            Answer(0x004e_d8c0, &[Sample(2)]),
            Answer(0x0045_38c0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_7a50, framed::computers_menu_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_9334), Sample(2)),
                Answer(0x0075_9780, &[Sample(3)]),
                Answer(0x0047_0470, &[Sample(4)]),
                Answer(0x00ad_88f0, &[Sample(5), Sample(7), Sample(9)]),
                Answer(0x00ad_8d10, &[Sample(6), Sample(8), Sample(10)]),
                Answer(0x0071_8b60, &[Sample(11)]),
                Answer(0x0071_90e0, &[Sample(12)]),
                Answer(0x00ec_5fce, &[Sample(13)]),
                Answer(0x0040_37d0, &[Sample(14)]),
                Answer(0x0046_ffb0, &[Sample(15)]),
                Answer(0x0075_a060, &[Sample(16)]),
                Answer(0x00a1_c520, &[Sample(17)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_b0d0, framed::container_menu_container_menu(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xfc),
                Set32(Global(0x011d_93fc), Sample(7)),
                Answer(0x00a1_c4a0, &[Sample(1)]),
                Answer(0x0096_a2d0, &[Sample(3)]),
                Answer(0x0073_0810, &[Sample(4), Sample(5)]),
                Answer(0x0041_a250, &[Sample(6)]),
                Answer(0x0057_bd10, &[Sample(15)]),
                Answer(0x0041_8900, &[Sample(16)]),
                Answer(0x0048_3710, &[Sample(17)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0076_7ff0,
        framed::hacking_menu_do_leave(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x1d9),
            Answer(0x0076_8020, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0076_ad50,
        framed::hacking_menu_make_guess_block(Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x0040_6f60])
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x180),
            Set32(Global(0x011d_95b8), Sample(2)),
            Answer(0x00a1_ddb0, &[Sample(3)]),
            Answer(0x0071_5c60, &[Sample(5)]),
            Answer(0x004e_d8c0, &[Sample(6)]),
            Answer(0x0040_37b0, &[Sample(7)]),
            Answer(0x0070_0300, &[Sample(8)]),
            Answer(0x0040_6f60, &[Sample(9)]),
            Answer(0x0070_7e10, &[Sample(10)]),
            Answer(0x0040_37d0, &[Sample(11)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0076_b240,
        framed::hackingmenu_update_strlen(Ptr, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0044_a670, &[Sample(2)]),
            Answer(0x0040_1000, &[Sample(3)]),
            Answer(0x0040_6d30, &[Sample(4)]),
            Answer(0x005a_e3d0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0078_1b10,
        framed::inventory_menu_clear_current_item(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x84),
            Region(11, 4),
            Set32(Global(0x011d_9ea8), Sample(1)),
            Answer(0x0070_0320, &[Sample(3), Sample(9), Sample(13)]),
            Answer(0x00a0_12d0, &[Sample(5), Sample(7)]),
            Answer(0x0073_ac90, &[At(11)]),
            Answer(0x0078_1680, &[Sample(14)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_7950, framed::levelupmenu_update_in_order(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 0x14),
                Region(3, 0x24),
                Set32(Member(0, 4), At(3)),
                Answer(0x0078_81d0, &[Bits(0x3333_3334)]),
                Answer(0x0078_8260, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x007a_afe0, framed::messagemenu_update_std_string_find_chars(u32, u32, u32) -> u32),
    )
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0051_03d0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007a_b050, framed::messagemenu_update_allocator_copy(u32, u32, u32, u32, u32) -> u32)).family(&INTERFACE).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Answer(0x0065_de30, &[Sample(5)]), Answer(0x0044_a7b0, &[Sample(6)]), Answer(0x0044_a730, &[Sample(7)]), Answer(0x0044_a580, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(0x007a_c9f0, framed::fo_rendered_menu_race_sex_construct(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x007f_aa20, &[Sample(1)]),
                Answer(0x00ec_782f, &[Sample(3), Sample(4)]),
                Answer(
                    0x0063_3c90,
                    &[
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                        Sample(9),
                        Sample(10),
                    ],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007b_5180,
        framed::race_sex_menu_choose_default_preset(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc8),
            Answer(0x007a_f610, &[Sample(1)]),
            Answer(0x007b_4210, &[Sample(3)]),
            Answer(0x007b_3840, &[Sample(5)]),
            Answer(0x007b_3760, &[Sample(6)]),
            Answer(0x007b_4b50, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007c_56e0, framed::slotmachinemenu_update_random(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xf4),
                Answer(0x0094_4460, &[Bits(4), Bits(8), Bits(0xc)]),
                Answer(0x007c_5760, &[Sample(14)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007f_7e00,
        framed::fo_pipboy_manager_update_ni_pointer_assign(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x130),
            Answer(
                0x0066_b0d0,
                &[
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Sample(10),
                    Sample(11),
                    Sample(12),
                    Sample(16),
                    Sample(17),
                    Sample(18),
                    Sample(22),
                ],
            ),
            Answer(0x007f_adf0, &[Sample(23)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_ad10, framed::fo_rendered_menu_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x007f_adf0, &[Sample(2)]),
                Answer(
                    0x0045_cec0,
                    &[
                        Sample(3),
                        Sample(4),
                        Sample(5),
                        Sample(6),
                        Sample(7),
                        Sample(8),
                        Sample(9),
                        Sample(10),
                        Sample(11),
                    ],
                ),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_adf0, framed::fo_rendered_menu_clear(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x29),
                Answer(0x007f_c6f0, &[Sample(1)]),
                Answer(
                    0x0066_b0d0,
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
}

#[test]
fn writes_from_007feb40() {
    Diff::new(entry!(0x007f_eb40, framed::get_count(Ptr, u32) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0xd0), Region(1, 0x10)]],
            false,
        )
        .run()
        .assert_same();
}
