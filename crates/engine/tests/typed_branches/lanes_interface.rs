use super::*;
use engine_typed::interface::{lanes, INTERFACE};

#[test]
fn slots_from_00715ec0() {
    Diff::new(entry!(
        0x0071_5ec0,
        lanes::interface_manager_toggle_safe_zone(Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(3)]),
                Region(0, 0xbc),
                Region(2, 4),
                Set32(Member(0, 0xb8), At(2)),
                Slot(2, 0, &[Sample(4)]),
                Answer(0x0058_6150, &[Sample(5)]),
                Answer(0x00a0_1b00, &[Bits(1)]),
                Answer(0x0070_0320, &[Sample(7)]),
                Answer(0x0056_c7f0, &[Sample(8)]),
                Answer(0x0071_2450, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(3)]),
                Region(0, 0xbc),
                Set32(Member(0, 0xb8), Zero),
                Answer(0x0058_6150, &[Sample(5)]),
                Answer(0x00a0_1b00, &[Bits(1)]),
                Answer(0x0070_0320, &[Sample(7)]),
                Answer(0x0056_c7f0, &[Sample(8)]),
                Answer(0x0071_2450, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Bits(2)]),
                Region(0, 0xbc),
                Region(2, 4),
                Set32(Member(0, 0xb8), At(2)),
                Answer(0x00a0_1230, &[Sample(3)]),
                Slot(2, 0, &[Sample(10)]),
            ],
        ],
        true,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0075_d510, lanes::containermenu_test_player_test(Ptr, u32, u32, u32) -> bool),
    )
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(1), Bits(1)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(1), Bits(1)]),
                Region(0, 0xfc),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(1), Bits(1)]),
                Region(0, 0xfc),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Zero, Bits(1)]),
                Region(0, 0xfc),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0049_97b0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero, At(3)]),
                Region(0, 0xfc),
                Region(3, 4),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0049_97b0, &[Bits(0x80)]),
                Slot(3, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero, At(3)]),
                Region(0, 0xfc),
                Region(3, 4),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0049_97b0, &[Bits(0x80)]),
                Slot(3, 0x100, &[Bits(0x80)]),
                Slot(3, 0x22c, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero, At(3)]),
                Region(0, 0xfc),
                Region(3, 4),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0049_97b0, &[Bits(0x80)]),
                Slot(3, 0x100, &[Bits(0x80)]),
                Slot(3, 0x22c, &[Zero]),
                Slot(3, 0x1a0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, At(3)]),
                Region(0, 0xfc),
                Region(3, 4),
                Region(1, 0xc),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Answer(0x0049_97b0, &[Bits(0x80)]),
                Slot(3, 0x100, &[Bits(0x80)]),
                Slot(3, 0x22c, &[Zero]),
                Slot(3, 0x1a0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0xa8)]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, At(3)]),
                Region(0, 0xfc),
                Region(3, 4),
                Region(1, 0xc),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x7c), Bits(1)),
                Set32(Member(0, 0x78), Bits(1)),
                Answer(0x0049_97b0, &[Bits(0x80)]),
                Slot(3, 0x100, &[Bits(0x80)]),
                Slot(3, 0x22c, &[Zero]),
                Slot(3, 0x1a0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x28)]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, At(3)]),
                Region(0, 0xfc),
                Region(3, 4),
                Region(1, 0xc),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x7c), Zero),
                Set32(Member(0, 0x78), Zero),
                Answer(0x0049_97b0, &[Bits(0x80)]),
                Slot(3, 0x100, &[Bits(0x80), Bits(1)]),
                Slot(3, 0x22c, &[Zero]),
                Slot(3, 0x1a0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x28)]),
                Answer(0x0087_f3d0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, At(3)]),
                Region(0, 0xfc),
                Region(3, 4),
                Region(1, 0xc),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x7c), Zero),
                Set32(Member(0, 0x78), Zero),
                Answer(0x0049_97b0, &[Bits(0x80)]),
                Slot(3, 0x100, &[Bits(0x80), Zero]),
                Slot(3, 0x22c, &[Zero]),
                Slot(3, 0x1a0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x28)]),
                Answer(0x004c_0bf0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, At(3)]),
                Region(0, 0xfc),
                Region(3, 0x6c),
                Region(1, 0xc),
                Region(17, 4),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x7c), Zero),
                Set32(Member(0, 0x78), Zero),
                Set32(Member(3, 0x68), At(17)),
                Answer(0x0049_97b0, &[Bits(0x80)]),
                Slot(3, 0x100, &[Bits(0x80), Bits(0x80)]),
                Slot(3, 0x22c, &[Zero]),
                Slot(3, 0x1a0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x28)]),
                Answer(0x0087_f3d0, &[Zero]),
                Slot(17, 0x388, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, At(3)]),
                Region(0, 0xfc),
                Region(3, 0x6c),
                Region(1, 0xc),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x7c), Zero),
                Set32(Member(0, 0x78), Zero),
                Set32(Member(3, 0x68), Zero),
                Answer(0x0049_97b0, &[Bits(0x80)]),
                Slot(3, 0x100, &[Bits(0x80), Bits(0x80)]),
                Slot(3, 0x22c, &[Zero]),
                Slot(3, 0x1a0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x28)]),
                Answer(0x0087_f3d0, &[Zero]),
                Answer(0x004c_0bf0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, At(3)]),
                Region(0, 0xfc),
                Region(3, 0x6c),
                Region(1, 0xc),
                Region(17, 4),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x7c), Zero),
                Set32(Member(0, 0x78), Zero),
                Set32(Member(3, 0x68), At(17)),
                Answer(0x0049_97b0, &[Bits(0x80)]),
                Slot(3, 0x100, &[Bits(0x80), Bits(0x80)]),
                Slot(3, 0x22c, &[Zero]),
                Slot(3, 0x1a0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x28)]),
                Answer(0x0087_f3d0, &[Zero]),
                Slot(17, 0x388, &[Zero]),
                Answer(0x004c_0bf0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, At(3)]),
                Region(0, 0xfc),
                Region(3, 0x6c),
                Region(1, 0xc),
                Region(17, 4),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x7c), Zero),
                Set32(Member(0, 0x78), Zero),
                Set32(Member(3, 0x68), At(17)),
                Answer(0x0049_97b0, &[Bits(0x80)]),
                Slot(3, 0x100, &[Bits(0x80), Bits(0x80)]),
                Slot(3, 0x22c, &[Zero]),
                Slot(3, 0x1a0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x28)]),
                Answer(0x0087_f3d0, &[Zero]),
                Slot(17, 0x388, &[Zero]),
                Answer(0x004c_0bf0, &[Bits(1)]),
                Answer(0x0052_5a90, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero, At(3)]),
                Region(0, 0xfc),
                Region(3, 0x6c),
                Region(1, 0xc),
                Region(17, 4),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0xf8), Bits(0x3430_0098)),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x7c), Zero),
                Set32(Member(0, 0x78), Zero),
                Set32(Member(3, 0x68), At(17)),
                Answer(0x0049_97b0, &[Bits(0x80)]),
                Slot(3, 0x100, &[Bits(0x80), Bits(0x80)]),
                Slot(3, 0x22c, &[Zero]),
                Slot(3, 0x1a0, &[Zero]),
                Answer(0x0040_1170, &[Bits(0x28)]),
                Answer(0x0087_f3d0, &[Zero]),
                Slot(17, 0x388, &[Zero]),
                Answer(0x004c_0bf0, &[Bits(1)]),
                Answer(0x0052_5a90, &[Bits(1), Sample(21)]),
                Answer(0x004f_d4f0, &[Sample(22)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_d5a0, lanes::loading_menu_get_player_level_progress() -> f32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(2, 4),
                    Set32(Global(0x011d_ea3c), Zero),
                    Set32(Member(2, 0), Bits(0x8000_0001)),
                    Answer(0x0087_f9f0, &[Zero]),
                    Answer(0x0043_d4d0, &[At(2)]),
                ],
                &[
                    Arguments(&[]),
                    Region(2, 4),
                    Region(0, 0xa8),
                    Set32(Global(0x011d_ea3c), At(0)),
                    Set32(Member(2, 0), Bits(1)),
                    Answer(0x0087_f9f0, &[Zero, Sample(4)]),
                    Answer(0x0043_d4d0, &[At(2)]),
                    Answer(0x0064_8b50, &[Zero, Sample(6)]),
                    SlotAt(Member(0, 0xa4), 128, 0xc, &[Zero]),
                ],
                &[
                    Arguments(&[]),
                    Region(2, 4),
                    Region(0, 0xa8),
                    Set32(Global(0x011d_ea3c), At(0)),
                    Set32(Member(2, 0), Bits(1)),
                    Answer(0x0087_f9f0, &[Zero, Sample(4)]),
                    Answer(0x0043_d4d0, &[At(2)]),
                    Answer(0x0064_8b50, &[Bits(0x0443_a488), Sample(6)]),
                    SlotAt(Member(0, 0xa4), 128, 0xc, &[Bits(0x8020_4000)]),
                    Answer(0x005b_5e40, &[Sample(8)]),
                ],
            ],
            true,
        )
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x007b_25a0, lanes::racesexmenu_clear(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Region(1, 0x6c),
                    Region(5, 4),
                    Region(34, 4),
                    Region(36, 4),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set8(Global(0x011c_5cb4), Sample(4)),
                    Set32(Member(1, 0x68), At(5)),
                    Set32(Global(0x011a_9448), Sample(20)),
                    Set32(Global(0x011a_944c), Sample(21)),
                    Set32(Global(0x011a_9450), Sample(22)),
                    Set32(Global(0x011a_9454), Sample(23)),
                    Set32(Global(0x011a_9458), Sample(24)),
                    Set32(Global(0x011a_945c), Sample(25)),
                    Set32(Global(0x011a_9460), Sample(26)),
                    Set32(Global(0x011a_9464), Sample(27)),
                    Set32(Global(0x011a_9468), Sample(28)),
                    Set32(Global(0x0120_2d98), Sample(31)),
                    Answer(0x0065_70e0, &[Sample(3)]),
                    Slot(5, 0x58, &[Sample(6)]),
                    Slot(5, 0x468, &[Sample(7)]),
                    Slot(5, 0x464, &[Sample(8)]),
                    Slot(1, 0x1b0, &[Zero]),
                    Slot(1, 0x1ac, &[Bits(1)]),
                    Answer(0x0095_0bb0, &[Sample(18)]),
                    Answer(0x0043_b4a0, &[Sample(19)]),
                    Answer(0x0056_fac0, &[Sample(29)]),
                    Answer(0x0043_fa80, &[Sample(30)]),
                    Answer(0x0045_6520, &[Sample(32)]),
                    Answer(0x007b_1ae0, &[Sample(33)]),
                    Answer(0x0070_5990, &[At(34), At(36)]),
                    Slot(34, 0x28, &[Sample(35)]),
                    Slot(36, 0x24, &[Sample(37)]),
                ],
                &[
                    Arguments(&[Zero]),
                    Region(1, 0x6c),
                    Region(5, 4),
                    Region(34, 4),
                    Region(36, 4),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set8(Global(0x011c_5cb4), Sample(4)),
                    Set32(Member(1, 0x68), At(5)),
                    Set32(Global(0x011a_9448), Sample(20)),
                    Set32(Global(0x011a_944c), Sample(21)),
                    Set32(Global(0x011a_9450), Sample(22)),
                    Set32(Global(0x011a_9454), Sample(23)),
                    Set32(Global(0x011a_9458), Sample(24)),
                    Set32(Global(0x011a_945c), Sample(25)),
                    Set32(Global(0x011a_9460), Sample(26)),
                    Set32(Global(0x011a_9464), Sample(27)),
                    Set32(Global(0x011a_9468), Sample(28)),
                    Set32(Global(0x0120_2d98), Sample(31)),
                    Answer(0x0065_70e0, &[Sample(3)]),
                    Slot(5, 0x58, &[Sample(6)]),
                    Slot(5, 0x468, &[Sample(7)]),
                    Slot(5, 0x464, &[Sample(8)]),
                    Slot(1, 0x1b0, &[Bits(1)]),
                    Answer(0x0095_0bb0, &[Sample(18)]),
                    Answer(0x0043_b4a0, &[Sample(19)]),
                    Answer(0x0056_fac0, &[Sample(29)]),
                    Answer(0x0043_fa80, &[Sample(30)]),
                    Answer(0x0045_6520, &[Sample(32)]),
                    Answer(0x007b_1ae0, &[Sample(33)]),
                    Answer(0x0070_5990, &[At(34), At(36)]),
                    Slot(34, 0x28, &[Sample(35)]),
                    Slot(36, 0x24, &[Sample(37)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x6c),
                    Region(5, 4),
                    Region(0, 0xdc),
                    Region(34, 4),
                    Region(36, 4),
                    Set32(Global(0x011d_ea3c), At(1)),
                    Set8(Global(0x011c_5cb4), Sample(4)),
                    Set32(Member(1, 0x68), At(5)),
                    Set32(Global(0x011a_9448), Sample(20)),
                    Set32(Global(0x011a_944c), Sample(21)),
                    Set32(Global(0x011a_9450), Sample(22)),
                    Set32(Global(0x011a_9454), Sample(23)),
                    Set32(Global(0x011a_9458), Sample(24)),
                    Set32(Global(0x011a_945c), Sample(25)),
                    Set32(Global(0x011a_9460), Sample(26)),
                    Set32(Global(0x011a_9464), Sample(27)),
                    Set32(Global(0x011a_9468), Sample(28)),
                    Set32(Global(0x0120_2d98), Sample(31)),
                    Answer(0x0065_70e0, &[Sample(3)]),
                    Slot(5, 0x58, &[Sample(6)]),
                    Slot(5, 0x468, &[Sample(7)]),
                    Slot(5, 0x464, &[Sample(8)]),
                    Slot(1, 0x1b0, &[Zero]),
                    Slot(1, 0x1ac, &[Zero]),
                    Answer(0x0043_eaf0, &[Sample(12)]),
                    Answer(0x0043_ecb0, &[Sample(13)]),
                    Answer(0x0043_c610, &[Sample(14)]),
                    Answer(0x0095_0b00, &[Sample(15)]),
                    Answer(0x0043_ed90, &[Sample(16)]),
                    Answer(0x0043_ebb0, &[Sample(17)]),
                    Answer(0x0095_0bb0, &[Sample(18)]),
                    Answer(0x0043_b4a0, &[Sample(19)]),
                    Answer(0x0056_fac0, &[Sample(29)]),
                    Answer(0x0043_fa80, &[Sample(30)]),
                    Answer(0x0045_6520, &[Sample(32)]),
                    Answer(0x007b_1ae0, &[Sample(33)]),
                    Answer(0x0070_5990, &[At(34), At(36)]),
                    Slot(34, 0x28, &[Sample(35)]),
                    Slot(36, 0x24, &[Sample(37)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007c_5fc0,
        lanes::special_book_menu_create_ov2(u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(4, 0x5c),
                Set32(Global(0x011d_aa38), Zero),
                Answer(0x004b_7210, &[Sample(1)]),
                Answer(0x0058_6150, &[Sample(2)]),
                Answer(0x00a0_1b00, &[Bits(1)]),
                Answer(0x00a0_3c90, &[At(4)]),
                Slot(4, 0x34, &[Zero]),
                Answer(0x007c_6110, &[Zero]),
                Answer(0x00a1_dc70, &[Sample(9)]),
                Answer(0x0079_1750, &[Bits(1)]),
                Answer(0x007c_6ce0, &[Sample(16)]),
                Answer(0x007c_99c0, &[Sample(17)]),
                Answer(0x0066_b0d0, &[Sample(18)]),
                Answer(0x005c_fcb0, &[Sample(19)]),
                Answer(0x00a1_dc20, &[Sample(20)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x004b_7210, &[Sample(1)]),
                Answer(0x0058_6150, &[Sample(2)]),
                Answer(0x00a0_1b00, &[Bits(1)]),
                Answer(0x00a0_3c90, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(4, 8),
                Set32(Member(4, 4), Zero),
                Answer(0x004b_7210, &[Sample(1)]),
                Answer(0x0058_6150, &[Sample(2)]),
                Answer(0x00a0_1b00, &[Bits(1)]),
                Answer(0x00a0_3c90, &[At(4)]),
                Slot(4, 0x34, &[Zero]),
                Answer(0x007c_6110, &[Bits(0x20)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(4, 8),
                Set32(Member(4, 4), Bits(0x8000_0000)),
                Answer(0x004b_7210, &[Sample(1)]),
                Answer(0x0058_6150, &[Sample(2)]),
                Answer(0x00a0_1b00, &[Bits(1)]),
                Answer(0x00a0_3c90, &[At(4)]),
                Slot(4, 0x34, &[Zero]),
                Answer(0x007c_6110, &[Bits(0x20)]),
                Slot(4, 0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(4, 4),
                Set32(Global(0x011d_aa38), Bits(0x3434_0000)),
                Answer(0x004b_7210, &[Sample(1)]),
                Answer(0x0058_6150, &[Sample(2)]),
                Answer(0x00a0_1b00, &[Zero]),
                Answer(0x00a0_3c90, &[At(4)]),
                Slot(4, 0x34, &[Zero]),
                Answer(0x007c_6110, &[Zero]),
                Answer(0x00a1_dc70, &[Sample(9)]),
                Answer(0x0079_1750, &[Zero]),
                Answer(0x005b_5e40, &[Sample(12)]),
                Answer(0x0070_37e0, &[Sample(14)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(4, 4),
                Region(3, 4),
                Set32(Global(0x011d_aa38), Bits(0x3434_0000)),
                Answer(0x004b_7210, &[Sample(1)]),
                Answer(0x0058_6150, &[Sample(2)]),
                Answer(0x00a0_1b00, &[At(3)]),
                Answer(0x00a0_3c90, &[At(4)]),
                Slot(4, 0x34, &[Zero]),
                Answer(0x007c_6110, &[Zero]),
                Answer(0x00a1_dc70, &[Sample(9)]),
                Answer(0x0079_1750, &[Zero]),
                Answer(0x005b_5e40, &[Sample(12)]),
                Slot(3, 0, &[Sample(13)]),
                Answer(0x0070_37e0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_0550, lanes::startmenu_read_global()))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_aac0), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x148),
                    Set32(Global(0x011d_aac0), At(0)),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Global(0x0101_2054), Sample(19)),
                    Answer(0x0045_dfc0, &[Zero]),
                    SlotAt(Member(0, 0x144), 128, 0x1c, &[Sample(3)]),
                    Answer(0x0040_3df0, &[Sample(4)]),
                    Answer(0x0076_4430, &[Sample(5)]),
                    Answer(0x007d_7bd0, &[Sample(18)]),
                    Answer(0x007d_61e0, &[Sample(20), Sample(21)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x148),
                    Region(2, 8),
                    Region(8, 4),
                    Region(11, 8),
                    Set32(Global(0x011d_aac0), At(0)),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Member(2, 0), Bits(0x8000_0000)),
                    Set32(Member(2, 4), At(11)),
                    Set32(Member(11, 0), Bits(0x8000_0000)),
                    Set32(Member(11, 4), Zero),
                    Set32(Global(0x0101_2054), Sample(19)),
                    Answer(0x0045_dfc0, &[At(2)]),
                    SlotAt(Member(0, 0x144), 128, 0x1c, &[Sample(3)]),
                    Answer(0x0040_3df0, &[Sample(4)]),
                    Answer(0x0076_4430, &[Sample(5), Sample(10)]),
                    Answer(0x0046_4db0, &[Bits(1), Zero]),
                    Answer(0x007d_0660, &[At(8)]),
                    Answer(0x007d_7bd0, &[Sample(18)]),
                    Answer(0x007d_61e0, &[Sample(20), Sample(21)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 0x148),
                    Region(2, 8),
                    Region(8, 4),
                    Region(11, 8),
                    Set32(Global(0x011d_aac0), At(0)),
                    Set32(Global(0x011c_3f2c), Sample(1)),
                    Set32(Member(2, 0), Bits(0x8000_0000)),
                    Set32(Member(2, 4), At(11)),
                    Set32(Member(11, 0), Zero),
                    Set32(Member(11, 4), Zero),
                    Set32(Global(0x0101_2054), Sample(19)),
                    Answer(0x0045_dfc0, &[At(2)]),
                    SlotAt(Member(0, 0x144), 128, 0x1c, &[Sample(3)]),
                    Answer(0x0040_3df0, &[Sample(4)]),
                    Answer(0x0076_4430, &[Sample(5), Sample(10)]),
                    Answer(0x0046_4db0, &[Bits(1)]),
                    Answer(0x007d_0660, &[At(8)]),
                    Answer(0x007d_7bd0, &[Sample(18)]),
                    Answer(0x007d_61e0, &[Sample(20), Sample(21)]),
                ],
            ],
            true,
        )
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_51a0, lanes::start_menu_set_save_game_screenshot(Ptr, u32) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero]), Answer(0x007a_1910, &[Zero])],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x58),
                    Region(3, 4),
                    Answer(0x0084_6820, &[At(3)]),
                    Answer(0x00a2_0610, &[Sample(5)]),
                    Slot(3, 0x98, &[Sample(6)]),
                    Answer(0x0071_5c60, &[Sample(7), Sample(9)]),
                    Slot(3, 0x94, &[Sample(8)]),
                    Answer(0x007d_5280, &[Sample(10)]),
                    Answer(0x009c_8660, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x1bc),
                    Region(3, 4),
                    Answer(0x0084_6820, &[At(3)]),
                    Answer(0x00a2_0610, &[Sample(5)]),
                    Slot(3, 0x98, &[Sample(6)]),
                    Answer(0x0071_5c60, &[Sample(7), Sample(9)]),
                    Slot(3, 0x94, &[Sample(8)]),
                    Answer(0x007d_5280, &[Sample(10), Sample(13)]),
                    Answer(0x009c_8660, &[Zero]),
                    Answer(0x0077_00b0, &[Sample(14)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_3d60, lanes::vats_menu_find_target_part(Ptr, u32) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 4),
                    Set32(Global(0x011f_21cc), At(2)),
                    Slot(2, 0x100, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 4),
                    Region(4, 4),
                    Set32(Global(0x011f_21cc), At(2)),
                    Set32(Member(4, 0), Zero),
                    Slot(2, 0x100, &[Bits(0x10)]),
                    Answer(0x007f_3c90, &[At(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 4),
                    Region(4, 4),
                    Region(5, 0x10),
                    Set32(Global(0x011f_21cc), At(2)),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(5, 0xc), Zero),
                    Set32(Member(5, 8), Zero),
                    Slot(2, 0x100, &[Bits(0x10)]),
                    Answer(0x007f_3c90, &[At(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Region(2, 4),
                    Region(4, 4),
                    Set32(Global(0x011f_21cc), At(2)),
                    Set32(Member(4, 0), Bits(0xffff_fff8)),
                    Slot(2, 0x100, &[Bits(0x10)]),
                    Answer(0x007f_3c90, &[At(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x201)]),
                    Region(2, 4),
                    Region(4, 4),
                    Region(5, 0x10),
                    Region(7, 0x24),
                    Region(6, 8),
                    Set32(Global(0x011f_21cc), At(2)),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(5, 0xc), At(6)),
                    Set32(Member(5, 8), At(7)),
                    Set32(Member(6, 4), Zero),
                    Set32(Member(6, 0), Zero),
                    Slot(2, 0x100, &[Bits(0x10)]),
                    Answer(0x007f_3c90, &[At(4)]),
                    Answer(0x007f_3bf0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x201)]),
                    Region(2, 4),
                    Region(4, 4),
                    Region(5, 0x10),
                    Region(7, 0x24),
                    Set32(Global(0x011f_21cc), At(2)),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(5, 0xc), Zero),
                    Set32(Member(5, 8), At(7)),
                    Slot(2, 0x100, &[Bits(0x10)]),
                    Answer(0x007f_3c90, &[At(4)]),
                    Answer(0x007f_3bf0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x201)]),
                    Region(2, 4),
                    Region(4, 4),
                    Region(5, 0x10),
                    Region(7, 0x24),
                    Region(6, 8),
                    Region(11, 0x24),
                    Region(10, 8),
                    Set32(Global(0x011f_21cc), At(2)),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(5, 0xc), At(6)),
                    Set32(Member(5, 8), At(7)),
                    Set32(Member(6, 4), At(10)),
                    Set32(Member(6, 0), At(11)),
                    Set32(Member(10, 4), Zero),
                    Set32(Member(10, 0), Zero),
                    Slot(2, 0x100, &[Bits(0x10)]),
                    Answer(0x007f_3c90, &[At(4)]),
                    Answer(0x007f_3bf0, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x201)]),
                    Region(2, 4),
                    Region(4, 4),
                    Region(5, 0x10),
                    Region(7, 0x24),
                    Region(6, 8),
                    Region(11, 0x24),
                    Set32(Global(0x011f_21cc), At(2)),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(5, 0xc), At(6)),
                    Set32(Member(5, 8), At(7)),
                    Set32(Member(6, 4), Zero),
                    Set32(Member(6, 0), At(11)),
                    Slot(2, 0x100, &[Bits(0x10)]),
                    Answer(0x007f_3c90, &[At(4)]),
                    Answer(0x007f_3bf0, &[Zero, Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x201)]),
                    Region(2, 4),
                    Region(4, 4),
                    Region(5, 0x10),
                    Region(7, 0x24),
                    Region(6, 8),
                    Region(11, 0x24),
                    Set32(Global(0x011f_21cc), At(2)),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(5, 0xc), At(6)),
                    Set32(Member(5, 8), At(7)),
                    Set32(Member(6, 4), Bits(0x3436_0000)),
                    Set32(Member(6, 0), At(11)),
                    Slot(2, 0x100, &[Bits(0x10)]),
                    Answer(0x007f_3c90, &[At(4)]),
                    Answer(0x007f_3bf0, &[Zero, Bits(0x201)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_d2d0])
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00716450() {
    Diff::new(entry!(0x0071_6450, lanes::interfacemanager_clear(Ptr)))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x168),
                    Region(1, 0x14),
                    Set32(Member(0, 0x164), At(1)),
                    Set32(Member(1, 0x10), Zero),
                    Answer(0x0040_1030, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x168),
                    Region(1, 0x14),
                    Region(2, 0x14),
                    Region(3, 0x14),
                    Set32(Member(0, 0x164), At(1)),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(3, 0x10), Zero),
                    Answer(0x0040_1030, &[Sample(4), Sample(6), Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0071_65d0,
        lanes::interface_manager_clear_timer(u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[Bits(1)]),
                Region(1, 0x168),
                Region(2, 0x14),
                Set32(Member(1, 0x164), At(2)),
                Set32(Member(2, 0x10), Zero),
                Answer(0x004b_7210, &[At(1)]),
            ],
            &[
                Arguments(&[Bits(1)]),
                Region(1, 0x168),
                Region(2, 0x14),
                Region(3, 0x14),
                Region(5, 0x14),
                Set32(Member(1, 0x164), At(2)),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(3, 0), Zero),
                Set32(Member(3, 0x10), At(5)),
                Set32(Member(5, 0), Zero),
                Set32(Member(5, 0x10), Zero),
                Answer(0x004b_7210, &[At(1)]),
            ],
            &[
                Arguments(&[Zero]),
                Region(1, 0x168),
                Region(2, 0x14),
                Region(3, 0x14),
                Region(5, 0x14),
                Region(8, 0x14),
                Region(14, 0x10),
                Set32(Member(1, 0x164), At(2)),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(3, 0), Bits(0x20)),
                Set32(Member(3, 0x10), At(5)),
                Set32(Member(5, 0xc), At(8)),
                Set32(Member(5, 0), Zero),
                Set32(Member(5, 0x10), At(14)),
                Answer(0x004b_7210, &[At(1)]),
                Answer(0x0040_1030, &[Sample(20)]),
            ],
            &[
                Arguments(&[Zero]),
                Region(1, 0x168),
                Region(2, 0x14),
                Region(3, 0x14),
                Region(5, 0x14),
                Region(8, 0x14),
                Region(17, 0x168),
                Region(18, 0x10),
                Set32(Member(1, 0x164), At(2)),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(3, 0), Bits(0x20)),
                Set32(Member(3, 0x10), At(5)),
                Set32(Member(5, 0xc), At(8)),
                Set32(Member(5, 0), Zero),
                Set32(Member(5, 0x10), Zero),
                Set32(Member(17, 0x164), At(18)),
                Answer(0x004b_7210, &[At(1), At(17)]),
                Answer(0x0040_1030, &[Sample(20)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0071_6660, lanes::interfacemanager_query_get_manager(u32) -> f32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Region(1, 0x168),
                    Region(2, 0x14),
                    Set32(Member(1, 0x164), At(2)),
                    Set32(Member(2, 0x10), Zero),
                    Answer(0x004b_7210, &[At(1)]),
                ],
                &[
                    Arguments(&[Bits(0x40)]),
                    Region(1, 0x168),
                    Region(2, 0x14),
                    Region(3, 0x14),
                    Region(12, 0xc),
                    Set32(Member(1, 0x164), At(2)),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(3, 0), Bits(0x0001_0000)),
                    Set32(Global(0x0101_2060), Bits(0xc022_8641)),
                    Set32(Global(0x0101_2064), Bits(0x57f0_0808)),
                    Set32(Global(0x0101_2054), Sample(11)),
                    Set32(Member(3, 0x10), At(12)),
                    Set32(Member(12, 0), Bits(0x40)),
                    Set32(Member(12, 8), Bits(0xff86_0004)),
                    Answer(0x004b_7210, &[At(1)]),
                ],
                &[
                    Arguments(&[Bits(0x40)]),
                    Region(1, 0x168),
                    Region(2, 0x14),
                    Region(3, 0x14),
                    Region(12, 0xc),
                    Set32(Member(1, 0x164), At(2)),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(3, 0), Bits(0x0001_0000)),
                    Set32(Global(0x0101_2060), Bits(0x41)),
                    Set32(Global(0x0101_2064), Bits(0x1880_0010)),
                    Set32(Member(3, 0x10), At(12)),
                    Set32(Member(12, 0), Bits(0x40)),
                    Set32(Member(12, 8), Bits(0x000a_0002)),
                    Answer(0x004b_7210, &[At(1)]),
                    Answer(0x0040_ebd0, &[Sample(16)]),
                    Answer(0x0040_4010, &[Sample(17)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_8fe0, lanes::computersmenu_query_setting_string(Ptr) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa7),
                    Set8(Member(0, 0xa6), Bits(1)),
                    Set32(Global(0x0118_9e98), Sample(2)),
                    Answer(0x0040_3df0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa7),
                    Set8(Member(0, 0xa6), Bits(0xc)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0076_ab40,
        lanes::hacking_menu_update_cursor_pos(Ptr)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x124),
                Set32(Member(0, 0x120), Zero),
                Set32(Member(0, 0x11c), Zero),
                Answer(0x00a0_1230, &[Bits(0x20)]),
                Answer(0x00a0_11f0, &[Bits(2)]),
                Answer(0x0044_a670, &[Sample(4)]),
                Answer(0x0070_0320, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x124),
                Set32(Member(0, 0x120), Zero),
                Set32(Member(0, 0x11c), Zero),
                Answer(0x00a0_1230, &[Zero]),
                Answer(0x0070_0320, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x124),
                Set32(Member(0, 0x120), Zero),
                Set32(Member(0, 0x11c), Zero),
                Answer(0x00a0_1230, &[Bits(0x80)]),
                Answer(0x00a0_11f0, &[Zero]),
                Answer(0x0070_0320, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x124),
                Region(5, 0x2c),
                Region(1, 0x2c),
                Region(9, 0x2c),
                Set32(Member(0, 0x120), At(1)),
                Set32(Member(0, 0x11c), At(5)),
                Set32(Member(5, 0x28), Bits(1)),
                Set32(Member(1, 0x28), At(9)),
                Set32(Member(9, 0x28), Zero),
                Answer(0x00a0_1230, &[Bits(0x80)]),
                Answer(0x00a0_11f0, &[Zero]),
                Answer(0x00a0_11b0, &[Sample(7), Sample(10)]),
                Answer(0x00ec_62c0, &[Sample(8), Sample(11)]),
                Answer(0x0070_0320, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x124),
                Region(5, 0x2c),
                Region(1, 0x2c),
                Set32(Member(0, 0x120), At(1)),
                Set32(Member(0, 0x11c), At(5)),
                Set32(Member(5, 0x28), Bits(0x3439_0000)),
                Set32(Member(1, 0x28), Bits(0x3439_0000)),
                Answer(0x00a0_1230, &[Bits(0x80)]),
                Answer(0x00a0_11f0, &[Zero]),
                Answer(0x00a0_11b0, &[Sample(7)]),
                Answer(0x00ec_62c0, &[Sample(8)]),
                Answer(0x0070_0320, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0077_36d0,
        lanes::hud_main_menu_display_quest_reminder(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Bits(1)]), Set32(Global(0x011d_96c0), Zero)],
            &[
                Arguments(&[Zero]),
                Set32(Global(0x011d_96c0), Bits(0x4000_0000)),
            ],
            &[
                Arguments(&[Bits(0x8000_0000)]),
                Set32(Global(0x011d_96c0), Bits(0x4000_0000)),
                Answer(0x0077_3650, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000)]),
                Region(1, 0x260),
                Region(5, 8),
                Set32(Global(0x011d_96c0), At(1)),
                Set32(Member(1, 0x25c), Zero),
                Set32(Member(1, 0x258), Zero),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), Zero),
                Answer(0x0077_3650, &[Zero]),
                Answer(0x005d_43e0, &[At(5)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000)]),
                Region(1, 0x260),
                Set32(Global(0x011d_96c0), At(1)),
                Set32(Member(1, 0x25c), Zero),
                Set32(Member(1, 0x258), Zero),
                Answer(0x0077_3650, &[Zero]),
                Answer(0x005d_43e0, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000)]),
                Region(1, 0x260),
                Region(5, 8),
                Region(6, 8),
                Set32(Global(0x011d_96c0), At(1)),
                Set32(Member(1, 0x25c), Zero),
                Set32(Member(1, 0x258), Zero),
                Set32(Member(5, 4), At(6)),
                Set32(Member(5, 0), Zero),
                Set32(Member(6, 4), Zero),
                Set32(Member(6, 0), Zero),
                Answer(0x0077_3650, &[Zero]),
                Answer(0x005d_43e0, &[At(5)]),
                Answer(0x0077_37a0, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000)]),
                Region(1, 0x260),
                Region(5, 8),
                Set32(Global(0x011d_96c0), At(1)),
                Set32(Member(1, 0x25c), Zero),
                Set32(Member(1, 0x258), Zero),
                Set32(Member(5, 4), Zero),
                Set32(Member(5, 0), Bits(0x4000_0000)),
                Answer(0x0077_3650, &[Zero]),
                Answer(0x005d_43e0, &[At(5)]),
                Answer(0x0077_37a0, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000)]),
                Region(1, 0x260),
                Region(5, 8),
                Region(6, 8),
                Region(12, 8),
                Set32(Global(0x011d_96c0), At(1)),
                Set32(Member(1, 0x25c), Zero),
                Set32(Member(1, 0x258), Zero),
                Set32(Member(5, 4), At(6)),
                Set32(Member(5, 0), Bits(0x4000_0000)),
                Set32(Member(6, 4), At(12)),
                Set32(Member(6, 0), Zero),
                Set32(Member(12, 4), Zero),
                Set32(Member(12, 0), Zero),
                Answer(0x0077_3650, &[Zero]),
                Answer(0x005d_43e0, &[At(5)]),
                Answer(0x0077_37a0, &[Zero, Bits(1), Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000)]),
                Region(1, 0x260),
                Region(5, 8),
                Region(6, 8),
                Set32(Global(0x011d_96c0), At(1)),
                Set32(Member(1, 0x25c), Zero),
                Set32(Member(1, 0x258), Zero),
                Set32(Member(5, 4), At(6)),
                Set32(Member(5, 0), Bits(0x4000_0000)),
                Set32(Member(6, 4), Zero),
                Set32(Member(6, 0), Bits(0x8000_0000)),
                Answer(0x0077_3650, &[Zero]),
                Answer(0x005d_43e0, &[At(5)]),
                Answer(0x0077_37a0, &[Zero, Bits(1), Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x8000_0000)]),
                Region(1, 0x260),
                Region(5, 8),
                Region(6, 8),
                Set32(Global(0x011d_96c0), At(1)),
                Set32(Member(1, 0x25c), Zero),
                Set32(Member(1, 0x258), Zero),
                Set32(Member(5, 4), At(6)),
                Set32(Member(5, 0), Bits(0x4000_0000)),
                Set32(Member(6, 4), Zero),
                Set32(Member(6, 0), Bits(0x8000_0000)),
                Answer(0x0077_3650, &[Zero]),
                Answer(0x005d_43e0, &[At(5)]),
                Answer(0x0077_37a0, &[Zero, Bits(1), Zero]),
                Answer(0x005e_c330, &[Sample(16)]),
                Answer(0x0077_a5b0, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0077_5920, lanes::hudmainmenu_invoke_offset(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(0xffff_fe74)]),
                    Region(8, 0x98),
                    Set32(Global(0x011d_96c0), At(8)),
                    Answer(0x0047_0470, &[Sample(7)]),
                    Answer(0x00a0_12d0, &[Sample(10), Sample(13), Sample(15)]),
                    Answer(0x00a0_1350, &[Sample(12)]),
                    Answer(0x0077_5670, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x194),
                    Region(1, 8),
                    Region(8, 0x98),
                    Set32(Member(0, 0x190), At(1)),
                    Set32(Member(0, 0x18c), Bits(1)),
                    Set32(Member(1, 4), Zero),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Global(0x011d_96c0), At(8)),
                    Answer(0x0040_1030, &[Sample(3), Sample(6)]),
                    Answer(0x0047_0470, &[Sample(7)]),
                    Answer(0x00a0_12d0, &[Sample(10), Sample(13), Sample(15)]),
                    Answer(0x00a0_1350, &[Sample(12)]),
                    Answer(0x0077_5670, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x194),
                    Region(1, 8),
                    Region(8, 0x98),
                    Set32(Member(0, 0x190), At(1)),
                    Set32(Member(0, 0x18c), Bits(1)),
                    Set32(Member(1, 4), Zero),
                    Set32(Member(1, 0), Zero),
                    Set32(Global(0x011d_96c0), At(8)),
                    Answer(0x0040_1030, &[Sample(3)]),
                    Answer(0x0047_0470, &[Sample(7)]),
                    Answer(0x00a0_12d0, &[Sample(10), Sample(13), Sample(15)]),
                    Answer(0x00a0_1350, &[Sample(12)]),
                    Answer(0x0077_5670, &[Sample(16)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0078_7850,
        lanes::levelupmenu_invoke_offset(Ptr, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[Arguments(&[Bits(0xffff_fffc), Bits(0x80)])],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Region(2, 4),
                Region(6, 4),
                Set32(Member(0, 4), At(2)),
                Set32(Member(0, 8), At(6)),
                Set32(Member(6, 0), Zero),
                Answer(0x0078_7c20, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(0, 4), At(2)),
                Set32(Member(0, 8), Zero),
                Answer(0x0078_7c20, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Region(2, 4),
                Region(6, 8),
                Region(7, 4),
                Region(11, 4),
                Set32(Member(0, 4), At(2)),
                Set32(Member(0, 8), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(6, 4), At(11)),
                Set32(Member(11, 0), Zero),
                Answer(0x0078_7c20, &[Sample(5), Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Region(2, 4),
                Region(6, 8),
                Region(7, 4),
                Set32(Member(0, 4), At(2)),
                Set32(Member(0, 8), At(6)),
                Set32(Member(6, 0), At(7)),
                Set32(Member(6, 4), Zero),
                Answer(0x0078_7c20, &[Sample(5), Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x80)]),
                Region(0, 0xc),
                Region(2, 9),
                Region(6, 8),
                Region(7, 9),
                Set32(Member(0, 4), At(2)),
                Set8(Member(2, 8), Zero),
                Set32(Member(0, 8), At(6)),
                Set32(Member(6, 0), At(7)),
                Set8(Member(7, 8), Bits(0x80)),
                Set32(Member(6, 4), Zero),
                Answer(0x0078_7c20, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_78d0, lanes::levelupmenu_query_offset(Ptr) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[Arguments(&[Bits(0xffff_fffc)])],
                &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 4),
                    Region(4, 8),
                    Region(5, 4),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(4, 4), Zero),
                    Answer(0x0078_77a0, &[Zero, Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 4),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(0, 8), Zero),
                    Answer(0x0078_77a0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 4),
                    Region(4, 8),
                    Region(5, 4),
                    Region(8, 4),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(0, 8), At(4)),
                    Set32(Member(4, 0), At(5)),
                    Set32(Member(4, 4), At(8)),
                    Set32(Member(8, 0), Zero),
                    Answer(0x0078_77a0, &[Zero, Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_aa90, lanes::loadingmenu_clear(Ptr) -> bool))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Set8(Global(0x011a_0294), Bits(1)),
                    Answer(0x0045_8110, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Set8(Global(0x011a_0294), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2c),
                    Set8(Global(0x011a_0294), Bits(0x20)),
                    Answer(0x0045_8110, &[Zero]),
                    Answer(0x0078_a1f0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1e4),
                    Region(5, 8),
                    Set8(Global(0x011a_0294), Bits(0x20)),
                    Set32(Member(0, 0x1d8), At(5)),
                    Set32(Member(5, 4), Zero),
                    Answer(0x0045_8110, &[Zero]),
                    Answer(0x0078_a1f0, &[Zero]),
                    Answer(0x0078_a3e0, &[Sample(8)]),
                    Answer(0x0045_7fe0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1e4),
                    Region(5, 8),
                    Region(6, 8),
                    Set8(Global(0x011a_0294), Bits(0x20)),
                    Set32(Member(0, 0x1d8), At(5)),
                    Set32(Member(5, 4), At(6)),
                    Set32(Member(6, 4), Zero),
                    Answer(0x0045_8110, &[Zero]),
                    Answer(0x0078_a1f0, &[Zero]),
                    Answer(0x0078_a3e0, &[Sample(8)]),
                    Answer(0x0045_7fe0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_ab20, lanes::loadingmenu_test_form_type(Ptr, u32) -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(0xffff_fe10), Bits(1)]),
                    Answer(0x0040_1170, &[Zero]),
                ],
                &[Arguments(&[Bits(0xffff_fe10), Zero])],
                &[
                    Arguments(&[At(0), Bits(0x0004_0000)]),
                    Region(0, 0x1d8),
                    Set32(Member(0, 0x1d0), Bits(0x2000_0000)),
                    Set32(Member(0, 0x1d4), Zero),
                    Answer(0x0040_1170, &[Bits(0x4b)]),
                    Answer(0x0040_8da0, &[Sample(4), Sample(5)]),
                    Answer(0x0040_8b20, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0004_0000)]),
                    Region(0, 0x1d8),
                    Set32(Member(0, 0x1d0), Bits(0x2000_0000)),
                    Set32(Member(0, 0x1d4), Zero),
                    Answer(0x0040_1170, &[Bits(0x4b)]),
                    Answer(0x0040_8da0, &[Sample(4), Sample(5)]),
                    Answer(0x0040_8b20, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0004_0000)]),
                    Region(0, 0x1d8),
                    Region(7, 8),
                    Set32(Member(0, 0x1d0), Bits(0x2000_0000)),
                    Set32(Member(0, 0x1d4), At(7)),
                    Set32(Member(7, 0), Bits(1)),
                    Set32(Member(7, 4), Zero),
                    Answer(0x0040_1170, &[Bits(0x4b)]),
                    Answer(0x0040_8da0, &[Sample(4), Sample(5), Sample(9), Sample(10)]),
                    Answer(0x0040_8b20, &[Bits(0x0004_0000), Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0004_0000)]),
                    Region(0, 0x1d8),
                    Region(7, 8),
                    Set32(Member(0, 0x1d0), Bits(0x2000_0000)),
                    Set32(Member(0, 0x1d4), At(7)),
                    Set32(Member(7, 0), Bits(1)),
                    Set32(Member(7, 4), Zero),
                    Answer(0x0040_1170, &[Bits(0x4b)]),
                    Answer(0x0040_8da0, &[Sample(4), Sample(5), Sample(9), Sample(10)]),
                    Answer(0x0040_8b20, &[Bits(0x0004_0000), Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0004_0000)]),
                    Region(0, 0x1d8),
                    Region(7, 4),
                    Set32(Member(0, 0x1d0), Bits(0x2000_0000)),
                    Set32(Member(0, 0x1d4), At(7)),
                    Set32(Member(7, 0), Zero),
                    Answer(0x0040_1170, &[Bits(0x4b)]),
                    Answer(0x0040_8da0, &[Sample(4), Sample(5)]),
                    Answer(0x0040_8b20, &[Bits(0x0004_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_22d0, lanes::list_box_get_tile_for(Ptr, Ptr) -> Ptr))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[Arguments(&[Bits(0xffff_fffc), Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(2, 8),
                    Region(1, 4),
                    Region(6, 4),
                    Region(7, 8),
                    Set32(Member(0, 4), At(2)),
                    Set32(Member(2, 4), Bits(0x10)),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(0, 8), At(6)),
                    Set32(Member(6, 0), At(7)),
                    Set32(Member(7, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x3431_0000)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007a_f300,
        lanes::racesexmenu_invoke_option_list_clear(Ptr)
    ))
    .goes_by_address(&[0x007a_d860])
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Zero),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Answer(0x007b_45b0, &[Sample(2)]),
                Answer(0x0061_3790, &[Zero]),
                Answer(0x007a_f6b0, &[Sample(22)]),
                Answer(0x007b_40d0, &[Sample(26)]),
                Answer(0x007a_dc60, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(4, 8),
                Region(13, 8),
                Set32(Member(0, 0x3c), Zero),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(13)),
                Set32(Member(13, 0), Bits(1)),
                Set32(Member(13, 4), Zero),
                Answer(0x007b_45b0, &[Sample(2)]),
                Answer(0x0061_3790, &[At(4)]),
                Answer(0x005f_df40, &[Bits(1), Bits(1)]),
                Answer(0x005f_dfa0, &[Bits(1), Zero]),
                Answer(0x0040_8da0, &[Sample(9)]),
                Answer(0x007b_3b80, &[Bits(1)]),
                Answer(0x0040_3550, &[Sample(11)]),
                Answer(0x007a_d860, &[Zero]),
                Answer(0x007a_f6b0, &[Sample(22)]),
                Answer(0x007b_40d0, &[Sample(26)]),
                Answer(0x007a_dc60, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(4, 8),
                Region(13, 4),
                Set32(Member(0, 0x3c), Zero),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(13)),
                Set32(Member(13, 0), Zero),
                Answer(0x007b_45b0, &[Sample(2)]),
                Answer(0x0061_3790, &[At(4)]),
                Answer(0x005f_df40, &[Bits(1)]),
                Answer(0x005f_dfa0, &[Bits(1)]),
                Answer(0x0040_8da0, &[Sample(9)]),
                Answer(0x007b_3b80, &[Bits(1)]),
                Answer(0x0040_3550, &[Sample(11)]),
                Answer(0x007a_d860, &[Zero]),
                Answer(0x007a_f6b0, &[Sample(22)]),
                Answer(0x007b_40d0, &[Sample(26)]),
                Answer(0x007a_dc60, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Region(4, 8),
                Region(13, 4),
                Set32(Member(0, 0x3c), Zero),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(13)),
                Set32(Member(13, 0), Zero),
                Answer(0x007b_45b0, &[Sample(2)]),
                Answer(0x0061_3790, &[At(4)]),
                Answer(0x005f_df40, &[Zero]),
                Answer(0x007a_f6b0, &[Sample(22)]),
                Answer(0x007b_40d0, &[Sample(26)]),
                Answer(0x007a_dc60, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(4, 8),
                Region(13, 8),
                Region(1, 0x24),
                Set32(Member(0, 0x3c), At(1)),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(13)),
                Set32(Member(13, 0), Bits(0x8000_0000)),
                Set32(Member(13, 4), Zero),
                Set32(Member(1, 0x20), Bits(1)),
                Answer(0x007b_45b0, &[Sample(2)]),
                Answer(0x0061_3790, &[At(4)]),
                Answer(0x005f_df40, &[Bits(0x80), Bits(1)]),
                Answer(0x005f_dfa0, &[Bits(1), Bits(0x80)]),
                Answer(0x0040_8da0, &[Sample(9), Sample(17)]),
                Answer(0x007b_3b80, &[Bits(1), Bits(3)]),
                Answer(0x0040_3550, &[Sample(11), Sample(19)]),
                Answer(0x007a_d860, &[Bits(0x80)]),
                Answer(0x007a_f6b0, &[Sample(22)]),
                Answer(0x007b_40d0, &[Sample(26)]),
                Answer(0x007a_dc60, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(4, 8),
                Region(13, 8),
                Region(1, 0x24),
                Set32(Member(0, 0x3c), At(1)),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(13)),
                Set32(Member(13, 0), Bits(0x8000_0000)),
                Set32(Member(13, 4), Zero),
                Set32(Member(1, 0x20), Zero),
                Answer(0x007b_45b0, &[Sample(2)]),
                Answer(0x0061_3790, &[At(4)]),
                Answer(0x005f_df40, &[Bits(0x80), Bits(1)]),
                Answer(0x005f_dfa0, &[Bits(1), Bits(0x80)]),
                Answer(0x0040_8da0, &[Sample(9), Sample(17)]),
                Answer(0x007b_3b80, &[Bits(1), Bits(3)]),
                Answer(0x0040_3550, &[Sample(11), Sample(19)]),
                Answer(0x007a_d860, &[Bits(0x80)]),
                Answer(0x007a_f6b0, &[Sample(22)]),
                Answer(0x007b_4260, &[Bits(1), Zero]),
                Answer(0x007b_40d0, &[Sample(26)]),
                Answer(0x007a_dc60, &[Sample(27)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007a_f450,
        lanes::racesexmenu_invoke_option_list_clear_2(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Answer(0x007b_45b0, &[Sample(2)]),
                Answer(0x0043_c490, &[Zero]),
                Answer(0x007b_40d0, &[Sample(20)]),
                Answer(0x007a_dc60, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(4, 8),
                Region(12, 8),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(12)),
                Set32(Member(12, 0), Bits(1)),
                Set32(Member(12, 4), Zero),
                Answer(0x007b_45b0, &[Sample(2)]),
                Answer(0x0043_c490, &[At(4)]),
                Answer(0x005f_c4d0, &[Bits(1), Zero]),
                Answer(0x005f_c5f0, &[Zero]),
                Answer(0x007b_40d0, &[Sample(20)]),
                Answer(0x007a_dc60, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(4, 8),
                Region(12, 4),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(12)),
                Set32(Member(12, 0), Zero),
                Answer(0x007b_45b0, &[Sample(2)]),
                Answer(0x0043_c490, &[At(4)]),
                Answer(0x005f_c4d0, &[Bits(1)]),
                Answer(0x005f_c5f0, &[Zero]),
                Answer(0x007b_40d0, &[Sample(20)]),
                Answer(0x007a_dc60, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(4, 8),
                Region(12, 4),
                Set32(Global(0x011c_3f2c), Sample(3)),
                Set32(Member(4, 0), Bits(1)),
                Set32(Member(4, 4), At(12)),
                Set32(Member(12, 0), Zero),
                Answer(0x007b_45b0, &[Sample(2)]),
                Answer(0x0043_c490, &[At(4)]),
                Answer(0x005f_c4d0, &[Bits(1)]),
                Answer(0x005f_c5f0, &[Bits(0x80)]),
                Answer(0x0040_8da0, &[Sample(9)]),
                Answer(0x007b_3b80, &[Sample(10)]),
                Answer(0x0040_3550, &[Sample(11)]),
                Answer(0x007b_40d0, &[Sample(20)]),
                Answer(0x007a_dc60, &[Sample(21)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007b_4410,
        lanes::racesexmenu_update_gamepad_in_use(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x004b_71d0, &[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Set32(Member(0, 0x20), Zero),
                Answer(0x004b_71d0, &[Bits(0x20)]),
                Answer(0x0076_b610, &[Bits(0x40)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(5, 4),
                Set32(Member(0, 0x20), Bits(0x3435_0000)),
                Answer(0x004b_71d0, &[Bits(0x20)]),
                Answer(0x00a0_11f0, &[Sample(7)]),
                Answer(0x0040_c0e0, &[Sample(8)]),
                Answer(0x0070_0320, &[Sample(9)]),
                Answer(0x0070_6ff0, &[Sample(10)]),
                Answer(0x00a0_1350, &[Sample(11)]),
                Answer(0x007b_39b0, &[Bits(1), Zero]),
                Answer(0x007b_4530, &[Sample(13)]),
                Answer(0x0040_37d0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(4, 4),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(4, 0), Zero),
                Answer(0x004b_71d0, &[Bits(0x20)]),
                Answer(0x0076_b610, &[Zero]),
                Answer(0x0073_ac90, &[At(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_4b40,
        lanes::start_menu_populate_save_load_list_box(Ptr)
    ))
    .family(&LEAVES)
    .goes_by_address(&[0x007d_7da0])
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(3, 4),
                Set32(Global(0x011d_a0c0), Bits(1)),
                Set32(Global(0x011d_e134), At(3)),
                Set32(Member(3, 0), Zero),
                Answer(0x0078_d020, &[Sample(2)]),
                Answer(0x0085_1330, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 4),
                Set32(Global(0x011d_a0c0), Zero),
                Set32(Global(0x011d_e134), At(3)),
                Set32(Member(3, 0), Zero),
                Answer(0x0085_1330, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(3, 4),
                Region(5, 8),
                Region(8, 4),
                Set32(Global(0x011d_a0c0), Zero),
                Set32(Global(0x011d_e134), At(3)),
                Set32(Member(3, 0), At(5)),
                Set32(Member(5, 0), Bits(1)),
                Set32(Member(5, 4), At(8)),
                Set32(Member(8, 0), Zero),
                Answer(0x0085_1330, &[Sample(4)]),
                Answer(0x007d_7da0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_007e8ed0() {
    Diff::new(entry!(0x007e_8ed0, lanes::tutorial_menu_set_page(Ptr, u32)))
        .family(&LEAVES)
        .goes_by_address(&[0x0040_6f60])
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x10)]),
                    Region(0, 0x50),
                    Set32(Member(0, 0x4c), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x54),
                    Region(8, 8),
                    Region(9, 4),
                    Set32(Member(0, 0x4c), Bits(0x8000_0001)),
                    Set32(Member(0, 0x50), At(8)),
                    Set32(Member(8, 4), At(9)),
                    Answer(0x0040_37b0, &[Sample(3)]),
                    Answer(0x0040_6f60, &[Sample(5)]),
                    Answer(0x00a0_1350, &[Sample(7)]),
                    Answer(0x00ec_43fb, &[Sample(13)]),
                    Answer(0x007e_9060, &[Sample(14)]),
                    Answer(0x007e_9010, &[Sample(15)]),
                    Answer(0x0040_37d0, &[Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x54),
                    Set32(Member(0, 0x4c), Bits(0x8000_0001)),
                    Set32(Member(0, 0x50), Zero),
                    Answer(0x0040_37b0, &[Sample(3)]),
                    Answer(0x0040_6f60, &[Sample(5)]),
                    Answer(0x00a0_1350, &[Sample(7)]),
                    Answer(0x005b_5e40, &[Sample(11)]),
                    Answer(0x0040_37d0, &[Sample(16)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_3b40, lanes::vatsmenu_update_vats_menu(u32)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[Bits(1)]), Set32(Global(0x011d_b0d4), Zero)],
                &[
                    Arguments(&[Bits(0x0400_0001)]),
                    Region(3, 4),
                    Set32(Global(0x011d_b0d4), Bits(0x0200_0000)),
                    Set32(Global(0x011f_21cc), Sample(2)),
                    Set32(Member(3, 0), Bits(0xffff_fff8)),
                    Answer(0x007f_3c90, &[At(3)]),
                ],
                &[
                    Arguments(&[Bits(0x0400_0001)]),
                    Region(3, 4),
                    Region(4, 0x10),
                    Region(6, 0x24),
                    Region(5, 8),
                    Set32(Global(0x011d_b0d4), Bits(0x0200_0000)),
                    Set32(Global(0x011f_21cc), Sample(2)),
                    Set32(Member(3, 0), At(4)),
                    Set32(Member(4, 0xc), At(5)),
                    Set32(Member(4, 8), At(6)),
                    Set32(Member(6, 0x20), Zero),
                    Set32(Member(5, 4), Zero),
                    Set32(Member(5, 0), Zero),
                    Answer(0x007f_3c90, &[At(3)]),
                ],
                &[
                    Arguments(&[Bits(0x0400_0001)]),
                    Region(3, 4),
                    Region(4, 0x10),
                    Region(6, 0x24),
                    Set32(Global(0x011d_b0d4), Bits(0x0200_0000)),
                    Set32(Global(0x011f_21cc), Sample(2)),
                    Set32(Member(3, 0), At(4)),
                    Set32(Member(4, 0xc), Zero),
                    Set32(Member(4, 8), At(6)),
                    Set32(Member(6, 0x20), Zero),
                    Answer(0x007f_3c90, &[At(3)]),
                ],
                &[
                    Arguments(&[Bits(0x0400_0001)]),
                    Region(3, 4),
                    Region(4, 0x10),
                    Region(6, 0x24),
                    Region(5, 8),
                    Region(9, 8),
                    Set32(Global(0x011d_b0d4), Bits(0x0200_0000)),
                    Set32(Global(0x011f_21cc), Sample(2)),
                    Set32(Member(3, 0), At(4)),
                    Set32(Member(4, 0xc), At(5)),
                    Set32(Member(4, 8), At(6)),
                    Set32(Member(6, 0x20), Zero),
                    Set32(Member(5, 4), At(9)),
                    Set32(Member(5, 0), Zero),
                    Set32(Member(9, 4), Zero),
                    Set32(Member(9, 0), Zero),
                    Answer(0x007f_3c90, &[At(3)]),
                ],
                &[
                    Arguments(&[Bits(0x0400_0001)]),
                    Region(3, 4),
                    Region(4, 0x10),
                    Region(6, 0x24),
                    Region(5, 8),
                    Region(10, 0x24),
                    Set32(Global(0x011d_b0d4), Bits(0x0200_0000)),
                    Set32(Global(0x011f_21cc), Sample(2)),
                    Set32(Member(3, 0), At(4)),
                    Set32(Member(4, 0xc), At(5)),
                    Set32(Member(4, 8), At(6)),
                    Set32(Member(6, 0x20), Zero),
                    Set32(Member(5, 4), Zero),
                    Set32(Member(5, 0), At(10)),
                    Set32(Member(10, 0x20), Zero),
                    Answer(0x007f_3c90, &[At(3)]),
                ],
                &[
                    Arguments(&[Bits(0x0400_0000)]),
                    Region(3, 4),
                    Region(4, 0x10),
                    Region(6, 0x24),
                    Region(5, 8),
                    Region(10, 0x24),
                    Region(1, 0x104),
                    Set32(Global(0x011d_b0d4), At(1)),
                    Set32(Global(0x011f_21cc), Sample(2)),
                    Set32(Member(3, 0), At(4)),
                    Set32(Member(4, 0xc), At(5)),
                    Set32(Member(4, 8), At(6)),
                    Set32(Member(6, 0x20), Zero),
                    Set32(Member(5, 4), Bits(0x3435_0000)),
                    Set32(Member(5, 0), At(10)),
                    Set32(Member(10, 0x20), Bits(0x0400_0000)),
                    Answer(0x007f_3c90, &[At(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_3cf0, lanes::vats_menu_get_target_part(Ptr) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Region(2, 4),
                    Region(3, 0x10),
                    Set32(Global(0x011f_21cc), Sample(1)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0xc), Zero),
                    Set32(Member(3, 8), Zero),
                    Answer(0x007f_3c90, &[At(2)]),
                ],
                &[
                    Arguments(&[Zero]),
                    Region(2, 4),
                    Set32(Global(0x011f_21cc), Sample(1)),
                    Set32(Member(2, 0), Bits(0xffff_fff8)),
                    Answer(0x007f_3c90, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 4),
                    Region(3, 0x10),
                    Region(0, 0x104),
                    Region(4, 8),
                    Set32(Global(0x011f_21cc), Sample(1)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0xc), At(4)),
                    Set32(Member(3, 8), Zero),
                    Set32(Member(0, 0x100), Bits(1)),
                    Set32(Member(4, 4), Zero),
                    Set32(Member(4, 0), Zero),
                    Answer(0x007f_3c90, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 4),
                    Region(3, 0x10),
                    Region(0, 0x104),
                    Set32(Global(0x011f_21cc), Sample(1)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0xc), Zero),
                    Set32(Member(3, 8), Bits(0x4000_0000)),
                    Set32(Member(0, 0x100), Bits(1)),
                    Answer(0x007f_3c90, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 4),
                    Region(3, 0x10),
                    Region(0, 0x104),
                    Region(4, 8),
                    Region(7, 8),
                    Set32(Global(0x011f_21cc), Sample(1)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0xc), At(4)),
                    Set32(Member(3, 8), Bits(0x4000_0000)),
                    Set32(Member(0, 0x100), Bits(1)),
                    Set32(Member(4, 4), At(7)),
                    Set32(Member(4, 0), Zero),
                    Set32(Member(7, 4), Zero),
                    Set32(Member(7, 0), Zero),
                    Answer(0x007f_3c90, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 4),
                    Region(3, 0x10),
                    Region(0, 0x104),
                    Region(4, 8),
                    Set32(Global(0x011f_21cc), Sample(1)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0xc), At(4)),
                    Set32(Member(3, 8), Bits(0x4000_0000)),
                    Set32(Member(0, 0x100), Bits(1)),
                    Set32(Member(4, 4), Zero),
                    Set32(Member(4, 0), Bits(0x0002_0000)),
                    Answer(0x007f_3c90, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 4),
                    Region(3, 0x10),
                    Region(0, 0x104),
                    Region(4, 8),
                    Set32(Global(0x011f_21cc), Sample(1)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 0xc), At(4)),
                    Set32(Member(3, 8), Bits(0x4000_0000)),
                    Set32(Member(0, 0x100), Bits(0x0002_0000)),
                    Set32(Member(4, 4), Bits(0x3434_0000)),
                    Set32(Member(4, 0), Bits(0x0002_0000)),
                    Answer(0x007f_3c90, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_e110, lanes::dialogmenu_get_step(Ptr) -> bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Region(1, 8),
                    Set32(Member(0, 0x20), At(1)),
                    Set32(Member(1, 4), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Region(1, 8),
                    Region(2, 4),
                    Set32(Member(0, 0x20), At(1)),
                    Set32(Member(1, 4), At(2)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_0078a260() {
    Diff::new(entry!(0x0078_a260, lanes::loadingmenu_query_setting_table(u32) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[Bits(1)]),
                Region(1, 4),
                Set32(Global(0x011c_6d54), At(1)),
                Answer(0x0040_3df0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_1d00, lanes::startmenu_get_float_table(i32) -> f32))
        .family(&INTERFACE)
        .with_paths(
            &[&[Arguments(&[Bits(1)]), Set32(Global(0x011a_d7bc), Sample(1))]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_0360, lanes::vatsmenu_query_setting_string(u32) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[Bits(1)]),
                Set32(Global(0x0118_3aa4), Sample(1)),
                Answer(0x0040_3df0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn selected_race() {
    Diff::new(entry!(0x007a_d7f0,lanes::selected_race(u32)->bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .goes_by_address(&[0x004a_c110])
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Bits(9)),
                    Set32(Global(0x011d_a634), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Bits(9)),
                    Set32(Global(0x011d_a634), At(1)),
                    Region(1, 0xdc),
                    Set32(Member(1, 0xd8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Bits(9)),
                    Set32(Global(0x011d_a634), At(1)),
                    Region(1, 0xdc),
                    Set32(Member(1, 0xd8), Bits(1)),
                    Answer(0x004a_c110, &[Bits(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Bits(9)),
                    Set32(Global(0x011d_a634), At(1)),
                    Region(1, 0xdc),
                    Set32(Member(1, 0xd8), Bits(1)),
                    Answer(0x004a_c110, &[Bits(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn selected_hair() {
    Diff::new(entry!(0x007a_d860,lanes::selected_hair(u32)->bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .goes_by_address(&[0x0060_3b50])
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Bits(9)),
                    Set32(Global(0x011d_a634), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Bits(9)),
                    Set32(Global(0x011d_a634), At(1)),
                    Region(1, 0xdc),
                    Set32(Member(1, 0xd8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Bits(9)),
                    Set32(Global(0x011d_a634), At(1)),
                    Region(1, 0xdc),
                    Set32(Member(1, 0xd8), Bits(1)),
                    Answer(0x0060_3b50, &[Bits(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Bits(9)),
                    Set32(Global(0x011d_a634), At(1)),
                    Region(1, 0xdc),
                    Set32(Member(1, 0xd8), Bits(1)),
                    Answer(0x0060_3b50, &[Bits(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn selected_eyes() {
    Diff::new(entry!(0x007a_d8d0,lanes::selected_eyes(u32)->bool))
        .family(&INTERFACE)
        .family(&LEAVES)
        .goes_by_address(&[0x0060_2150])
        .with_paths(
            &[
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Bits(9)),
                    Set32(Global(0x011d_a634), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Bits(9)),
                    Set32(Global(0x011d_a634), At(1)),
                    Region(1, 0xdc),
                    Set32(Member(1, 0xd8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Bits(9)),
                    Set32(Global(0x011d_a634), At(1)),
                    Region(1, 0xdc),
                    Set32(Member(1, 0xd8), Bits(1)),
                    Answer(0x0060_2150, &[Bits(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 12),
                    Set32(Member(0, 8), Bits(9)),
                    Set32(Global(0x011d_a634), At(1)),
                    Region(1, 0xdc),
                    Set32(Member(1, 0xd8), Bits(1)),
                    Answer(0x0060_2150, &[Bits(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}
