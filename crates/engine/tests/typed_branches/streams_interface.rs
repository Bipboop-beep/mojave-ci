use super::*;
use engine_typed::interface::{streams, INTERFACE};

#[test]
fn slots_from_0075e240() {
    Diff::new(
        entry!(0x0075_e240, streams::container_menu_get_stolen_value(Ptr, u32, i32, u8) -> i32),
    )
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Bits(0x8000_0001), Bits(0x80)]),
                Region(0, 0x78),
                Region(6, 4),
                Region(1, 4),
                Set32(Member(0, 0x74), At(6)),
                Set32(Member(1, 0), Bits(0x2000)),
                Answer(0x004b_d400, &[Sample(4)]),
                Answer(0x0040_6d90, &[Sample(5)]),
                Slot(6, 0x100, &[Bits(2)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x8000_0001), Bits(0x80)]),
                Region(0, 0x78),
                Region(6, 4),
                Region(1, 4),
                Set32(Member(0, 0x74), At(6)),
                Set32(Member(1, 0), Bits(0x2000)),
                Answer(0x004b_d400, &[Sample(4)]),
                Answer(0x0040_6d90, &[Sample(5)]),
                Slot(6, 0x100, &[Zero]),
                Answer(0x0056_7790, &[Bits(0x3436_0000)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x4000_0008), Bits(0x80)]),
                Region(0, 0x78),
                Region(6, 4),
                Region(1, 4),
                Set32(Member(0, 0x74), At(6)),
                Set32(Member(1, 0), Zero),
                Answer(0x004b_d400, &[Sample(4)]),
                Answer(0x0040_6d90, &[Sample(5)]),
                Slot(6, 0x100, &[Zero]),
                Answer(0x0056_7790, &[Bits(0x3436_0000)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x4000_8008), Bits(0x80)]),
                Region(0, 0x78),
                Region(6, 4),
                Region(1, 4),
                Region(9, 8),
                Set32(Member(0, 0x74), At(6)),
                Set32(Member(1, 0), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Member(9, 4), Zero),
                Answer(0x004b_d400, &[Sample(4)]),
                Answer(0x0040_6d90, &[Sample(5)]),
                Slot(6, 0x100, &[Zero]),
                Answer(0x0056_7790, &[Bits(0x3437_0000)]),
                Answer(0x0041_8660, &[Bits(0x0040_0000), Zero]),
                Answer(0x0041_8770, &[Bits(0x7fe0)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x6000), Bits(0x80)]),
                Region(0, 0x78),
                Region(6, 4),
                Region(1, 4),
                Region(9, 8),
                Set32(Member(0, 0x74), At(6)),
                Set32(Member(1, 0), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Member(9, 4), Zero),
                Answer(0x004b_d400, &[Sample(4)]),
                Answer(0x0040_6d90, &[Sample(5)]),
                Slot(6, 0x100, &[Zero]),
                Answer(0x0056_7790, &[Bits(0x3437_0000)]),
                Answer(0x0041_8660, &[Zero]),
                Answer(0x0041_8770, &[Sample(13), Bits(0x6000)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x0040_6000), Bits(0x80)]),
                Region(0, 0x78),
                Region(6, 4),
                Region(1, 4),
                Region(9, 8),
                Region(15, 8),
                Set32(Member(0, 0x74), At(6)),
                Set32(Member(1, 0), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Member(9, 4), At(15)),
                Set32(Member(15, 0), Bits(1)),
                Set32(Member(15, 4), Zero),
                Answer(0x004b_d400, &[Sample(4)]),
                Answer(0x0040_6d90, &[Sample(5)]),
                Slot(6, 0x100, &[Zero]),
                Answer(0x0056_7790, &[Bits(0x0037_0000)]),
                Answer(0x0041_8660, &[Zero, Bits(1), Bits(0x0037_0000)]),
                Answer(0x0041_8770, &[Sample(13), Bits(0x6000), Sample(19), Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0xa202), Bits(0x80)]),
                Region(0, 0x78),
                Region(6, 4),
                Region(1, 4),
                Region(9, 8),
                Region(15, 8),
                Set32(Member(0, 0x74), At(6)),
                Set32(Member(1, 0), At(9)),
                Set32(Member(9, 0), Bits(1)),
                Set32(Member(9, 4), At(15)),
                Set32(Member(15, 0), Bits(1)),
                Set32(Member(15, 4), Bits(0x2000_0000)),
                Answer(0x004b_d400, &[Sample(4)]),
                Answer(0x0040_6d90, &[Sample(5)]),
                Slot(6, 0x100, &[Zero]),
                Answer(0x0056_7790, &[Bits(0x0037_0000)]),
                Answer(0x0041_8660, &[Zero, Bits(1), Bits(0x0037_0000)]),
                Answer(
                    0x0041_8770,
                    &[Sample(13), Bits(0x6000), Sample(19), Bits(0x6039)],
                ),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x4202), Bits(0x80)]),
                Region(0, 0x78),
                Region(6, 4),
                Region(1, 4),
                Region(9, 4),
                Set32(Member(0, 0x74), At(6)),
                Set32(Member(1, 0), At(9)),
                Set32(Member(9, 0), Zero),
                Answer(0x004b_d400, &[Sample(4)]),
                Answer(0x0040_6d90, &[Sample(5)]),
                Slot(6, 0x100, &[Zero]),
                Answer(0x0056_7790, &[Bits(0x003f_0000)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x4202), Zero]),
                Region(0, 0x78),
                Region(6, 4),
                Region(1, 4),
                Region(9, 8),
                Region(15, 8),
                Set32(Member(0, 0x74), At(6)),
                Set32(Member(1, 0), At(9)),
                Set32(Member(9, 0), Bits(0x0040_0000)),
                Set32(Member(9, 4), At(15)),
                Set32(Member(15, 0), Bits(1)),
                Set32(Member(15, 4), Bits(0x343f_0000)),
                Answer(0x004b_d400, &[Sample(4)]),
                Answer(0x0040_6d90, &[Sample(5)]),
                Slot(6, 0x100, &[Zero]),
                Answer(0x0056_7790, &[Bits(0x003f_0000)]),
                Answer(0x0041_8660, &[Zero, Zero]),
                Answer(0x0041_8770, &[Zero, Bits(0x603a)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0079_5630,
        streams::lovetestermenu_invoke_get_total_points_used(u32)
    ))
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
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_a2c8), Zero),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Zero]),
                Answer(0x0045_0f90, &[Sample(8)]),
                Answer(0x004b_71d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(2)),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Bits(0x4000_0000)]),
                Answer(0x0045_0f90, &[Sample(8)]),
                Answer(0x004b_71d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Region(4, 0x5c),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_a2c8), At(4)),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Bits(0xc000_0000)]),
                Answer(0x0079_4d80, &[Sample(5)]),
                Answer(0x0045_0f90, &[Sample(8)]),
                Answer(0x004b_71d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Region(4, 0x5c),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_a2c8), At(4)),
                Set32(Member(4, 0x48), Zero),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Bits(0xc000_0000)]),
                Answer(0x0079_4d80, &[Sample(5)]),
                Answer(0x0045_0f90, &[Sample(8)]),
                Answer(0x004b_71d0, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Region(2, 0xa8),
                Region(4, 0x5c),
                Set32(Member(0, 0x24), Bits(0x7fff_ffff)),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Global(0x011d_a2c8), At(4)),
                Set32(Member(4, 0x48), Bits(8)),
                Set32(Member(4, 0x4c), Zero),
                SlotAt(Member(2, 0xa4), 128, 0x1c, &[Bits(0xc000_0000)]),
                Answer(0x0079_4d80, &[Sample(5)]),
                Answer(0x0045_0f90, &[Sample(8), Sample(12)]),
                Answer(0x004b_71d0, &[Bits(0x80)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007c_f6a0,
        streams::start_menu_do_still_down(Ptr, i32, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x66), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x118),
                Set32(Member(2, 0x28), Bits(1)),
                Answer(0x007a_1910, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                SlotAt(Member(0, 0x114), 128, 4, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x66), Bits(0x3432_0000)]),
                Answer(0x007a_1910, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0x66), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x1a8),
                Region(4, 0x24),
                Set32(Member(2, 0x28), Zero),
                Set32(Member(4, 0x14), Zero),
                Set32(Member(4, 0x20), Bits(0x8000_0001)),
                Answer(0x007a_1910, &[Sample(3)]),
                Answer(0x00ec_43fb, &[At(4)]),
                SlotAt(Member(0, 0x114), 128, 4, &[Zero]),
                Answer(0x00a0_11b0, &[Sample(8), Sample(12)]),
                Answer(0x004b_7210, &[Sample(9)]),
                Answer(0x0074_7d00, &[Sample(10)]),
                Answer(0x00a0_13d0, &[Sample(11)]),
                Answer(0x004e_4430, &[Sample(13)]),
                Answer(0x00ec_62c0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x66), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x1a8),
                Region(4, 0x24),
                Set32(Member(2, 0x28), Zero),
                Set32(Member(4, 0x14), Bits(1)),
                Set32(Member(4, 0x20), Bits(1)),
                Answer(0x007a_1910, &[Sample(3)]),
                Answer(0x00ec_43fb, &[At(4)]),
                SlotAt(Member(0, 0x114), 128, 4, &[Zero]),
                Answer(0x00a0_11b0, &[Sample(8), Sample(12)]),
                Answer(0x004b_7210, &[Sample(9)]),
                Answer(0x0074_7d00, &[Sample(10)]),
                Answer(0x00a0_13d0, &[Sample(11)]),
                Answer(0x004e_4430, &[Sample(13)]),
                Answer(0x00ec_62c0, &[Bits(0x8000_0001)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x66), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x1a8),
                Region(4, 0x24),
                Set32(Member(2, 0x28), Zero),
                Set32(Member(4, 0x14), Bits(1)),
                Set32(Member(4, 0x20), Bits(1)),
                Answer(0x007a_1910, &[Sample(3)]),
                Answer(0x00ec_43fb, &[At(4)]),
                SlotAt(Member(0, 0x114), 128, 4, &[Zero]),
                Answer(0x00a0_11b0, &[Sample(8), Sample(12)]),
                Answer(0x004b_7210, &[Sample(9)]),
                Answer(0x0074_7d00, &[Sample(10)]),
                Answer(0x00a0_13d0, &[Sample(11)]),
                Answer(0x004e_4430, &[Sample(13)]),
                Answer(0x00ec_62c0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x66), At(2)]),
                Region(2, 0x2c),
                Region(0, 0x118),
                Region(4, 0x24),
                Set32(Member(2, 0x28), Zero),
                Set32(Member(4, 0x14), Zero),
                Set32(Member(4, 0x20), Bits(1)),
                Answer(0x007a_1910, &[Sample(3)]),
                Answer(0x00ec_43fb, &[At(4)]),
                SlotAt(Member(0, 0x114), 128, 4, &[Zero]),
                Answer(0x00a0_11b0, &[Sample(8), Sample(12)]),
                Answer(0x004b_7210, &[Sample(9)]),
                Answer(0x0074_7d00, &[Sample(10)]),
                Answer(0x00a0_13d0, &[Sample(11)]),
                Answer(0x004e_4430, &[Sample(13)]),
                Answer(0x00ec_62c0, &[Bits(1)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_5ee0,
        streams::surgery_menu_switch_skin_geometry(Ptr, i32, i32)
    ))
    .family(&INTERFACE)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Bits(0x19), Bits(0x1d)]),
            Region(5, 0xec),
            Region(3, 4),
            Set32(Global(0x011d_ade8), At(3)),
            Set32(Global(0x011d_ada4), At(5)),
            Set32(Member(5, 0xdc), Sample(1)),
            Set32(Member(5, 0xd0), Sample(2)),
            Slot(3, 0xe8, &[Sample(7)]),
            Slot(3, 0xdc, &[Sample(10)]),
            Answer(0x0043_8170, &[Sample(11)]),
            Slot(3, 0x9c, &[Sample(12)]),
            Answer(0x0043_81b0, &[Sample(13)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007e_9060,
        streams::tutorial_menu_set_title_and_text(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x0008_0000)]),
                Region(0, 0x44),
                Set32(Member(0, 0x38), Bits(1)),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(0, 0x40), Zero),
                Answer(0x0040_8da0, &[Sample(3)]),
                Answer(0x00a0_1350, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0008_0000)]),
                Region(0, 0x44),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(0, 0x40), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(1, 0x28),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x28), Bits(0x8000_0000)),
                Set32(Member(0, 0x40), Zero),
                SlotAt(Member(1, 0x24), 128, 0x10, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(1, 0x28),
                Region(6, 4),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x28), Bits(0x8000_0000)),
                Set32(Member(0, 0x40), Zero),
                SlotAt(Member(1, 0x24), 128, 0x10, &[At(6)]),
                Answer(0x0070_0320, &[Sample(8)]),
                Answer(0x00a0_1350, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(1, 0x28),
                Region(6, 4),
                Set32(Member(0, 0x38), Zero),
                Set32(Member(0, 0x28), Bits(0x8000_0000)),
                Set32(Member(0, 0x40), Bits(0x0200_0000)),
                SlotAt(Member(1, 0x24), 128, 0x10, &[At(6)]),
                Answer(0x0070_0320, &[Sample(8)]),
                Answer(0x00a0_1350, &[Sample(9)]),
                Answer(0x00a0_0940, &[Sample(11)]),
                Answer(0x00a0_12d0, &[Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00760b80() {
    Diff::new(entry!(
        0x0076_0b80,
        streams::creditsmenu_initialize_limit(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x40),
            Region(1, 0x12),
            Set32(Member(0, 0x3c), At(1)),
            Set32(Member(0, 0x34), Bits(0x10)),
            Set8(Member(1, 0x10), Zero),
            Set32(Member(0, 0x38), Bits(0x33)),
            Set8(Member(1, 0x11), Bits(0x3e)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007b_4140,
        streams::racesexmenu_invoke_highlight_value(Ptr)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Set32(Global(0x0101_62c0), Sample(2)),
                Answer(0x00a0_0940, &[Sample(3)]),
                Answer(0x00a0_12d0, &[Sample(4)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007c_0220,
        streams::sleep_wait_menu_do_click(Ptr, i32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(4), Sample(2)]),
                Region(0, 0x46),
                Region(5, 4),
                Region(11, 4),
                Set8(Member(0, 0x45), Bits(1)),
                Set8(Member(5, 0), Zero),
                Set32(Global(0x011d_8804), Sample(13)),
                Set32(Global(0x011d_a918), Sample(20)),
                Set32(Global(0x011d_ea3c), Sample(23)),
                Answer(0x0071_7280, &[Sample(3)]),
                Answer(0x0040_8d60, &[At(5)]),
                Answer(0x0040_3e20, &[At(11)]),
                Answer(0x0070_0960, &[Sample(14)]),
                Answer(0x0070_0320, &[Sample(17), Sample(19)]),
                Answer(0x00a0_11b0, &[Sample(21)]),
                Answer(0x00ec_62c0, &[Sample(22)]),
                Answer(0x005c_1a00, &[Sample(24)]),
                Answer(0x004d_5c60, &[Sample(25)]),
                Answer(0x005c_7870, &[Zero]),
                Answer(0x0097_4fc0, &[Sample(27)]),
                Answer(0x0097_5160, &[Sample(28)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), Sample(2)]),
                Region(0, 0x46),
                Region(7, 4),
                Set8(Member(0, 0x45), Zero),
                Set8(Member(7, 0), Zero),
                Set32(Global(0x011d_a918), Sample(20)),
                Set32(Global(0x011d_ea3c), Sample(23)),
                Answer(0x0071_7280, &[Sample(3)]),
                Answer(0x0040_8d60, &[At(7)]),
                Answer(0x0070_0320, &[Sample(17), Sample(19)]),
                Answer(0x00a0_11b0, &[Sample(21)]),
                Answer(0x00ec_62c0, &[Sample(22)]),
                Answer(0x005c_1a00, &[Sample(24)]),
                Answer(0x005c_7870, &[Zero]),
                Answer(0x0097_4fc0, &[Sample(27)]),
                Answer(0x0097_5160, &[Sample(28)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), Sample(2)]),
                Region(0, 0x46),
                Region(5, 4),
                Region(11, 4),
                Set8(Member(0, 0x45), Bits(0x80)),
                Set8(Member(5, 0), Bits(0x80)),
                Set32(Global(0x011d_e134), Sample(9)),
                Set32(Global(0x011d_8804), Sample(13)),
                Set32(Global(0x011d_a918), Sample(20)),
                Set32(Global(0x011d_ea3c), Sample(23)),
                Answer(0x0071_7280, &[Sample(3)]),
                Answer(0x0040_8d60, &[At(5)]),
                Answer(0x0085_0a40, &[Sample(10)]),
                Answer(0x0040_3e20, &[At(11)]),
                Answer(0x0070_0960, &[Sample(14)]),
                Answer(0x0070_0320, &[Sample(17), Sample(19)]),
                Answer(0x00a0_11b0, &[Sample(21)]),
                Answer(0x00ec_62c0, &[Sample(22)]),
                Answer(0x005c_1a00, &[Sample(24)]),
                Answer(0x004d_5c60, &[Sample(25)]),
                Answer(0x005c_7870, &[Zero]),
                Answer(0x0097_4fc0, &[Sample(27)]),
                Answer(0x0097_5160, &[Sample(28)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), Sample(2)]),
                Region(0, 0x46),
                Region(5, 4),
                Region(11, 4),
                Set8(Member(0, 0x45), Bits(0x80)),
                Set8(Member(5, 0), Bits(0x80)),
                Set32(Global(0x011d_e134), Sample(9)),
                Set32(Global(0x011d_8804), Sample(13)),
                Set32(Global(0x011d_a918), Sample(20)),
                Set32(Global(0x011d_ea3c), Sample(23)),
                Answer(0x0071_7280, &[Sample(3)]),
                Answer(0x0040_8d60, &[At(5)]),
                Answer(0x0085_0a40, &[Sample(10)]),
                Answer(0x0040_3e20, &[At(11)]),
                Answer(0x0070_0960, &[Sample(14)]),
                Answer(0x0070_0320, &[Sample(17), Sample(19)]),
                Answer(0x00a0_11b0, &[Sample(21)]),
                Answer(0x00ec_62c0, &[Sample(22)]),
                Answer(0x005c_1a00, &[Sample(24)]),
                Answer(0x004d_5c60, &[Sample(25)]),
                Answer(0x005c_7870, &[Bits(1)]),
                Answer(0x0097_5160, &[Sample(28)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(5), Sample(2)]),
                Set32(Global(0x011d_ea3c), Sample(23)),
                Answer(0x0071_7280, &[Sample(29)]),
                Answer(0x005c_1a00, &[Sample(30)]),
                Answer(0x007c_01b0, &[Sample(31)]),
            ],
            &[Arguments(&[
                Bits(0x3430_0000),
                Bits(0x8000_0005),
                Sample(2),
            ])],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007e_5590, streams::surgery_menu_show_limb_condition(Ptr) -> i32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0xc8),
                    Region(0, 0xc4),
                    Set32(Global(0x011d_ada4), At(2)),
                    Set32(Global(0x0101_6410), Sample(3)),
                    Set32(Member(2, 0xc4), Zero),
                    Set32(Global(0x0101_7a40), Sample(13)),
                    Set32(Global(0x0101_7a44), Sample(14)),
                    Answer(0x007e_58e0, &[Sample(1)]),
                    Answer(0x00ec_62c0, &[Sample(12)]),
                    Answer(0x00a0_1860, &[Sample(15)]),
                    Answer(0x00a0_12d0, &[Sample(17)]),
                    Answer(0x0066_e950, &[Sample(19)]),
                    Answer(0x00a0_1350, &[Sample(21)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0xc8),
                    Region(0, 0xc4),
                    Set32(Global(0x011d_ada4), At(2)),
                    Set32(Global(0x0101_6410), Sample(3)),
                    Set32(Member(2, 0xc4), Bits(1)),
                    Set32(Global(0x0102_f0f8), Sample(5)),
                    Set32(Global(0x0101_7a40), Sample(13)),
                    Set32(Global(0x0101_7a44), Sample(14)),
                    Answer(0x007e_58e0, &[Sample(1)]),
                    Answer(0x004b_3ab0, &[Sample(6)]),
                    Answer(0x00ec_62c0, &[Sample(12)]),
                    Answer(0x00a0_1860, &[Sample(15)]),
                    Answer(0x00a0_12d0, &[Sample(17)]),
                    Answer(0x0066_e950, &[Sample(19)]),
                    Answer(0x00a0_1350, &[Sample(21)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0xc8),
                    Region(0, 0xc4),
                    Set32(Global(0x011d_ada4), At(2)),
                    Set32(Global(0x0101_6410), Sample(3)),
                    Set32(Member(2, 0xc4), Bits(2)),
                    Set32(Global(0x0101_b268), Sample(7)),
                    Set32(Global(0x0101_7a40), Sample(13)),
                    Set32(Global(0x0101_7a44), Sample(14)),
                    Answer(0x007e_58e0, &[Sample(1)]),
                    Answer(0x004b_3ab0, &[Sample(8)]),
                    Answer(0x00ec_62c0, &[Sample(12)]),
                    Answer(0x00a0_1860, &[Sample(15)]),
                    Answer(0x00a0_12d0, &[Sample(17)]),
                    Answer(0x0066_e950, &[Sample(19)]),
                    Answer(0x00a0_1350, &[Sample(21)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0xc8),
                    Region(0, 0xc4),
                    Set32(Global(0x011d_ada4), At(2)),
                    Set32(Global(0x0101_6410), Sample(3)),
                    Set32(Member(2, 0xc4), Bits(3)),
                    Set32(Global(0x0101_81e8), Sample(9)),
                    Set32(Global(0x0101_7a40), Sample(13)),
                    Set32(Global(0x0101_7a44), Sample(14)),
                    Answer(0x007e_58e0, &[Sample(1)]),
                    Answer(0x004b_3ab0, &[Sample(10)]),
                    Answer(0x00ec_62c0, &[Sample(12)]),
                    Answer(0x00a0_1860, &[Sample(15)]),
                    Answer(0x00a0_12d0, &[Sample(17)]),
                    Answer(0x0066_e950, &[Sample(19)]),
                    Answer(0x00a0_1350, &[Sample(21)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0xc8),
                    Region(0, 0xc4),
                    Set32(Global(0x011d_ada4), At(2)),
                    Set32(Global(0x0101_6410), Sample(3)),
                    Set32(Member(2, 0xc4), Bits(4)),
                    Set32(Global(0x0101_7a40), Sample(13)),
                    Set32(Global(0x0101_7a44), Sample(14)),
                    Answer(0x007e_58e0, &[Sample(1)]),
                    Answer(0x004b_3ab0, &[Sample(11)]),
                    Answer(0x00ec_62c0, &[Sample(12)]),
                    Answer(0x00a0_1860, &[Sample(15)]),
                    Answer(0x00a0_12d0, &[Sample(17)]),
                    Answer(0x0066_e950, &[Sample(19)]),
                    Answer(0x00a0_1350, &[Sample(21)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0xc8),
                    Region(0, 0xc4),
                    Set32(Global(0x011d_ada4), At(2)),
                    Set32(Global(0x0101_6410), Sample(3)),
                    Set32(Member(2, 0xc4), Bits(0x8000_0004)),
                    Set32(Global(0x0101_7a40), Sample(13)),
                    Set32(Global(0x0101_7a44), Sample(14)),
                    Answer(0x007e_58e0, &[Sample(1)]),
                    Answer(0x00ec_62c0, &[Sample(12)]),
                    Answer(0x00a0_1860, &[Sample(15)]),
                    Answer(0x00a0_12d0, &[Sample(17)]),
                    Answer(0x0066_e950, &[Sample(19)]),
                    Answer(0x00a0_1350, &[Sample(21)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007e_86c0,
        streams::trait_select_menu_set_box_as_checked(Ptr, i32, u8)
    ))
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 0x84),
                Set32(Member(0, 0x7c), Zero),
                Set32(Member(0, 0x6c), Zero),
                Answer(0x0045_7fe0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(0x40)]),
                Region(0, 0x84),
                Set32(Member(0, 0x7c), Zero),
                Set32(Member(0, 0x6c), Zero),
                Answer(0x0045_7fe0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Zero]),
                Region(0, 0x80),
                Set32(Member(0, 0x7c), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(4), Zero]),
                Region(0, 0x84),
                Set32(Member(0, 0x7c), Bits(1)),
                Set32(Member(0, 0x6c), Bits(0x8000_0000)),
                Set32(Member(0, 0x38), Bits(1)),
                Set32(Global(0x0102_40b0), Sample(15)),
                Set32(Global(0x0102_40b4), Sample(16)),
                Answer(0x0045_7fe0, &[Sample(4)]),
                Answer(0x0070_0320, &[Sample(13)]),
                Answer(0x00a0_11b0, &[Sample(14)]),
                Answer(0x00a0_12d0, &[Sample(17)]),
                Answer(0x0045_3a70, &[Sample(18)]),
                Answer(0x00ad_7550, &[Sample(19)]),
                Answer(0x00ad_8830, &[Sample(20)]),
                Answer(0x0048_3710, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), Bits(u32::MAX), Zero]),
                Region(0, 0x84),
                Set32(Member(0, 0x7c), Bits(1)),
                Set32(Member(0, 0x6c), Bits(0x8000_0000)),
                Answer(0x0045_7fe0, &[Sample(4)]),
                Answer(0x0070_0320, &[Sample(7)]),
                Answer(0x0045_3a70, &[Sample(8)]),
                Answer(0x00ad_7550, &[Sample(9)]),
                Answer(0x00ad_8830, &[Sample(10)]),
                Answer(0x0048_3710, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xc000_0004), Zero]),
                Region(0, 0x84),
                Set32(Member(0, 0x7c), Bits(1)),
                Set32(Member(0, 0x6c), Bits(0x8000_0000)),
                Set32(Member(0, 0x38), Zero),
                Answer(0x0045_7fe0, &[Sample(4)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007f_b150,
        streams::fo_rendered_menu_trigger_burst(Ptr, f32, f32, f32)
    ))
    .family_with_doubles(&engine_typed::scene::SCENE)
    .family(&INTERFACE)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x60),
                Set8(Global(0x011d_b378), Zero),
                Answer(0x0082_5c00, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x60),
                Set8(Global(0x011d_b378), Bits(1)),
                Answer(0x0082_5c00, &[Sample(8)]),
                Answer(0x004d_ff00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x60),
                Set8(Global(0x011d_b378), Bits(1)),
                Answer(0x0082_5c00, &[Sample(8)]),
                Answer(0x004d_ff00, &[Bits(1)]),
                Answer(0x0041_a250, &[Sample(12)]),
                Answer(0x0045_3a70, &[Sample(13)]),
                Answer(0x00ad_7550, &[Sample(14)]),
                Answer(0x0041_8900, &[Sample(15)]),
                Answer(0x0048_3710, &[Sample(16), Sample(18)]),
                Answer(0x00ad_8830, &[Sample(17)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_fba0, streams::forenderedterminal_test_interface_manager(Ptr, u8, u32, u32) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Zero, Sample(2), Sample(3)]), Region(0,0xe8), Set32(Member(0,0xe4),Bits(1)), Answer(0x004b_7210, &[Sample(4)]), Answer(0x007f_b790, &[Sample(24)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0xe8), Set32(Member(0,0xe4),Zero), Answer(0x004b_7210, &[Sample(4)]), Answer(0x007f_b790, &[Sample(24)])], &[Arguments(&[At(0), Bits(1), Sample(2), Sample(3)]), Region(0,0xe8), Set32(Member(0,0xe4),Bits(1)), Answer(0x004b_7210, &[Sample(4)]), Answer(0x008b_6200, &[Zero]), Answer(0x0045_c670, &[Sample(7)]), Answer(0x0066_29f0, &[Sample(8)]), Answer(0x00e9_8f20, &[Sample(9)]), Answer(0x0045_8b30, &[Sample(10)]), Answer(0x0070_5fc0, &[Sample(11)]), Answer(0x006e_cd40, &[Sample(12)]), Answer(0x0079_2760, &[Sample(13)]), Answer(0x00ec_62c0, &[Sample(14), Sample(16)]), Answer(0x009a_9350, &[Sample(15)]), Answer(0x00a7_1080, &[Sample(17)]), Answer(0x00e9_8e20, &[Zero]), Answer(0x00e9_8fa0, &[Sample(23)]), Answer(0x007f_b790, &[Sample(24)])], &[Arguments(&[At(0), Bits(1), Sample(2), Sample(3)]), Region(0,0xe8), Set32(Member(0,0xe4),Bits(1)), Answer(0x004b_7210, &[Sample(4)]), Answer(0x008b_6200, &[Bits(1)]), Answer(0x00e9_8f20, &[Sample(9)]), Answer(0x0045_8b30, &[Sample(10)]), Answer(0x0070_5fc0, &[Sample(11)]), Answer(0x006e_cd40, &[Sample(12)]), Answer(0x0079_2760, &[Sample(13)]), Answer(0x00ec_62c0, &[Sample(14), Sample(16)]), Answer(0x009a_9350, &[Sample(15)]), Answer(0x00a7_1080, &[Sample(17)]), Answer(0x00e9_8e20, &[Zero]), Answer(0x00e9_8fa0, &[Sample(23)]), Answer(0x007f_b790, &[Sample(24)])], &[Arguments(&[At(0), Bits(1), Sample(2), Sample(3)]), Region(0,0xe8), Set32(Member(0,0xe4),Bits(1)), Answer(0x004b_7210, &[Sample(4)]), Answer(0x008b_6200, &[Bits(1)]), Answer(0x00e9_8f20, &[Sample(9)]), Answer(0x0045_8b30, &[Sample(10)]), Answer(0x0070_5fc0, &[Sample(11)]), Answer(0x006e_cd40, &[Sample(12)]), Answer(0x0079_2760, &[Sample(13)]), Answer(0x00ec_62c0, &[Sample(14), Sample(16)]), Answer(0x009a_9350, &[Sample(15)]), Answer(0x00a7_1080, &[Sample(17)]), Answer(0x00e9_8e20, &[Bits(1)]), Answer(0x0050_0940, &[Sample(19)]), Answer(0x0096_8670, &[Zero]), Answer(0x00e9_8fa0, &[Sample(23)]), Answer(0x007f_b790, &[Sample(24)])], &[Arguments(&[At(0), Bits(1), Sample(2), Sample(3)]), Region(0,0xe8), Set32(Member(0,0xe4),Bits(1)), Answer(0x004b_7210, &[Sample(4)]), Answer(0x008b_6200, &[Bits(1)]), Answer(0x00e9_8f20, &[Sample(9)]), Answer(0x0045_8b30, &[Sample(10)]), Answer(0x0070_5fc0, &[Sample(11)]), Answer(0x006e_cd40, &[Sample(12)]), Answer(0x0079_2760, &[Sample(13)]), Answer(0x00ec_62c0, &[Sample(14), Sample(16)]), Answer(0x009a_9350, &[Sample(15)]), Answer(0x00a7_1080, &[Sample(17)]), Answer(0x00e9_8e20, &[Bits(1)]), Answer(0x0050_0940, &[Sample(19)]), Answer(0x0096_8670, &[Bits(1)]), Answer(0x0045_8b50, &[Zero]), Answer(0x00e9_8fa0, &[Sample(23)]), Answer(0x007f_b790, &[Sample(24)])], &[Arguments(&[At(0), Bits(1), Sample(2), Sample(3)]), Region(0,0xe8), Set32(Member(0,0xe4),Bits(0x2000_0000)), Answer(0x004b_7210, &[Sample(4)]), Answer(0x008b_6200, &[Bits(1)]), Answer(0x00e9_8f20, &[Sample(9)]), Answer(0x0045_8b30, &[Sample(10)]), Answer(0x0070_5fc0, &[Sample(11)]), Answer(0x006e_cd40, &[Sample(12)]), Answer(0x0079_2760, &[Sample(13)]), Answer(0x00ec_62c0, &[Sample(14), Sample(16)]), Answer(0x009a_9350, &[Sample(15)]), Answer(0x00a7_1080, &[Sample(17)]), Answer(0x00e9_8e20, &[Bits(1)]), Answer(0x0050_0940, &[Sample(19)]), Answer(0x0096_8670, &[Bits(1)]), Answer(0x0045_8b50, &[Bits(0x2000_0000)]), Answer(0x007f_fd50, &[Sample(22)]), Answer(0x00e9_8fa0, &[Sample(23)])]], true).run().assert_same();
}

#[test]
fn queries_from_007ebd10() {
    Diff::new(entry!(0x007e_bd10, streams::vatsmenu_get_offset(u32) -> f32))
        .family(&INTERFACE)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x380)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_bd30, streams::vatsmenu_get_offset_2(u32) -> f32))
        .family(&INTERFACE)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x378)]], true)
        .run()
        .assert_same();
}

#[test]
fn writes_from_007f2890() {
    Diff::new(entry!(0x007f_2890, streams::vatsmenu_get_offset_3(u32, u32, f32) -> u32))
        .family(&INTERFACE)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 8),
                Region(1, 8),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn skin_indices_cover_every_limb_and_out_of_range_values() {
    const LIMBS: &[u32] = &[
        i32::MIN as u32,
        u32::MAX - 1,
        u32::MAX,
        0,
        0x18,
        0x19,
        0x1a,
        0x1b,
        0x1c,
        0x1d,
        0x1e,
        0x1f,
        i32::MAX as u32,
    ];
    Diff::new(entry!(0x007e_5e30, streams::limb_skin_index(Ptr, i32) -> u32))
        .family(&INTERFACE)
        .inputs(&[Input::Of(&[0]), Input::Of(LIMBS)])
        .run()
        .assert_same();
}
