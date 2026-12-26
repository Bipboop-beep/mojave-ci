use super::*;
use engine_typed::havok::{components, HAVOK};

#[test]
fn slots_from_00c672a0() {
    Diff::new(entry!(
        0x00c6_72a0,
        components::bhkworld_update_sp_world_object(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(1, 0x14),
                Region(2, 0xc),
                Region(5, 0x30),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(1, 0xc), Zero),
                Set32(Member(2, 8), At(5)),
                Set32(Member(5, 0x2c), Bits(1)),
                Answer(0x00a2_9680, &[Sample(7), Sample(8)]),
                Slot(2, 0xc4, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(1, 0x14),
                Region(2, 0xc),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(1, 0x10), Bits(0x1000)),
                Set32(Member(1, 0xc), Zero),
                Set32(Member(2, 8), Zero),
                Slot(2, 0xc4, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(1, 0x14),
                Region(2, 0xc),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(1, 0x10), Bits(0x1000)),
                Set32(Member(1, 0xc), Zero),
                Set32(Member(2, 8), Bits(0xffff_fff0)),
                Answer(0x00a2_9680, &[Sample(7), Sample(8)]),
                Slot(2, 0xc4, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(1, 0x14),
                Region(2, 0xc),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(1, 0x10), Zero),
                Set32(Member(1, 0xc), Zero),
                Set32(Member(2, 8), Bits(0xffff_fff0)),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(1, 0x14),
                Region(2, 0xc),
                Region(5, 0x30),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(1, 0x10), Bits(1)),
                Set32(Member(1, 0xc), Bits(0x40)),
                Set32(Member(2, 8), At(5)),
                Set32(Member(5, 0x2c), Bits(0x40)),
                Answer(0x00a2_9680, &[Sample(7), Sample(8)]),
                Slot(2, 0xc4, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(1, 0x14),
                Region(2, 0xc),
                Region(5, 0x30),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(1, 0x10), Bits(1)),
                Set32(Member(1, 0xc), Bits(0x42)),
                Set32(Member(2, 8), At(5)),
                Set32(Member(5, 0x2c), Bits(0x40)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c6_c290,
        components::bhknicollisionobject_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(3, 4),
                Set32(Global(0x0126_7b60), Sample(2)),
                Set32(Member(0, 0x10), At(3)),
                Slot(3, 0xa0, &[Sample(4)]),
                Answer(0x00c6_b980, &[Sample(5)]),
                Answer(0x00fd_f1c4, &[Bits(1)]),
                Answer(0x00a8_0fc0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Global(0x0126_7b60), Sample(2)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c6_b980, &[Sample(5)]),
                Answer(0x00a8_0fc0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(3, 4),
                Set32(Global(0x0126_7b60), Sample(2)),
                Set32(Member(0, 0x10), At(3)),
                Slot(3, 0xa0, &[Sample(4)]),
                Answer(0x00c6_b980, &[Sample(5)]),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(3, 4, &[Sample(7)]),
                Answer(0x00a8_0fc0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_5ce0,
        components::bhkragdollcontroller_update_in_order(u32, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Bits(1)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Bits(0x80)),
                Answer(0x00fd_f1c4, &[Bits(0x0002_0000), Bits(1)]),
                Answer(0x00fd_f1c0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Bits(2)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Bits(2)),
                Answer(0x00fd_f1c4, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Bits(0x82)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Zero),
                Answer(0x00fd_f1c0, &[Sample(8)]),
                Answer(0x00fd_f1c4, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Bits(0x82)]),
                Region(1, 0xc),
                Region(5, 4),
                Set32(Member(1, 8), At(5)),
                Answer(0x00fd_f1c4, &[Zero, Bits(1)]),
                Slot(5, 4, &[Sample(7)]),
                Answer(0x00fd_f1c0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Zero]),
                Region(1, 0xc),
                Region(5, 4),
                Set32(Member(1, 8), At(5)),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(5, 4, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), At(3)]),
                Region(1, 0xc),
                Region(5, 4),
                Region(3, 4),
                Set32(Member(1, 8), At(5)),
                Answer(0x00fd_f1c4, &[Zero, Zero]),
                Slot(5, 4, &[Sample(7)]),
                Answer(0x00fd_f1c0, &[Sample(8)]),
                Slot(3, 4, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_5e20,
        components::bhkragdollcontroller_update_in_order_2(u32, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Bits(1)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Bits(0x80)),
                Answer(0x00fd_f1c4, &[Bits(0x0002_0000), Bits(1)]),
                Answer(0x00fd_f1c0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Bits(2)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Bits(2)),
                Answer(0x00fd_f1c4, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Bits(0x82)]),
                Region(1, 0xc),
                Set32(Member(1, 8), Zero),
                Answer(0x00fd_f1c0, &[Sample(8)]),
                Answer(0x00fd_f1c4, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Bits(0x82)]),
                Region(1, 0xc),
                Region(5, 4),
                Set32(Member(1, 8), At(5)),
                Answer(0x00fd_f1c4, &[Zero, Bits(1)]),
                Slot(5, 4, &[Sample(7)]),
                Answer(0x00fd_f1c0, &[Sample(8)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Zero]),
                Region(1, 0xc),
                Region(5, 4),
                Set32(Member(1, 8), At(5)),
                Answer(0x00fd_f1c4, &[Zero]),
                Slot(5, 4, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), At(3)]),
                Region(1, 0xc),
                Region(5, 4),
                Region(3, 4),
                Set32(Member(1, 8), At(5)),
                Answer(0x00fd_f1c4, &[Zero, Zero]),
                Slot(5, 4, &[Sample(7)]),
                Answer(0x00fd_f1c0, &[Sample(8)]),
                Slot(3, 4, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_b0b0,
        components::bhkragdollcontroller_update_argument(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xc),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_b0f0,
        components::bhkragdollcontroller_update_argument_2(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xc),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_bf10,
        components::bhkragdollcontroller_update_argument_3(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xc),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_bf50,
        components::bhkragdollcontroller_update_argument_4(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xc),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_bf90,
        components::bhkragdollcontroller_update_argument_5(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xc),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_c030,
        components::bhkragdollcontroller_update_offset(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x38),
                Region(2, 4),
                Region(7, 0x14),
                Region(13, 0x14),
                Region(19, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x24), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x38),
                Region(7, 0x14),
                Region(13, 0x14),
                Region(19, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x24), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x38),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(19, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x38),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Region(19, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19)]),
                Slot(8, 0x10, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x38),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Region(19, 0x14),
                Region(20, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x24), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(19, 0x10), At(20)),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00c8_5750, &[At(1), At(7), At(13), At(19)]),
                Slot(8, 0x10, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
                Slot(20, 0x10, &[Sample(24)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_c2b0,
        components::bhkragdollcontroller_destruct_10(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x38),
                Region(2, 4),
                Region(7, 0x14),
                Region(13, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x28), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x38),
                Region(7, 0x14),
                Region(13, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x28), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x38),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x38),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x1c), Zero),
                Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                Slot(8, 0x10, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_d480,
        components::bhkragdollcontroller_destruct_11(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(4, 4),
                Region(6, 0x14),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0), Zero),
                Set32(Member(6, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(4), At(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(4, 4),
                Region(6, 0x14),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0), Zero),
                Set32(Member(6, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(4), At(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(4, 4),
                Region(6, 0x14),
                Region(7, 4),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0), Zero),
                Set32(Member(6, 0x10), At(7)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(4), At(6)]),
                Slot(7, 0x10, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_d520,
        components::bhkragdollcontroller_destruct_12(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(4, 4),
                Region(6, 0x14),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0), Zero),
                Set32(Member(6, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(4), At(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(4, 4),
                Region(6, 0x14),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 0), Zero),
                Set32(Member(6, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(4), At(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(4, 4),
                Region(6, 0x14),
                Region(7, 4),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 0), Zero),
                Set32(Member(6, 0x10), At(7)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(4), At(6)]),
                Slot(7, 0x10, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_12e0,
        components::register_world_helpers(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Region(2, 0x14),
            Region(3, 4),
            Region(4, 6),
            Region(7, 0x14),
            Region(8, 4),
            Region(9, 6),
            Region(12, 0x14),
            Region(13, 4),
            Region(14, 0x14),
            Set32(Member(2, 0x10), At(3)),
            Set32(Member(7, 0x10), At(8)),
            Set32(Member(12, 0x10), At(13)),
            Answer(0x00c8_5750, &[At(2), At(7), At(12)]),
            Slot(3, 4, &[At(4)]),
            Answer(0x00cf_d450, &[Sample(6)]),
            Slot(8, 4, &[At(9)]),
            Answer(0x00cf_ca20, &[Sample(11)]),
            Slot(13, 4, &[At(14)]),
            Answer(0x00cf_b240, &[Sample(21), Sample(22), Sample(23)]),
            Answer(0x00c9_05b0, &[Sample(24), Sample(25), Sample(26)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c9_29e0, components::hkpworld_initialize(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 0x14),
                Region(2, 4),
                Region(3, 6),
                Set32(Member(1, 0x10), At(2)),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 4, &[At(3)]),
                Answer(0x00d0_65e0, &[Sample(5)]),
                Answer(0x00c9_27c0, &[Sample(6)]),
                Answer(0x00c9_2950, &[Sample(7)]),
                Answer(0x00c9_2860, &[Sample(8)]),
                Answer(0x00c9_28c0, &[Sample(9)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00c9_83b0, components::hkp_world_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 6),
                Region(4, 0x14),
                Region(5, 4),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x00c9_3e50, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 8, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero]),
                Answer(0x00c9_3e50, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00c9c400() {
    Diff::new(entry!(
        0x00c9_c400,
        components::hkp_entity_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x218),
                Region(1, 4),
                Set16(Member(0, 0x206), Zero),
                Set32(Member(0, 0x214), Zero),
                Slot(1, 0x14, &[Sample(6), Sample(12)]),
                Answer(0x00cf_6580, &[Sample(7)]),
                Slot(1, 0xc, &[Sample(23)]),
                Answer(0x00cd_2b00, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x218),
                Region(1, 0x11),
                Set16(Member(0, 0x206), Bits(0x8000)),
                Set8(Member(1, 0x10), Zero),
                Set32(Member(0, 0x214), Zero),
                Slot(1, 0x14, &[Sample(6)]),
                Answer(0x00cf_6580, &[Sample(7)]),
                Slot(1, 0xc, &[Sample(23)]),
                Answer(0x00cd_2b00, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x218),
                Region(1, 0x11),
                Region(13, 0x10),
                Set16(Member(0, 0x206), Bits(0x8000)),
                Set8(Member(1, 0x10), Bits(0x80)),
                Set32(Member(0, 0x214), At(13)),
                Set16(Member(13, 0xe), Bits(0x8000)),
                Set16(Member(13, 6), Zero),
                Slot(1, 0x14, &[Sample(6), Sample(12), Sample(17), Sample(21)]),
                Answer(0x00cf_6580, &[Sample(7)]),
                Slot(1, 0xc, &[Sample(23)]),
                Answer(0x00cd_2b00, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x218),
                Region(1, 0x11),
                Region(13, 0x10),
                Set16(Member(0, 0x206), Bits(0x8000)),
                Set8(Member(1, 0x10), Bits(0x80)),
                Set32(Member(0, 0x214), At(13)),
                Set16(Member(13, 0xe), Zero),
                Set16(Member(13, 6), Zero),
                Slot(1, 0x14, &[Sample(6), Sample(12), Sample(17), Sample(21)]),
                Answer(0x00cf_6580, &[Sample(7)]),
                Slot(1, 0xc, &[Sample(23)]),
                Answer(0x00cd_2b00, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x218),
                Region(1, 0x11),
                Region(13, 0x10),
                Set16(Member(0, 0x206), Zero),
                Set8(Member(1, 0x10), Zero),
                Set32(Member(0, 0x214), At(13)),
                Set16(Member(13, 0xe), Bits(0x8000)),
                Set16(Member(13, 6), Zero),
                Slot(1, 0x14, &[Sample(6), Sample(12), Sample(21)]),
                Answer(0x00cf_6580, &[Sample(7)]),
                Slot(1, 0xc, &[Sample(23)]),
                Answer(0x00cd_2b00, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x218),
                Region(1, 0x11),
                Region(13, 0x10),
                Set16(Member(0, 0x206), Zero),
                Set8(Member(1, 0x10), Zero),
                Set32(Member(0, 0x214), At(13)),
                Set16(Member(13, 0xe), Bits(0x8000)),
                Set16(Member(13, 6), Bits(0x8000)),
                Slot(1, 0x14, &[Sample(6), Sample(12)]),
                Answer(0x00cf_6580, &[Sample(7)]),
                Slot(1, 0xc, &[Sample(23)]),
                Answer(0x00cd_2b00, &[Sample(24)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_d3b0,
        components::hkp_world_object_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x88),
                Region(6, 0x14),
                Region(13, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0x84), Zero),
                Set32(Member(6, 0x10), Zero),
                Set32(Member(0, 0x80), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x68), Bits(0x8000_0000)),
                Answer(0x00c9_05b0, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(6), At(13)]),
                Answer(0x00cb_0c00, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x88),
                Region(6, 0x14),
                Region(13, 0x14),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x84), Zero),
                Set32(Member(6, 0x10), Zero),
                Set32(Member(0, 0x80), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x68), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(6), At(13)]),
                Answer(0x00cb_0c00, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x88),
                Region(6, 0x14),
                Region(13, 0x14),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x84), Bits(1)),
                Set32(Member(6, 0x10), Zero),
                Set32(Member(0, 0x80), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x68), Bits(0x8000_0000)),
                Answer(0x00c9_05b0, &[Sample(5)]),
                Answer(0x00c8_5750, &[At(6), At(13)]),
                Answer(0x00cb_0c00, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x88),
                Region(6, 0x14),
                Region(7, 4),
                Region(13, 0x14),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x84), Zero),
                Set32(Member(6, 0x10), At(7)),
                Set32(Member(0, 0x80), Zero),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x68), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(6), At(13)]),
                Slot(7, 0x10, &[Sample(11)]),
                Answer(0x00cb_0c00, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x88),
                Region(6, 0x14),
                Region(7, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0x84), Zero),
                Set32(Member(6, 0x10), At(7)),
                Set32(Member(0, 0x80), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x68), Zero),
                Answer(0x00c8_5750, &[At(6), At(13)]),
                Slot(7, 0x10, &[Sample(11)]),
                Answer(0x00cb_0c00, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_b8b0, components::hkp_mouse_spring_action_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x60), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x5c),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)]), Answer(0x00d2_b2b0, &[Sample(8)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x60), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x5c),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)]), Answer(0x00d2_b2b0, &[Sample(8)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x60), Region(9,0x14), Region(10,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x5c),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Answer(0x00c8_5750, &[At(2), At(9)]), Answer(0x00d2_b2b0, &[Sample(8)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(
        entry!(0x00cb_f280, components::hk_memory_allocator_buf_realloc(Ptr, Ptr, i32, Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Zero, At(3)]),
                Region(0, 4),
                Region(3, 4),
                Set32(Member(3, 0), Bits(1)),
                Slot(0, 0xc, &[Sample(4)]),
                Answer(0x00d2_caa0, &[Sample(6)]),
                Slot(0, 0x10, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x9000_0000), At(3)]),
                Region(0, 4),
                Region(3, 4),
                Set32(Member(3, 0), Bits(0x8000_0001)),
                Slot(0, 0xc, &[Sample(4)]),
                Answer(0x00d2_caa0, &[Sample(6)]),
                Slot(0, 0x10, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_0500, components::hk_ostream_constructor(Ptr, u32, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xc),
                Region(6, 0x14),
                Region(7, 4),
                Region(8, 6),
                Set32(Member(6, 0x10), At(7)),
                Answer(0x00c8_5750, &[At(6)]),
                Slot(7, 4, &[At(8)]),
                Answer(0x00d2_74c0, &[Sample(10)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_0550, components::hk_ostream_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 0x10),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_0630, components::hk_ostream_constructor_ov2(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 6),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
                Answer(0x00cc_06f0, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_0690, components::hk_memory_track_stream_writer_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x10), Region(6,0x14), Region(7,4), Set32(Member(0,0xc),Zero), Set32(Member(0,8),Bits(1)), Set32(Member(6,0x10),At(7)), Answer(0x00d4_6be0, &[Sample(5)]), Answer(0x00c8_5750, &[At(6)]), Slot(7,8, &[Sample(8)])], &[Arguments(&[At(0), Zero]), Region(0,0x10), Set32(Member(0,0xc),Bits(4))], &[Arguments(&[At(0), Zero]), Region(0,0x10), Set32(Member(0,0xc),Zero), Set32(Member(0,8),Zero)], &[Arguments(&[At(0), Bits(1)]), Region(0,0x10), Region(9,0x14), Region(10,4), Set32(Member(0,0xc),Zero), Set32(Member(0,8),Zero), Set32(Member(9,0x10),At(10)), Answer(0x00c8_5750, &[At(9)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00cc_0780,
        components::hk_array_stream_writer_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(4, 0x14),
                Region(3, 0xc),
                Region(5, 4),
                Region(10, 0x14),
                Region(11, 4),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 8), At(3)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(3, 8), Zero),
                Set32(Member(10, 0x10), At(11)),
                Answer(0x00c8_5750, &[At(4), At(10)]),
                Slot(5, 0x10, &[Sample(9)]),
                Slot(11, 8, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(4, 0x14),
                Region(3, 0xc),
                Region(10, 0x14),
                Region(11, 4),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 8), At(3)),
                Set32(Member(4, 0x10), Bits(0x3435_0000)),
                Set32(Member(3, 8), Bits(0x8000_0000)),
                Set32(Member(10, 0x10), At(11)),
                Answer(0x00c8_5750, &[At(4), At(10)]),
                Slot(11, 8, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cc_1160,
        components::hkp_world_agent_util_remove_agent_and_its_toi_events(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x14),
            Region(1, 0xe0),
            Region(3, 0x1c),
            Region(4, 0xc),
            Region(5, 4),
            Set32(Member(0, 0x10), At(1)),
            Set8(Member(1, 0x10), Bits(0x10)),
            Set32(Member(1, 0xdc), At(3)),
            Set32(Member(3, 0x18), At(4)),
            Set32(Member(4, 8), At(5)),
            Slot(5, 0x28, &[Sample(6)]),
            Answer(0x00cc_10b0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00cc_6030, components::hk_ragdoll_limits_constraint_cinfo_create_data(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(2, 0x14),
                Region(3, 4),
                Region(4, 6),
                Set32(Member(0, 4), Zero),
                Set32(Member(2, 0x10), At(3)),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 4, &[At(4)]),
                Answer(0x00d4_f2a0, &[Sample(6)]),
            ],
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
    Diff::new(entry!(0x00cc_6720, components::hk_ragdoll_constraint_cinfo_create_data(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(2, 0x14),
                    Region(3, 4),
                    Region(4, 6),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(2, 0x10), At(3)),
                    Answer(0x00c8_5750, &[At(2)]),
                    Slot(3, 4, &[At(4)]),
                    Answer(0x00cd_f2f0, &[Sample(6)]),
                ],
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
    Diff::new(entry!(0x00cf_2bf0, components::hkp_aabb_phantom_destruct(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xdc),
                    Region(2, 0x14),
                    Region(3, 4),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(0, 0xd8), Zero),
                    Answer(0x00c8_5750, &[At(2)]),
                    Slot(3, 0x10, &[Sample(7)]),
                    Answer(0x00d0_8130, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xdc),
                    Region(2, 0x14),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 0xd8), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(2)]),
                    Answer(0x00d0_8130, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cf_2c50, components::hkp_aabb_phantom_deallocate_internal_arrays(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(2, 0x14),
                Set32(Member(0, 0xd4), Zero),
                Set32(Member(2, 0x10), Zero),
                Set32(Member(0, 0xd8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00d0_7e20, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd8),
                Set32(Member(0, 0xd4), Bits(0x8000_0000)),
                Answer(0x00d0_7e20, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xdc),
                Region(2, 0x14),
                Region(3, 4),
                Set32(Member(0, 0xd4), Zero),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0xd8), Zero),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 0x10, &[Sample(6)]),
                Answer(0x00d0_7e20, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_4eb0, components::hkp_constraint_chain_instance_action_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,6), Region(4,0x14), Region(5,4), Set32(Member(4,0x10),At(5)), Answer(0x00cb_0c00, &[Sample(3)]), Answer(0x00c8_5750, &[At(4)]), Slot(5,8, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(0,4), Answer(0x00cb_0c00, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00cf_6080,
        components::hk_statistics_collector_util_add_array_data(u32, u32, i32, i32, i32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), At(5)]),
            Region(6, 0x14),
            Region(7, 4),
            Region(5, 4),
            Set32(Member(6, 0x10), At(7)),
            Answer(0x00c8_5750, &[At(6)]),
            Slot(7, 0x2c, &[Sample(8)]),
            Slot(5, 0x14, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00cf75f0() {
    Diff::new(entry!(0x00cf_75f0, components::destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x28),
                    Region(2, 4),
                    Region(7, 0x14),
                    Region(13, 0x14),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(7, 0x10), Zero),
                    Set32(Member(0, 0x18), Bits(0x8000_0000)),
                    Set32(Member(13, 0x10), Zero),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                    Slot(2, 0x10, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x28),
                    Region(7, 0x14),
                    Region(13, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x24), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), Zero),
                    Set32(Member(0, 0x18), Bits(0x8000_0000)),
                    Set32(Member(13, 0x10), Zero),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x28),
                    Region(7, 0x14),
                    Region(8, 4),
                    Region(13, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x24), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), At(8)),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(13, 0x10), Zero),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                    Slot(8, 0x10, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x28),
                    Region(7, 0x14),
                    Region(8, 4),
                    Region(13, 0x14),
                    Region(14, 4),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x24), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), At(8)),
                    Set32(Member(0, 0x18), Zero),
                    Set32(Member(13, 0x10), At(14)),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                    Slot(8, 0x10, &[Sample(12)]),
                    Slot(14, 0x10, &[Sample(18)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_56a0,
        components::hkjobqueue_invoke_offset(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(3, 0x14),
                Region(4, 4),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(3, 0x10), At(4)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 8, &[Sample(5)]),
            ],
            &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_56d0,
        components::hkjobqueue_update_mem_copy(Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0x4000_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Region(4, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(0, 4), Bits(0xc000_0000)),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Zero),
                Set32(Member(13, 0x10), At(14)),
                Answer(0x00c8_5750, &[At(3), At(13)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00cb_1260, &[Sample(10)]),
                Slot(14, 8, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0001)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Region(4, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Zero),
                Set32(Member(13, 0x10), At(14)),
                Answer(0x00c8_5750, &[At(3), At(13)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00cb_1260, &[Sample(10)]),
                Slot(14, 8, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0001)]),
                Region(0, 8),
                Region(3, 0x14),
                Region(4, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0), Zero),
                Set32(Member(13, 0x10), At(14)),
                Answer(0x00c8_5750, &[At(3), At(13)]),
                Slot(4, 4, &[Sample(5)]),
                Slot(14, 8, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0001)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Region(4, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0), Bits(0x0008_0000)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Zero),
                Set32(Member(13, 0x10), At(14)),
                Answer(0x00c8_5750, &[At(3), At(13)]),
                Slot(4, 4, &[Sample(5)]),
                Slot(14, 8, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0001)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Region(4, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0), Bits(0x0008_0000)),
                Set32(Member(0, 0x10), Bits(8)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Bits(0x4000_0000)),
                Set32(Member(13, 0x10), At(14)),
                Answer(0x00c8_5750, &[At(3), At(13)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00cb_1260, &[Sample(11), Sample(12)]),
                Slot(14, 8, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Region(4, 4),
                Set32(Member(0, 4), Zero),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0), Bits(0x0008_0000)),
                Set32(Member(0, 0x10), Bits(8)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Bits(0x4000_0000)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00cb_1260, &[Sample(11), Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_6640,
        components::physics_system_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Region(4, 0x14),
                Region(5, 4),
                Region(10, 0x14),
                Region(16, 0x14),
                Region(22, 0x14),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(10, 0x10), Zero),
                Set32(Member(0, 0x28), Bits(0x8000_0000)),
                Set32(Member(16, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(22, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00d0_6090, &[Sample(2)]),
                Answer(0x00cb_0c00, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4), At(10), At(16), At(22)]),
                Slot(5, 0x10, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Region(4, 0x14),
                Region(10, 0x14),
                Region(16, 0x14),
                Region(22, 0x14),
                Set32(Member(4, 0x10), Bits(0x3435_0000)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(10, 0x10), Zero),
                Set32(Member(0, 0x28), Bits(0x8000_0000)),
                Set32(Member(16, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(22, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00d0_6090, &[Sample(2)]),
                Answer(0x00cb_0c00, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4), At(10), At(16), At(22)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Region(4, 0x14),
                Region(10, 0x14),
                Region(11, 4),
                Region(16, 0x14),
                Region(22, 0x14),
                Set32(Member(4, 0x10), Bits(0x3435_0000)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(10, 0x10), At(11)),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(16, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(22, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00d0_6090, &[Sample(2)]),
                Answer(0x00cb_0c00, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4), At(10), At(16), At(22)]),
                Slot(11, 0x10, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Region(4, 0x14),
                Region(10, 0x14),
                Region(11, 4),
                Region(16, 0x14),
                Region(17, 4),
                Region(22, 0x14),
                Set32(Member(4, 0x10), Bits(0x3435_0000)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(10, 0x10), At(11)),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(16, 0x10), At(17)),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(22, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00d0_6090, &[Sample(2)]),
                Answer(0x00cb_0c00, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4), At(10), At(16), At(22)]),
                Slot(11, 0x10, &[Sample(15)]),
                Slot(17, 0x10, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Region(4, 0x14),
                Region(10, 0x14),
                Region(11, 4),
                Region(16, 0x14),
                Region(17, 4),
                Region(22, 0x14),
                Region(23, 4),
                Set32(Member(4, 0x10), Bits(0x3435_0000)),
                Set32(Member(0, 0x34), Bits(0x8000_0000)),
                Set32(Member(10, 0x10), At(11)),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(16, 0x10), At(17)),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(22, 0x10), At(23)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00d0_6090, &[Sample(2)]),
                Answer(0x00cb_0c00, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4), At(10), At(16), At(22)]),
                Slot(11, 0x10, &[Sample(15)]),
                Slot(17, 0x10, &[Sample(21)]),
                Slot(23, 0x10, &[Sample(27)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_6c30,
        components::update_in_order(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(3, 0x14),
                Region(4, 4),
                Region(0, 8),
                Region(10, 0x14),
                Region(11, 4),
                Set32(Member(3, 0x10), At(4)),
                Set16(Member(0, 6), Zero),
                Set32(Member(10, 0x10), At(11)),
                Answer(0x00c8_5750, &[At(3), At(10)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00ec_44d0, &[Sample(8)]),
                Slot(11, 8, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(3, 0x14),
                Region(4, 4),
                Region(0, 8),
                Set32(Member(3, 0x10), At(4)),
                Set16(Member(0, 6), Bits(0x8000)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00ec_44d0, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_6fb0,
        components::hk_statistics_collector_add_normal_chunk(Ptr, u32, u32, i32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(1), Zero]),
                Region(0, 4),
                Answer(0x00d0_6f80, &[Sample(5)]),
                Slot(0, 0x14, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(0x8000_0001), Sample(4)]),
                Region(0, 4),
                Slot(0, 0x14, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_7cf0,
        components::hkp_phantom_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xa4),
                Region(1, 0x11),
                Set32(Member(0, 0x94), Zero),
                Set8(Member(1, 0x10), Zero),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Answer(0x00cd_2b00, &[Sample(3)]),
                Answer(0x00d0_6f80, &[Sample(7)]),
                Slot(1, 0x14, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xa4),
                Region(1, 0x11),
                Set32(Member(0, 0x94), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Bits(0x80)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Answer(0x00cd_2b00, &[Sample(3)]),
                Answer(0x00d0_6f80, &[Sample(7), Sample(12)]),
                Slot(1, 0x14, &[Sample(9), Sample(14)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xa4),
                Region(1, 0x11),
                Set32(Member(0, 0x94), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Zero),
                Set32(Member(0, 0xa0), Zero),
                Answer(0x00cd_2b00, &[Sample(3)]),
                Answer(0x00d0_6f80, &[Sample(12)]),
                Slot(1, 0x14, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_7e20,
        components::hkp_phantom_deallocate_internal_arrays(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa0),
                Region(2, 0x14),
                Set32(Member(0, 0x90), Zero),
                Set32(Member(2, 0x10), Zero),
                Set32(Member(0, 0x94), Bits(0x8000_0000)),
                Set32(Member(0, 0x9c), Bits(1)),
                Answer(0x00c8_5750, &[At(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa0),
                Set32(Member(0, 0x90), Bits(2)),
                Set32(Member(0, 0x9c), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa0),
                Region(2, 0x14),
                Region(3, 4),
                Set32(Member(0, 0x90), Zero),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0x94), Zero),
                Set32(Member(0, 0x9c), Bits(1)),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa4),
                Region(2, 0x14),
                Region(3, 4),
                Region(8, 0x14),
                Set32(Member(0, 0x90), Zero),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0x94), Zero),
                Set32(Member(0, 0x9c), Zero),
                Set32(Member(8, 0x10), Zero),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(2), At(8)]),
                Slot(3, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa4),
                Region(2, 0x14),
                Region(3, 4),
                Region(8, 0x14),
                Region(9, 4),
                Set32(Member(0, 0x90), Zero),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0x94), Zero),
                Set32(Member(0, 0x9c), Zero),
                Set32(Member(8, 0x10), At(9)),
                Set32(Member(0, 0xa0), Zero),
                Answer(0x00c8_5750, &[At(2), At(8)]),
                Slot(3, 0x10, &[Sample(6)]),
                Slot(9, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_8130, components::hkp_phantom_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa4),
                    Region(3, 0x14),
                    Region(4, 4),
                    Region(9, 0x14),
                    Set32(Member(3, 0x10), At(4)),
                    Set32(Member(0, 0xa0), Zero),
                    Set32(Member(9, 0x10), Zero),
                    Set32(Member(0, 0x94), Bits(0x8000_0000)),
                    Answer(0x00d0_7910, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(3), At(9)]),
                    Slot(4, 0x10, &[Sample(8)]),
                    Answer(0x00c9_d3b0, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa4),
                    Region(3, 0x14),
                    Region(9, 0x14),
                    Set32(Member(3, 0x10), Bits(0x3434_0000)),
                    Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                    Set32(Member(9, 0x10), Zero),
                    Set32(Member(0, 0x94), Bits(0x8000_0000)),
                    Answer(0x00d0_7910, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(3), At(9)]),
                    Answer(0x00c9_d3b0, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa4),
                    Region(3, 0x14),
                    Region(9, 0x14),
                    Region(10, 4),
                    Set32(Member(3, 0x10), Bits(0x3434_0000)),
                    Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                    Set32(Member(9, 0x10), At(10)),
                    Set32(Member(0, 0x94), Zero),
                    Answer(0x00d0_7910, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(3), At(9)]),
                    Slot(10, 0x10, &[Sample(14)]),
                    Answer(0x00c9_d3b0, &[Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a170, components::delete_kd_tree_raycaster(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Region(3, 0x14),
                    Region(4, 4),
                    Set32(Member(3, 0x10), At(4)),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 8, &[Sample(5)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_b040,
        components::update_world_call_first(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c4),
                Region(1, 0x14),
                Set32(Member(0, 0x1c0), At(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c4),
                Region(3, 0x14),
                Region(4, 4),
                Region(5, 6),
                Set32(Member(0, 0x1c0), Zero),
                Set32(Member(3, 0x10), At(4)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[At(5)]),
                Answer(0x00d0_b180, &[Zero]),
                Answer(0x00c9_3a60, &[Sample(8)]),
                Answer(0x00c9_37e0, &[Sample(11)]),
                Answer(0x00d9_e250, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c4),
                Region(3, 0x14),
                Region(4, 4),
                Region(5, 6),
                Set32(Member(0, 0x1c0), Zero),
                Set32(Member(3, 0x10), At(4)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[At(5)]),
                Answer(0x00d0_b180, &[Bits(1)]),
                Answer(0x00c9_3a60, &[Sample(8)]),
                Answer(0x00c9_37e0, &[Sample(9)]),
                Answer(0x00d9_e250, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_b0d0, components::hk_array_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x38),
                    Region(2, 4),
                    Region(7, 0x14),
                    Region(13, 0x14),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(0, 0x34), Zero),
                    Set32(Member(7, 0x10), Zero),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(13, 0x10), Zero),
                    Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                    Slot(2, 0x10, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x38),
                    Region(7, 0x14),
                    Region(13, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x34), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), Zero),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(13, 0x10), Zero),
                    Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x38),
                    Region(7, 0x14),
                    Region(8, 4),
                    Region(13, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x34), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), At(8)),
                    Set32(Member(0, 0x28), Zero),
                    Set32(Member(13, 0x10), Zero),
                    Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                    Slot(8, 0x10, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x38),
                    Region(7, 0x14),
                    Region(8, 4),
                    Region(13, 0x14),
                    Region(14, 4),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x34), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), At(8)),
                    Set32(Member(0, 0x28), Zero),
                    Set32(Member(13, 0x10), At(14)),
                    Set32(Member(0, 0x1c), Zero),
                    Answer(0x00c8_5750, &[At(1), At(7), At(13)]),
                    Slot(8, 0x10, &[Sample(12)]),
                    Slot(14, 0x10, &[Sample(18)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_b1e0, components::destruct_2(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x10),
                    Region(6, 0x14),
                    Region(7, 4),
                    Set32(Member(6, 0x10), At(7)),
                    Answer(0x00d0_b0d0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(6)]),
                    Slot(7, 8, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Answer(0x00d0_b0d0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_d0d0,
        components::hkp_continuous_simulation_destroy(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Region(1, 4),
                Region(4, 0x14),
                Region(8, 0x14),
                Set32(Member(0, 0x48), At(1)),
                Set32(Member(8, 0x10), Zero),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Slot(1, 0, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4), At(8)]),
                Answer(0x00cb_1a90, &[Sample(6)]),
                Answer(0x00a2_9680, &[Sample(7)]),
                Answer(0x00cf_86d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Region(4, 0x14),
                Region(8, 0x14),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(8, 0x10), Zero),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(4), At(8)]),
                Answer(0x00cb_1a90, &[Sample(6)]),
                Answer(0x00a2_9680, &[Sample(7)]),
                Answer(0x00cf_86d0, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Region(4, 0x14),
                Region(8, 0x14),
                Region(9, 4),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(8, 0x10), At(9)),
                Set32(Member(0, 0x38), Zero),
                Answer(0x00c8_5750, &[At(4), At(8)]),
                Answer(0x00cb_1a90, &[Sample(6)]),
                Answer(0x00a2_9680, &[Sample(7)]),
                Slot(9, 0x10, &[Sample(13)]),
                Answer(0x00cf_86d0, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d1_0730, components::hkp_continuous_simulation_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(3,0x14), Region(0,6), Region(4,4), Set32(Member(3,0x10),At(4)), Answer(0x00d0_d0d0, &[Sample(2)]), Answer(0x00c8_5750, &[At(3)]), Slot(4,8, &[Sample(6)])], &[Arguments(&[Bits(0x3430_0000), Zero]), Answer(0x00d0_d0d0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00d1_f780,
        components::hkp_simple_shape_phantom_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x16c),
                Region(2, 0x14),
                Region(3, 4),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0x168), Zero),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 0x10, &[Sample(7)]),
                Answer(0x00d0_8130, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x16c),
                Region(2, 0x14),
                Set32(Member(2, 0x10), Bits(0x3433_0000)),
                Set32(Member(0, 0x168), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00d0_8130, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00d1f960() {
    Diff::new(entry!(
        0x00d1_f960,
        components::hkp_simple_shape_phantom_deallocate_internal_arrays(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x16c),
                Region(2, 0x14),
                Set32(Member(0, 0x164), Zero),
                Set32(Member(2, 0x10), Zero),
                Set32(Member(0, 0x168), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c9_e820, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x168),
                Set32(Member(0, 0x164), Bits(0x8000_0000)),
                Answer(0x00c9_e820, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x16c),
                Region(2, 0x14),
                Region(3, 4),
                Set32(Member(0, 0x164), Zero),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0x168), Zero),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 0x10, &[Sample(6)]),
                Answer(0x00c9_e820, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_6760, components::destruct_3(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(5, 0x14),
                    Region(6, 4),
                    Set32(Member(5, 0x10), At(6)),
                    Set32(Member(0, 0x2c), Zero),
                    Answer(0x00c9_05b0, &[Sample(4)]),
                    Answer(0x00c8_5750, &[At(5)]),
                    Slot(6, 0x10, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x30),
                    Region(5, 0x14),
                    Set32(Member(5, 0x10), Bits(0x3436_0000)),
                    Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                    Answer(0x00c9_05b0, &[Sample(4)]),
                    Answer(0x00c8_5750, &[At(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_67c0, components::destruct_4(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(6)]),
                    Region(2, 0x14),
                    Region(0, 0x30),
                    Set32(Member(2, 0x10), Zero),
                    Set32(Member(0, 0x2c), Bits(0x8000_0002)),
                    Answer(0x00c8_5750, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x0040_0006)]),
                    Region(8, 0x18),
                    Region(0, 0x30),
                    Region(11, 0x14),
                    Region(14, 0x14),
                    Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                    Set32(Member(8, 0x14), Zero),
                    Set32(Member(8, 0x10), Zero),
                    Answer(0x00d2_6450, &[At(8)]),
                    Answer(0x00c8_5750, &[At(11), At(14)]),
                    Answer(0x00c9_08c0, &[Sample(13), Sample(16)]),
                ],
                &[
                    Arguments(&[At(0), Bits(6)]),
                    Region(2, 0x14),
                    Region(0, 0x30),
                    Region(3, 4),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(0, 0x2c), Zero),
                    Answer(0x00c8_5750, &[At(2)]),
                    Slot(3, 0x10, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0006)]),
                    Region(8, 0x18),
                    Region(0, 0x30),
                    Region(14, 0x14),
                    Set32(Member(0, 0x2c), Zero),
                    Set32(Member(8, 0x14), Bits(0x4000_0000)),
                    Set32(Member(8, 0x10), Zero),
                    Answer(0x00d2_6450, &[At(8)]),
                    Answer(0x00c8_5750, &[Bits(0x343b_0000), At(14)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0006)]),
                    Region(8, 0x18),
                    Region(0, 0x30),
                    Region(11, 0x14),
                    Region(14, 0x14),
                    Set32(Member(0, 0x2c), Bits(0x0001_0002)),
                    Set32(Member(8, 0x14), Bits(0x7fff_0000)),
                    Set32(Member(8, 0x10), Zero),
                    Answer(0x00d2_6450, &[At(8)]),
                    Answer(0x00c8_5750, &[At(11), At(14)]),
                    Answer(0x00c9_08c0, &[Sample(13), Sample(16)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_df50, components::hkp_bv_tree_stream_agent_update_argument(Ptr, Ptr, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d2_def0, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(0x00d2_e680, components::hkpbvtreestreamagent_install_table_and_call(Ptr, Ptr, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d2_def0, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(0x00d2_eae0, components::hkp_bv_tree_stream_agent_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x3c), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Set32(Member(0,0x38),Zero), Answer(0x00c8_5750, &[At(3)]), Slot(4,0x10, &[Sample(8)])], &[Arguments(&[At(0), Zero]), Region(0,0x3c), Region(3,0x14), Set32(Member(3,0x10),Bits(0x3434_0000)), Set32(Member(0,0x38),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(3)])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x3c), Region(3,0x14), Region(9,0x14), Region(10,4), Set32(Member(3,0x10),Bits(0x3434_0000)), Set32(Member(0,0x38),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Answer(0x00c8_5750, &[At(3), At(9)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_2110, components::hkpheightfieldagent_update_argument(Ptr, Ptr, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d3_2060, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_2190, components::hkpheightfieldagent_install_table_and_call(Ptr, Ptr, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d3_2060, &[Sample(8)])]], false).run().assert_same();
    Diff::new(
        entry!(0x00d3_6b70, components::hkplistagent_update_argument(u32, u32, Ptr, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Region(4, 0x14),
            Region(5, 4),
            Region(6, 6),
            Set32(Member(4, 0x10), At(5)),
            Answer(0x00c8_5750, &[At(4)]),
            Slot(5, 4, &[At(6)]),
            Answer(0x00d3_6b20, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d3_6be0, components::hkplistagent_install_table_and_call(u32, u32, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d3_6b20, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_7740, components::hkpmultirayconvexagent_update_argument(Ptr, Ptr, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d3_76b0, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_7780, components::hkpmultirayconvexagent_install_table_and_call(Ptr, Ptr, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d3_76b0, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_7d30, components::hkp_multi_ray_convex_agent_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x18), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x14),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x18), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x14),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x18), Region(9,0x14), Region(10,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x14),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Answer(0x00c8_5750, &[At(2), At(9)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(0x00d4_4280, components::update_argument(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 6),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
                Answer(0x00d4_40f0, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_42c0, components::install_table_and_call(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 6),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
                Answer(0x00d4_40f0, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_4cc0, components::hkpmultisphereagent_update_argument(u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d4_4b00, &[Sample(8)])]], false).run().assert_same();
}

#[test]
fn slots_from_00d44d00() {
    Diff::new(entry!(0x00d4_4d00, components::hkpmultisphereagent_install_table_and_call(u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d4_4b00, &[Sample(8)])]], false).run().assert_same();
    Diff::new(
        entry!(0x00d4_5480, components::hkpbvagent_update_argument(Ptr, Ptr, Ptr, u32) -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Region(4, 0x14),
            Region(5, 4),
            Region(6, 6),
            Set32(Member(4, 0x10), At(5)),
            Answer(0x00c8_5750, &[At(4)]),
            Slot(5, 4, &[At(6)]),
            Answer(0x00d4_53d0, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_5f30, components::hkpbvagent_install_table_and_call(Ptr, Ptr, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Set32(Member(4,0x10),At(5)), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00d4_53d0, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(0x00d4_6be0, components::destroy_memory_track(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0x14),
                    Region(0, 0x14),
                    Region(3, 4),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x00d4_69e0, &[Sample(1)]),
                    Answer(0x00c8_5750, &[At(2)]),
                    Slot(3, 0x10, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0x14),
                    Region(0, 0x14),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 0x10), Bits(0x8000_0000)),
                    Answer(0x00d4_69e0, &[Sample(1)]),
                    Answer(0x00c8_5750, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_6c30,
        components::destroy_array_stream_writer(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(0x8000_0001)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(5, 0x14),
                Region(6, 4),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Set32(Member(5, 0x10), At(6)),
                Answer(0x00d4_6be0, &[Sample(4)]),
                Answer(0x00c8_5750, &[At(5)]),
                Slot(6, 8, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_7b30, components::delete_dynamic_class_name_registry(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 6),
                    Region(4, 0x14),
                    Region(5, 4),
                    Set32(Member(4, 0x10), At(5)),
                    Answer(0x00d8_77d0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(4)]),
                    Slot(5, 8, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Answer(0x00d8_77d0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_7b70, components::delete_type_info_registry(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 6),
                    Region(4, 0x14),
                    Region(5, 4),
                    Set32(Member(4, 0x10), At(5)),
                    Answer(0x00d8_77d0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(4)]),
                    Slot(5, 8, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Answer(0x00d8_77d0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_7c90, components::hk_command_router_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,6), Region(7,0x14), Region(8,4), Set32(Member(7,0x10),At(8)), Answer(0x00c8_5750, &[At(2), At(7)]), Answer(0x00cb_1a90, &[Sample(4)]), Answer(0x00a2_9680, &[Sample(5)]), Slot(8,8, &[Sample(10)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,4), Answer(0x00c8_5750, &[At(2)]), Answer(0x00cb_1a90, &[Sample(4)]), Answer(0x00a2_9680, &[Sample(5)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00d4_7d70,
        components::hk_default_builtin_type_registry_reinitialize(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x14),
                Region(2, 4),
                Region(3, 0xc),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 0x1c),
                Region(21, 0x14),
                Region(22, 4),
                Region(23, 0x14),
                Region(30, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Global(0x0126_9b14), Bits(1)),
                Set32(Member(11, 0x10), At(12)),
                Set32(Global(0x0126_9b18), Zero),
                Set32(Member(21, 0x10), At(22)),
                Set32(Global(0x0126_9b10), Zero),
                Answer(0x00c8_5750, &[At(1), At(11), At(21), At(30)]),
                Slot(2, 4, &[At(3)]),
                Answer(0x00d8_7790, &[Sample(8), Sample(17)]),
                Answer(0x00c9_03b0, &[Sample(10)]),
                Slot(12, 4, &[At(13)]),
                Slot(22, 4, &[At(23)]),
                Answer(0x00cb_1fe0, &[Sample(32)]),
                Answer(0x00d4_7860, &[Sample(35)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x14),
                Region(2, 4),
                Region(3, 0xc),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 0x1c),
                Region(21, 0x14),
                Region(22, 4),
                Region(23, 0x14),
                Region(30, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Global(0x0126_9b14), Zero),
                Set32(Member(11, 0x10), At(12)),
                Set32(Global(0x0126_9b18), Zero),
                Set32(Member(21, 0x10), At(22)),
                Set32(Global(0x0126_9b10), Zero),
                Answer(0x00c8_5750, &[At(1), At(11), At(21), At(30)]),
                Slot(2, 4, &[At(3)]),
                Answer(0x00d8_7790, &[Sample(8), Sample(17)]),
                Slot(12, 4, &[At(13)]),
                Slot(22, 4, &[At(23)]),
                Answer(0x00cb_1fe0, &[Sample(32)]),
                Answer(0x00d4_7860, &[Sample(35)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x14),
                Region(2, 4),
                Region(3, 0xc),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 0x1c),
                Region(21, 0x14),
                Region(22, 4),
                Region(23, 0x14),
                Region(30, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Global(0x0126_9b14), Zero),
                Set32(Member(11, 0x10), At(12)),
                Set32(Global(0x0126_9b18), Bits(1)),
                Set32(Member(21, 0x10), At(22)),
                Set32(Global(0x0126_9b10), Zero),
                Answer(0x00c8_5750, &[At(1), At(11), At(21), At(30)]),
                Slot(2, 4, &[At(3)]),
                Answer(0x00d8_7790, &[Sample(8), Sample(17)]),
                Slot(12, 4, &[At(13)]),
                Answer(0x00c9_03b0, &[Sample(20)]),
                Slot(22, 4, &[At(23)]),
                Answer(0x00cb_1fe0, &[Sample(32)]),
                Answer(0x00d4_7860, &[Sample(35)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x14),
                Region(2, 4),
                Region(3, 0xc),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 0x1c),
                Region(21, 0x14),
                Region(22, 4),
                Region(23, 0x14),
                Region(30, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Global(0x0126_9b14), Zero),
                Set32(Member(11, 0x10), At(12)),
                Set32(Global(0x0126_9b18), Zero),
                Set32(Member(21, 0x10), At(22)),
                Set32(Global(0x0126_9b10), Bits(1)),
                Answer(0x00c8_5750, &[At(1), At(11), At(21), At(30)]),
                Slot(2, 4, &[At(3)]),
                Answer(0x00d8_7790, &[Sample(8), Sample(17)]),
                Slot(12, 4, &[At(13)]),
                Slot(22, 4, &[At(23)]),
                Answer(0x00cb_1fe0, &[Sample(32)]),
                Answer(0x00c9_03b0, &[Sample(34)]),
                Answer(0x00d4_7860, &[Sample(35)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_9870,
        components::hkpconvexverticesshape_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x64),
                Region(4, 0x14),
                Region(10, 0x14),
                Set32(Member(0, 0x60), Bits(1)),
                Set32(Member(4, 0x10), Zero),
                Set32(Member(0, 0x5c), Bits(0x8000_0000)),
                Set32(Member(10, 0x10), Zero),
                Set32(Member(0, 0x48), Bits(0x8000_0000)),
                Answer(0x00c9_05b0, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4), At(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x64),
                Region(4, 0x14),
                Region(10, 0x14),
                Set32(Member(0, 0x60), Zero),
                Set32(Member(4, 0x10), Zero),
                Set32(Member(0, 0x5c), Bits(0x8000_0000)),
                Set32(Member(10, 0x10), Zero),
                Set32(Member(0, 0x48), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(4), At(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x64),
                Region(4, 0x14),
                Region(5, 4),
                Region(10, 0x14),
                Set32(Member(0, 0x60), Zero),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(0, 0x5c), Zero),
                Set32(Member(10, 0x10), Zero),
                Set32(Member(0, 0x48), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(4), At(10)]),
                Slot(5, 0x10, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x64),
                Region(4, 0x14),
                Region(5, 4),
                Region(10, 0x14),
                Region(11, 4),
                Set32(Member(0, 0x60), Zero),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(0, 0x5c), Zero),
                Set32(Member(10, 0x10), At(11)),
                Set32(Member(0, 0x48), Zero),
                Answer(0x00c8_5750, &[At(4), At(10)]),
                Slot(5, 0x10, &[Sample(9)]),
                Slot(11, 0x10, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_e180, components::set_slot(Ptr, Ptr)))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x48),
                Region(2, 4),
                Region(3, 4),
                Set32(Member(0, 0x44), At(2)),
                Set32(Member(2, 0), At(3)),
                Slot(3, 0x34, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_2f20, components::update_argument_5(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_2ef0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_2ef0, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_2f60, components::update_argument_6(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_2ef0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_2ef0, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d8_7790, components::hk_cached_hash_map_hk_cached_hash_map(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(2, 0x14),
            Region(3, 4),
            Region(0, 0xc),
            Set32(Member(2, 0x10), At(3)),
            Answer(0x00c8_5750, &[At(2)]),
            Slot(3, 4, &[Sample(4)]),
            Answer(0x00cb_1280, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d8_77d0,
        components::hk_cached_hash_map_dtor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(1, 0x14),
            Region(0, 0xc),
            Region(2, 4),
            Set32(Member(1, 0x10), At(2)),
            Answer(0x00c8_5750, &[At(1)]),
            Slot(2, 8, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d9_2200, components::get_slot(u32, Ptr, u32, u32, u32, u32, u32) -> u32))
        .family(&HAVOK)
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
                Region(1, 4),
                Region(7, 4),
                Set32(Member(1, 0), At(7)),
                Slot(7, 0x20, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_00d92740() {
    Diff::new(entry!(0x00d9_2740, components::hkp_simple_contact_constraint_atom_util_optimize_capacity(Ptr, i32, Ptr) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(0x3ffd_8088), Zero]), Region(0,8), Set16(Member(0,6),Zero), Set16(Member(0,4),Bits(0x8801))], &[Arguments(&[At(0), Bits(0x7ffd_8088), At(2)]), Region(0,0xe), Region(12,0x14), Region(13,4), Region(2,1), Set16(Member(0,6),Zero), Set16(Member(0,4),Bits(0x8801)), Set32(Member(12,0x10),At(13)), Answer(0x00d9_2510, &[Sample(8)]), Answer(0x00d9_25b0, &[Sample(9)]), Answer(0x00d9_2440, &[Sample(11)]), Answer(0x00c8_5750, &[At(12)]), Slot(13,8, &[Sample(14)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00d9_c010,
        components::hk_aabb_tree_aabb_uint_node_manager_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d9_c090, components::hkaabbtree_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x18),
                    Region(2, 4),
                    Region(7, 0x14),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(0, 0x14), Zero),
                    Set32(Member(7, 0x10), Zero),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7)]),
                    Slot(2, 0x10, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x18),
                    Region(7, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x14), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), Zero),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x18),
                    Region(7, 0x14),
                    Region(8, 4),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x14), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), At(8)),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00c8_5750, &[At(1), At(7)]),
                    Slot(8, 0x10, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_c2e0, components::hk_aabb_tree_aabb_uint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Region(5,0x14), Region(6,4), Set32(Member(5,0x10),At(6)), Answer(0x00d9_be30, &[Sample(3)]), Answer(0x00d9_c010, &[Sample(4)]), Answer(0x00c8_5750, &[At(5)]), Slot(6,8, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(0,4), Answer(0x00d9_be30, &[Sample(3)]), Answer(0x00d9_c010, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x00d9_c320, components::hk_aabb_tree_aabb16_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Region(5,0x14), Region(6,4), Set32(Member(5,0x10),At(6)), Answer(0x00d9_bed0, &[Sample(3)]), Answer(0x00d9_c090, &[Sample(4)]), Answer(0x00c8_5750, &[At(5)]), Slot(6,8, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(0,4), Answer(0x00d9_bed0, &[Sample(3)]), Answer(0x00d9_c090, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00d9_d800,
        components::hk_kd_tree_building_utils_allocate_buffers(Ptr, i32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(2, 0x14),
            Region(3, 4),
            Region(0, 8),
            Region(6, 0x14),
            Region(7, 4),
            Set32(Member(2, 0x10), At(3)),
            Set32(Member(6, 0x10), At(7)),
            Answer(0x00c8_5750, &[At(2), At(6)]),
            Slot(3, 4, &[Sample(4)]),
            Slot(7, 4, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d9_d840,
        components::hk_kd_tree_building_utils_deallocate_buffers(Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 8),
                Region(3, 0x14),
                Region(4, 4),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(7, 0x10), At(8)),
                Answer(0x00c8_5750, &[At(3), At(7)]),
                Slot(4, 8, &[Sample(5)]),
                Slot(8, 8, &[Sample(9)]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Bits(0x8000_0001)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_7960, components::hk_array_install_table_and_call() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 0x14),
                Region(9, 0x14),
                Set32(Member(0, 0x10), At(1)),
                Answer(0x00c8_5750, &[At(0), At(9)]),
                Slot(1, 4, &[At(2)]),
                Answer(0x00cb_1fe0, &[Sample(11)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_79c0, components::install_table_and_call_2() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 0xc),
                Set32(Member(0, 0x10), At(1)),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
                Answer(0x00d8_7790, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_7a20, components::construct_2() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 0x1c),
                Set32(Member(0, 0x10), At(1)),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
                Answer(0x00d8_7790, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00db_85e0,
        components::hk_version_patch_manager_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(4, 0x14),
                Region(5, 4),
                Region(7, 0x14),
                Region(11, 0x14),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(11, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00db_7f50, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4), At(7), At(11)]),
                Slot(5, 8, &[Sample(6)]),
                Answer(0x00cb_1e40, &[Sample(9)]),
                Answer(0x00a2_9680, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(7, 0x14),
                Region(11, 0x14),
                Set32(Member(0, 8), Zero),
                Set32(Member(11, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(7), At(11)]),
                Answer(0x00cb_1e40, &[Sample(9)]),
                Answer(0x00a2_9680, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(7, 0x14),
                Region(11, 0x14),
                Region(12, 4),
                Set32(Member(0, 8), Zero),
                Set32(Member(11, 0x10), At(12)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00c8_5750, &[At(7), At(11)]),
                Answer(0x00cb_1e40, &[Sample(9)]),
                Answer(0x00a2_9680, &[Sample(10)]),
                Slot(12, 0x10, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00db_a3d0,
        components::hk_serialize_multi_map_u64_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(5, 0x14),
                Region(0, 0xc),
                Region(6, 4),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1), At(5)]),
                Answer(0x00cb_1e40, &[Sample(3)]),
                Answer(0x00a2_9680, &[Sample(4)]),
                Slot(6, 0x10, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(5, 0x14),
                Region(0, 0xc),
                Set32(Member(5, 0x10), Bits(0x3436_0000)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(5)]),
                Answer(0x00cb_1e40, &[Sample(3)]),
                Answer(0x00a2_9680, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00db_a430,
        components::hk_serialize_multi_map_char_ptr_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(5, 0x14),
                Region(0, 0xc),
                Region(6, 4),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1), At(5)]),
                Answer(0x00cb_1a90, &[Sample(3)]),
                Answer(0x00a2_9680, &[Sample(4)]),
                Slot(6, 0x10, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(5, 0x14),
                Region(0, 0xc),
                Set32(Member(5, 0x10), Bits(0x3436_0000)),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(5)]),
                Answer(0x00cb_1a90, &[Sample(3)]),
                Answer(0x00a2_9680, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00db_a490,
        components::hkversionpatchmanager_release(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_b520, components::hk_data_world_native_find_class(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)]), Answer(0x00d8_7800, &[Bits(1)])],
                &[
                    Arguments(&[Zero, Zero]),
                    Region(5, 0x14),
                    Region(6, 4),
                    Region(7, 0x14),
                    Set32(Member(5, 0x10), At(6)),
                    Answer(0x00c8_5750, &[At(5)]),
                    Slot(6, 4, &[At(7)]),
                    Answer(0x00d8_74d0, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0xc),
                    Region(3, 4),
                    Region(5, 0x14),
                    Region(6, 4),
                    Region(7, 0x14),
                    Set32(Member(0, 8), At(3)),
                    Set32(Member(5, 0x10), At(6)),
                    Answer(0x00d8_7800, &[Zero]),
                    Slot(3, 0x10, &[Sample(4)]),
                    Answer(0x00c8_5750, &[At(5)]),
                    Slot(6, 4, &[At(7)]),
                    Answer(0x00d8_74d0, &[Sample(14)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00db_b5a0, components::hk_data_world_native_find_object(Ptr, Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(3, 0x14),
                Region(4, 4),
                Region(5, 0x18),
                Region(2, 8),
                Region(0, 0x10),
                Region(11, 4),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(2, 4), Zero),
                Set32(Member(0, 0xc), At(11)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[At(5)]),
                Slot(11, 0x10, &[Sample(13)]),
                Answer(0x00d8_73b0, &[Sample(14)]),
                Answer(0x00db_a760, &[Sample(16)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1), At(2)]),
                Region(3, 0x14),
                Region(4, 4),
                Region(5, 0x18),
                Region(2, 8),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(2, 4), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[At(5)]),
                Answer(0x00d8_73b0, &[Sample(14)]),
                Answer(0x00db_a760, &[Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00dbb620() {
    Diff::new(entry!(0x00db_b620, components::hk_data_world_native_get_contents(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x14),
                Region(3, 4),
                Region(4, 0x18),
                Set32(Member(2, 0x10), At(3)),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 4, &[At(4)]),
                Answer(0x00d8_73d0, &[Sample(9)]),
                Answer(0x00db_a760, &[Sample(11)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_bd90, components::hk_data_array_native_as_array(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x103e_1bcf)]),
                    Region(0, 0x2c),
                    Region(7, 0xa),
                    Region(9, 0x14),
                    Region(10, 4),
                    Region(11, 6),
                    Set32(Member(0, 0x18), Bits(0xdf1c_6c02)),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(0, 0x28), Bits(0x400)),
                    Set32(Member(9, 0x10), At(10)),
                    Answer(0x00d8_68a0, &[At(7)]),
                    Answer(0x00c8_5750, &[At(9)]),
                    Slot(10, 4, &[At(11)]),
                    Answer(0x00db_bb90, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x1b32_182f)]),
                    Region(0, 0x2c),
                    Region(15, 0x14),
                    Region(16, 4),
                    Region(17, 6),
                    Region(3, 0x18),
                    Set32(Member(0, 0x18), Bits(0x0ba2_ecf0)),
                    Set32(Member(0, 0x10), At(3)),
                    Set32(Member(0, 0x28), Zero),
                    Set32(Member(15, 0x10), At(16)),
                    Answer(0x00c8_5750, &[At(15)]),
                    Slot(16, 4, &[At(17)]),
                    Answer(0x00db_bb90, &[Sample(21)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_be50, components::hk_data_ref_counted_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,6), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Answer(0x00c8_5750, &[At(3)]), Slot(4,8, &[Sample(6)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00db_c0c0, components::hk_data_array_native_swizzle_object_member(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x24), Region(3,0x14), Region(8,0x14), Region(9,4), Region(10,6), Set8(Member(3,0xc),Bits(0x18)), Set32(Member(8,0x10),At(9)), Answer(0x00d4_6fe0, &[At(3)]), Answer(0x00c8_5750, &[At(8)]), Slot(9,4, &[At(10)]), Answer(0x00d8_6940, &[Sample(12)]), Answer(0x00d8_6920, &[Sample(13)]), Answer(0x00db_bb90, &[Sample(17)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x24), Region(3,0x14), Region(8,0x14), Region(9,4), Region(10,6), Set8(Member(3,0xc),Bits(0x1f)), Set32(Member(8,0x10),At(9)), Answer(0x00d4_6fe0, &[At(3)]), Answer(0x00c8_5750, &[At(8)]), Slot(9,4, &[At(10)]), Answer(0x00d8_6940, &[Sample(12)]), Answer(0x00d8_6920, &[Sample(13)]), Answer(0x00db_bb90, &[Sample(17)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x24), Region(3,0x14), Region(8,0x14), Region(9,4), Region(10,6), Set8(Member(3,0xc),Bits(0x9f)), Set32(Member(8,0x10),At(9)), Answer(0x00d4_6fe0, &[At(3)]), Answer(0x00c8_5750, &[At(8)]), Slot(9,4, &[At(10)]), Answer(0x00d8_6940, &[Sample(12)]), Answer(0x00d8_6920, &[Sample(13)]), Answer(0x00db_bb90, &[Sample(17)])]], false).run().assert_same();
    Diff::new(entry!(0x00dc_0460, components::writer_destructor(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0x10),
                    Region(0, 0x58),
                    Region(3, 4),
                    Region(8, 0x10),
                    Region(14, 0x14),
                    Set32(Member(2, 0xc), At(3)),
                    Set32(Member(0, 0x54), Zero),
                    Set32(Member(8, 0xc), Zero),
                    Set32(Member(0, 0x48), Bits(0x8000_0000)),
                    Answer(0x00dc_03d0, &[Sample(1)]),
                    Answer(0x00c8_5750, &[At(2), At(8), At(14)]),
                    Slot(3, 0x10, &[Sample(7)]),
                    Answer(0x00db_e950, &[Sample(16)]),
                    Answer(0x00d8_77d0, &[Sample(17), Sample(18)]),
                    Answer(0x00d6_0590, &[Sample(19)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0x10),
                    Region(0, 0x58),
                    Region(8, 0x10),
                    Region(14, 0x14),
                    Set32(Member(2, 0xc), Bits(0x3433_0000)),
                    Set32(Member(0, 0x54), Bits(0x8000_0000)),
                    Set32(Member(8, 0xc), Zero),
                    Set32(Member(0, 0x48), Bits(0x8000_0000)),
                    Answer(0x00dc_03d0, &[Sample(1)]),
                    Answer(0x00c8_5750, &[At(2), At(8), At(14)]),
                    Answer(0x00db_e950, &[Sample(16)]),
                    Answer(0x00d8_77d0, &[Sample(17), Sample(18)]),
                    Answer(0x00d6_0590, &[Sample(19)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 0x10),
                    Region(0, 0x58),
                    Region(8, 0x10),
                    Region(9, 4),
                    Region(14, 0x14),
                    Set32(Member(2, 0xc), Bits(0x3433_0000)),
                    Set32(Member(0, 0x54), Bits(0x8000_0000)),
                    Set32(Member(8, 0xc), At(9)),
                    Set32(Member(0, 0x48), Zero),
                    Answer(0x00dc_03d0, &[Sample(1)]),
                    Answer(0x00c8_5750, &[At(2), At(8), At(14)]),
                    Slot(9, 0x10, &[Sample(13)]),
                    Answer(0x00db_e950, &[Sample(16)]),
                    Answer(0x00d8_77d0, &[Sample(17), Sample(18)]),
                    Answer(0x00d6_0590, &[Sample(19)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_43a0, components::copier_destructor(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x30),
                    Region(2, 4),
                    Region(7, 0x14),
                    Region(10, 0x14),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(0, 0x2c), Zero),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 0), Zero),
                    Answer(0x00c8_5750, &[At(1), At(7), At(10)]),
                    Slot(2, 0x10, &[Sample(6)]),
                    Answer(0x00dc_3b60, &[Sample(9)]),
                    Answer(0x00cb_1a90, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x30),
                    Region(7, 0x14),
                    Region(10, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 0), Zero),
                    Answer(0x00c8_5750, &[At(1), At(7), At(10)]),
                    Answer(0x00dc_3b60, &[Sample(9)]),
                    Answer(0x00cb_1a90, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x30),
                    Region(7, 0x14),
                    Region(10, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Bits(1)),
                    Set32(Member(0, 0), Zero),
                    Answer(0x00c8_5750, &[At(1), At(7), At(10)]),
                    Answer(0x00dc_3b60, &[Sample(9)]),
                    Answer(0x00cb_1a90, &[Sample(12)]),
                    Answer(0x00c9_05b0, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x30),
                    Region(7, 0x14),
                    Region(10, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x00c8_5750, &[At(1), At(7), At(10)]),
                    Answer(0x00dc_3b60, &[Sample(9)]),
                    Answer(0x00cb_1a90, &[Sample(12)]),
                    Answer(0x00c9_05b0, &[Sample(16)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dc_7cc0,
        components::hk_data_world_dict_set_class_parent(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(1, 4),
                Region(3, 0x1c),
                Region(2, 4),
                Region(5, 0xc),
                Region(7, 0xc),
                Region(0, 0xc),
                Set32(Member(1, 0), At(3)),
                Set32(Member(2, 0), At(5)),
                Set32(Member(3, 0x18), At(7)),
                Set32(Member(7, 8), Zero),
                Slot(3, 0x10, &[Sample(4)]),
                Answer(0x00dc_aaf0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(1, 4),
                Region(3, 0x1c),
                Region(2, 4),
                Region(7, 0xc),
                Region(0, 0xc),
                Set32(Member(1, 0), At(3)),
                Set32(Member(2, 0), Zero),
                Set32(Member(3, 0x18), At(7)),
                Set32(Member(7, 8), Zero),
                Slot(3, 0x10, &[Sample(4)]),
                Answer(0x00dc_aaf0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(1, 4),
                Region(3, 0x1c),
                Region(2, 4),
                Region(0, 0xc),
                Set32(Member(1, 0), At(3)),
                Set32(Member(2, 0), Zero),
                Set32(Member(3, 0x18), Zero),
                Slot(3, 0x10, &[Sample(4)]),
                Answer(0x00dc_aaf0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1), At(2)]),
                Region(1, 4),
                Region(3, 0x1c),
                Region(2, 4),
                Region(7, 0xc),
                Region(0, 0xc),
                Set32(Member(1, 0), At(3)),
                Set32(Member(2, 0), Zero),
                Set32(Member(3, 0x18), At(7)),
                Set32(Member(7, 8), Bits(1)),
                Slot(3, 0x10, &[Sample(4)]),
                Slot(7, 0, &[Sample(9)]),
                Answer(0x00dc_aaf0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dc_8030, components::hk_data_world_dict_construct(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(3, 0x14),
                    Region(4, 4),
                    Set32(Member(3, 0x10), At(4)),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 4, &[Bits(1)]),
                    Answer(0x00dc_7fd0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(3, 0x14),
                    Region(4, 4),
                    Set32(Member(3, 0x10), At(4)),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 4, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_8cd0, components::array_of_tuples_implementation_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x24), Region(2,0xc), Set32(Member(0,0x20),At(2)), Set32(Member(2,8),Bits(1)), Slot(2,0, &[Sample(5)])], &[Arguments(&[At(0), Zero]), Region(0,0x24), Region(2,0xc), Set32(Member(0,0x20),At(2)), Set32(Member(2,8),Zero)], &[Arguments(&[At(0), Bits(1)]), Region(0,0x24), Region(2,0xc), Region(7,0x14), Region(8,4), Set32(Member(0,0x20),At(2)), Set32(Member(2,8),Zero), Set32(Member(7,0x10),At(8)), Answer(0x00c8_5750, &[At(7)]), Slot(8,8, &[Sample(10)])]], false).run().assert_same();
    Diff::new(entry!(0x00dd_0530, components::hk_string_ptr_construct(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x48),
                Region(11, 0x14),
                Region(12, 4),
                Region(13, 0x1c),
                Set32(Member(11, 0x10), At(12)),
                Answer(0x00cf_3f40, &[Sample(2)]),
                Answer(0x00c9_0510, &[Sample(8)]),
                Answer(0x00c8_5750, &[At(11)]),
                Slot(12, 4, &[At(13)]),
                Answer(0x00cb_0a60, &[Sample(20)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_6ec0, components::update_offset_2(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(3, 0x18),
                    Region(4, 4),
                    Region(7, 0x18),
                    Region(8, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(3, 0x14), At(4)),
                    Set32(Member(7, 0x14), At(8)),
                    Answer(0x00c8_5750, &[At(3), At(7)]),
                    Slot(4, 8, &[Sample(5)]),
                    Slot(8, 8, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_eff0, components::hk_monitor_stream_analyzer_node_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[Zero, Bits(1)]), Answer(0x00e0_d0a0, &[Sample(2)])], &[Arguments(&[Zero, Zero]), Answer(0x00e0_d0a0, &[Sample(2)])], &[Arguments(&[Bits(0x8000_0000), Bits(1)]), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Answer(0x00e0_d0a0, &[Sample(2)]), Answer(0x00c8_5750, &[At(3)]), Slot(4,8, &[Sample(5)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00dd_f240,
        components::hk_stream_statistics_collector_dtor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(2, 0x14),
                Region(6, 0x14),
                Region(7, 4),
                Set32(Member(6, 0x10), At(7)),
                Set32(Member(0, 0x1c), Zero),
                Answer(0x00c8_5750, &[At(2), At(6)]),
                Answer(0x00cb_1a90, &[Sample(4)]),
                Answer(0x00a2_9680, &[Sample(5)]),
                Slot(7, 0x10, &[Sample(11)]),
                Answer(0x00d0_6f70, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(2, 0x14),
                Region(6, 0x14),
                Set32(Member(6, 0x10), Bits(0x3437_0000)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(2), At(6)]),
                Answer(0x00cb_1a90, &[Sample(4)]),
                Answer(0x00a2_9680, &[Sample(5)]),
                Answer(0x00d0_6f70, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00de_10e0, components::hkp_user_convex_radius_builder_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x14), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x10),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x14), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x10),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x14), Region(9,0x14), Region(10,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x10),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Answer(0x00c8_5750, &[At(2), At(9)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(0x00df_b7e0, components::hka_wavelet_compressed_animation_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x70), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x6c),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)]), Answer(0x00df_b720, &[Sample(8)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x70), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x6c),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)]), Answer(0x00df_b720, &[Sample(8)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x70), Region(9,0x14), Region(10,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x6c),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Answer(0x00c8_5750, &[At(2), At(9)]), Answer(0x00df_b720, &[Sample(8)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00df_bf70,
        components::hkpvehicledefaultsuspensionclass_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00dfc150() {
    Diff::new(entry!(
        0x00df_c150,
        components::hkpvehicledataclass_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xa4),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0xa0), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x94), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xa4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x94), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0xa4),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x94), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_db90,
        components::hkx_sparsely_animated_int_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_dcb0, components::hkx_sparsely_animated_enum_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x24), Set32(Member(0,0x20),Bits(1)), Answer(0x00c9_05b0, &[Sample(3)]), Answer(0x00df_db90, &[Sample(4)])], &[Arguments(&[At(0), Zero]), Region(0,0x24), Set32(Member(0,0x20),Zero), Answer(0x00df_db90, &[Sample(4)])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x24), Region(5,0x14), Region(6,4), Set32(Member(0,0x20),Zero), Set32(Member(5,0x10),At(6)), Answer(0x00df_db90, &[Sample(4)]), Answer(0x00c8_5750, &[At(5)]), Slot(6,8, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00df_ed30,
        components::hkpvehicledefaulttransmissionclass_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x34),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x24), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x34),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x30), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x24), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x34),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x30), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x24), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_f640, components::hkp_display_binding_data_rigid_body_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x10), Set32(Member(0,0xc),Bits(1)), Set32(Member(0,8),Zero), Answer(0x00c9_05b0, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,0x10), Set32(Member(0,0xc),Zero), Set32(Member(0,8),Zero)], &[Arguments(&[At(0), Zero]), Region(0,0x10), Set32(Member(0,0xc),Zero), Set32(Member(0,8),Bits(1)), Answer(0x00c9_05b0, &[Sample(5)])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x10), Region(7,0x14), Region(8,4), Set32(Member(0,0xc),Zero), Set32(Member(0,8),Zero), Set32(Member(7,0x10),At(8)), Answer(0x00c8_5750, &[At(7)]), Slot(8,8, &[Sample(10)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00e0_1a50,
        components::hkxsparselyanimatedboolclass_clear(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x20),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_1ef0, components::hkx_mesh_user_channel_info_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(5,0x14), Region(0,6), Region(6,4), Set32(Member(5,0x10),At(6)), Answer(0x00cb_0c00, &[Sample(2), Sample(3)]), Answer(0x00e3_eaa0, &[Sample(4)]), Answer(0x00c8_5750, &[At(5)]), Slot(6,8, &[Sample(8)])], &[Arguments(&[Bits(0x3430_0000), Zero]), Answer(0x00cb_0c00, &[Sample(2), Sample(3)]), Answer(0x00e3_eaa0, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x00e0_22d0, components::hkx_material_effect_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x1c), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x18),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)]), Answer(0x00cb_0c00, &[Sample(8)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x1c), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x18),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)]), Answer(0x00cb_0c00, &[Sample(8)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x1c), Region(10,0x14), Region(11,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x18),Bits(0x8000_0000)), Set32(Member(10,0x10),At(11)), Answer(0x00c8_5750, &[At(2), At(10)]), Answer(0x00cb_0c00, &[Sample(8)]), Slot(11,8, &[Sample(13)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00e0_23c0,
        components::hkxindexbufferclass_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x24),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x24),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x24),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_28e0,
        components::hk_relocation_info_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(4, 0x14),
                Region(5, 4),
                Region(7, 0x14),
                Region(13, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Set32(Member(0, 0x30), Bits(1)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00e0_29d0, &[Sample(2)]),
                Answer(0x00d8_77d0, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4), At(7), At(13), At(19), At(25)]),
                Slot(5, 8, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(7, 0x14),
                Region(13, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x2c), Bits(0x8000_0000)),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(7), At(13), At(19), At(25)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(19, 0x14),
                Region(25, 0x14),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(13, 0x10), Zero),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(7), At(13), At(19), At(25)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Region(19, 0x14),
                Region(25, 0x14),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(19, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(7), At(13), At(19), At(25)]),
                Slot(8, 0x10, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Region(19, 0x14),
                Region(20, 4),
                Region(25, 0x14),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(19, 0x10), At(20)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(25, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(7), At(13), At(19), At(25)]),
                Slot(8, 0x10, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
                Slot(20, 0x10, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(7, 0x14),
                Region(8, 4),
                Region(13, 0x14),
                Region(14, 4),
                Region(19, 0x14),
                Region(20, 4),
                Region(25, 0x14),
                Region(26, 4),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x2c), Zero),
                Set32(Member(13, 0x10), At(14)),
                Set32(Member(0, 0x20), Zero),
                Set32(Member(19, 0x10), At(20)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(25, 0x10), At(26)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(7), At(13), At(19), At(25)]),
                Slot(8, 0x10, &[Sample(12)]),
                Slot(14, 0x10, &[Sample(18)]),
                Slot(20, 0x10, &[Sample(24)]),
                Slot(26, 0x10, &[Sample(30)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_2c70,
        components::hk_platform_object_writer_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(6, 0x14),
                Region(7, 4),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(6, 0x10), At(7)),
                Answer(0x00c9_05b0, &[Sample(3)]),
                Answer(0x00e0_2d40, &[Sample(5)]),
                Answer(0x00c8_5750, &[At(6)]),
                Slot(7, 8, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00c9_05b0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_3e20, components::save_cstring(Ptr, Ptr, Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                    Region(6, 4),
                    Region(8, 0x14),
                    Region(1, 0xc),
                    Region(13, 0x18),
                    Set32(Member(1, 8), Bits(2)),
                    Set32(Member(1, 4), Bits(2)),
                    Set32(Member(1, 0), At(13)),
                    Answer(0x00d6_0800, &[Sample(4), At(6)]),
                    Answer(0x00e0_3360, &[Sample(5)]),
                    Slot(6, 0x20, &[Sample(7)]),
                    Answer(0x00c8_5750, &[At(8)]),
                    Answer(0x00c9_0940, &[Sample(12)]),
                    Answer(0x00cb_10d0, &[Sample(16)]),
                    Answer(0x00d6_07b0, &[Sample(17)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                    Region(6, 4),
                    Region(8, 0x14),
                    Region(1, 0xc),
                    Region(13, 0x18),
                    Set32(Member(1, 8), Zero),
                    Set32(Member(1, 4), Bits(2)),
                    Set32(Member(1, 0), At(13)),
                    Answer(0x00d6_0800, &[Sample(4), At(6)]),
                    Answer(0x00e0_3360, &[Sample(5)]),
                    Slot(6, 0x20, &[Sample(7)]),
                    Answer(0x00c8_5750, &[At(8)]),
                    Answer(0x00cb_10d0, &[Sample(16)]),
                    Answer(0x00d6_07b0, &[Sample(17)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e1_8a50, components::hkgp_mesh_destructor(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe4),
                    Region(3, 0x14),
                    Region(4, 4),
                    Region(9, 0x14),
                    Region(15, 0x14),
                    Set32(Member(3, 0x10), At(4)),
                    Set32(Member(0, 0xe0), Zero),
                    Set32(Member(9, 0x10), Zero),
                    Set32(Member(0, 0xd4), Bits(0x8000_0000)),
                    Set32(Member(15, 0x10), Zero),
                    Set32(Member(0, 0xc8), Bits(0x8000_0000)),
                    Answer(0x00e1_57f0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(3), At(9), At(15)]),
                    Slot(4, 0x10, &[Sample(8)]),
                    Answer(0x00d9_be30, &[Sample(22)]),
                    Answer(0x00d9_c010, &[Sample(23)]),
                    Answer(0x00e2_34e0, &[Sample(24), Sample(26)]),
                    Answer(0x00e2_3860, &[Sample(25), Sample(27)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe4),
                    Region(3, 0x14),
                    Region(9, 0x14),
                    Region(15, 0x14),
                    Set32(Member(3, 0x10), Bits(0x3434_0000)),
                    Set32(Member(0, 0xe0), Bits(0x8000_0000)),
                    Set32(Member(9, 0x10), Zero),
                    Set32(Member(0, 0xd4), Bits(0x8000_0000)),
                    Set32(Member(15, 0x10), Zero),
                    Set32(Member(0, 0xc8), Bits(0x8000_0000)),
                    Answer(0x00e1_57f0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(3), At(9), At(15)]),
                    Answer(0x00d9_be30, &[Sample(22)]),
                    Answer(0x00d9_c010, &[Sample(23)]),
                    Answer(0x00e2_34e0, &[Sample(24), Sample(26)]),
                    Answer(0x00e2_3860, &[Sample(25), Sample(27)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe4),
                    Region(3, 0x14),
                    Region(9, 0x14),
                    Region(10, 4),
                    Region(15, 0x14),
                    Set32(Member(3, 0x10), Bits(0x3434_0000)),
                    Set32(Member(0, 0xe0), Bits(0x8000_0000)),
                    Set32(Member(9, 0x10), At(10)),
                    Set32(Member(0, 0xd4), Zero),
                    Set32(Member(15, 0x10), Zero),
                    Set32(Member(0, 0xc8), Bits(0x8000_0000)),
                    Answer(0x00e1_57f0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(3), At(9), At(15)]),
                    Slot(10, 0x10, &[Sample(14)]),
                    Answer(0x00d9_be30, &[Sample(22)]),
                    Answer(0x00d9_c010, &[Sample(23)]),
                    Answer(0x00e2_34e0, &[Sample(24), Sample(26)]),
                    Answer(0x00e2_3860, &[Sample(25), Sample(27)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe4),
                    Region(3, 0x14),
                    Region(9, 0x14),
                    Region(10, 4),
                    Region(15, 0x14),
                    Region(16, 4),
                    Set32(Member(3, 0x10), Bits(0x3434_0000)),
                    Set32(Member(0, 0xe0), Bits(0x8000_0000)),
                    Set32(Member(9, 0x10), At(10)),
                    Set32(Member(0, 0xd4), Zero),
                    Set32(Member(15, 0x10), At(16)),
                    Set32(Member(0, 0xc8), Zero),
                    Answer(0x00e1_57f0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(3), At(9), At(15)]),
                    Slot(10, 0x10, &[Sample(14)]),
                    Slot(16, 0x10, &[Sample(20)]),
                    Answer(0x00d9_be30, &[Sample(22)]),
                    Answer(0x00d9_c010, &[Sample(23)]),
                    Answer(0x00e2_34e0, &[Sample(24), Sample(26)]),
                    Answer(0x00e2_3860, &[Sample(25), Sample(27)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_1e00, components::hkgp_mesh_line_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Answer(0x00c8_5750, &[At(3)]), Slot(4,8, &[Sample(5)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00e2_1e30, components::hkgp_mesh_triangle_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Answer(0x00c8_5750, &[At(3)]), Slot(4,8, &[Sample(5)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00e2_2d50, components::hkgp_mesh_welding_policy_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Answer(0x00c8_5750, &[At(3)]), Slot(4,8, &[Sample(5)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
}

#[test]
fn slots_from_00e22d80() {
    Diff::new(entry!(0x00e2_2d80, components::hkgp_mesh_collide_shape_triangle_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Answer(0x00c8_5750, &[At(3)]), Slot(4,8, &[Sample(5)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00e2_2db0, components::hkgp_mesh_nearest_feature_policy_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Answer(0x00c8_5750, &[At(3)]), Slot(4,8, &[Sample(5)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00e2_3800, components::hkgp_mesh_internals_simple_collector_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x10), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0xc),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x10), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0xc),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x10), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0xc),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)]), Answer(0x0040_1030, &[Sample(9)])]], false).run().assert_same();
    Diff::new(entry!(0x00e2_3af0, components::hkgpmesh_destruct(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(2, 0x14),
                    Region(0, 0xc),
                    Region(3, 4),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00c8_5750, &[At(2)]),
                    Slot(3, 0x10, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(2, 0x14),
                    Region(0, 0xc),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(2)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(2, 0x14),
                    Region(0, 0xc),
                    Region(8, 0x14),
                    Region(9, 4),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Set32(Member(8, 0x10), At(9)),
                    Answer(0x00c8_5750, &[At(2), At(8)]),
                    Slot(9, 8, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_3b50, components::hkgp_abstract_mesh_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,6), Region(7,0x14), Region(8,4), Set32(Member(7,0x10),At(8)), Answer(0x00e2_34e0, &[Sample(3), Sample(5)]), Answer(0x00e2_3860, &[Sample(4), Sample(6)]), Answer(0x00c8_5750, &[At(7)]), Slot(8,8, &[Sample(10)])], &[Arguments(&[At(0), Zero]), Region(0,4), Answer(0x00e2_34e0, &[Sample(3), Sample(5)]), Answer(0x00e2_3860, &[Sample(4), Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(0x00e2_4760, components::hk_array_update_offset(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x10),
                    Region(2, 4),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 0x10, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x10),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0xc), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_4de0, components::hkgp_abstract_mesh_triangulator_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,6), Region(7,0x14), Region(8,4), Set32(Member(7,0x10),At(8)), Answer(0x00e2_3a10, &[Sample(3)]), Answer(0x00e2_3d70, &[Sample(4)]), Answer(0x00e2_39c0, &[Sample(5)]), Answer(0x00e2_3cf0, &[Sample(6)]), Answer(0x00c8_5750, &[At(7)]), Slot(8,8, &[Sample(10)])], &[Arguments(&[At(0), Zero]), Region(0,4), Answer(0x00e2_3a10, &[Sample(3)]), Answer(0x00e2_3d70, &[Sample(4)]), Answer(0x00e2_39c0, &[Sample(5)]), Answer(0x00e2_3cf0, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(0x00e2_7400, components::hkgpmesh_destruct_2(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x250),
                    Set32(Member(0, 0x24c), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x250),
                    Region(2, 0x14),
                    Region(3, 4),
                    Set32(Member(0, 0x24c), Bits(0x8000_0000)),
                    Set32(Member(2, 0x10), At(3)),
                    Answer(0x00c8_5750, &[At(2)]),
                    Answer(0x00e2_5f00, &[Sample(4)]),
                    Slot(3, 8, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_7df0, components::hkgp_triangulator_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x4c), Region(5,0x14), Region(6,4), Set32(Member(5,0x10),At(6)), Set32(Member(0,0x48),Zero), Answer(0x00e2_75d0, &[Sample(3)]), Answer(0x00e2_3c70, &[Sample(4)]), Answer(0x00c8_5750, &[At(5)]), Slot(6,0x10, &[Sample(10)]), Answer(0x00e2_3a10, &[Sample(12)]), Answer(0x00e2_3d70, &[Sample(13)]), Answer(0x00e2_39c0, &[Sample(14)]), Answer(0x00e2_3cf0, &[Sample(15)])], &[Arguments(&[At(0), Zero]), Region(0,0x4c), Region(5,0x14), Set32(Member(5,0x10),Bits(0x3436_0000)), Set32(Member(0,0x48),Bits(0x8000_0000)), Answer(0x00e2_75d0, &[Sample(3)]), Answer(0x00e2_3c70, &[Sample(4)]), Answer(0x00c8_5750, &[At(5)]), Answer(0x00e2_3a10, &[Sample(12)]), Answer(0x00e2_3d70, &[Sample(13)]), Answer(0x00e2_39c0, &[Sample(14)]), Answer(0x00e2_3cf0, &[Sample(15)])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x4c), Region(5,0x14), Region(16,0x14), Region(17,4), Set32(Member(5,0x10),Bits(0x3436_0000)), Set32(Member(0,0x48),Bits(0x8000_0000)), Set32(Member(16,0x10),At(17)), Answer(0x00e2_75d0, &[Sample(3)]), Answer(0x00e2_3c70, &[Sample(4)]), Answer(0x00c8_5750, &[At(5), At(16)]), Answer(0x00e2_3a10, &[Sample(12)]), Answer(0x00e2_3d70, &[Sample(13)]), Answer(0x00e2_39c0, &[Sample(14)]), Answer(0x00e2_3cf0, &[Sample(15)]), Slot(17,8, &[Sample(19)])]], false).run().assert_same();
    Diff::new(entry!(0x00e2_ed00, components::hk_memory_resource_container_create_resource(Ptr, u32, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Region(8,4), Region(12,0x14), Region(0,0x1c), Set32(Member(4,0x10),At(5)), Set32(Member(0,0x18),Zero), Set32(Member(0,0x14),Zero), Set32(Member(0,0x10),Zero), Answer(0x00c8_5750, &[At(4), At(12)]), Slot(5,4, &[At(6)]), Answer(0x00e2_e9e0, &[At(8)]), Slot(8,0x14, &[Sample(9)]), Slot(8,0x20, &[Sample(10)]), Answer(0x00c9_0510, &[Sample(11)]), Answer(0x00c9_0940, &[Sample(16)]), Answer(0x00c9_05b0, &[Sample(20), Sample(21)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Region(8,4), Region(12,0x14), Region(0,0x1c), Set32(Member(4,0x10),At(5)), Set32(Member(0,0x18),Zero), Set32(Member(0,0x14),Bits(1)), Set32(Member(0,0x10),Bits(0xffff_fffc)), Answer(0x00c8_5750, &[At(4), At(12)]), Slot(5,4, &[At(6)]), Answer(0x00e2_e9e0, &[At(8)]), Slot(8,0x14, &[Sample(9)]), Slot(8,0x20, &[Sample(10)]), Answer(0x00c9_0510, &[Sample(11)]), Answer(0x00c9_05b0, &[Sample(20), Sample(21)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,6), Region(8,4), Region(12,0x14), Region(0,0x1c), Region(17,0x14), Set32(Member(4,0x10),At(5)), Set32(Member(0,0x18),Zero), Set32(Member(0,0x14),Bits(4)), Set32(Member(0,0x10),At(17)), Answer(0x00c8_5750, &[At(4), At(12)]), Slot(5,4, &[At(6)]), Answer(0x00e2_e9e0, &[At(8)]), Slot(8,0x14, &[Sample(9)]), Slot(8,0x20, &[Sample(10)]), Answer(0x00c9_0510, &[Sample(11), Sample(18)]), Answer(0x00c9_05b0, &[Sample(20), Sample(21)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00e3_9400,
        components::hkpvehicleinstance_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 8), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x18),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_e760,
        components::hkxvertexbuffer_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x68),
                Region(2, 4),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x64), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 0x10, &[Sample(6)]),
                Answer(0x00df_d680, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x68),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x64), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1)]),
                Answer(0x00df_d680, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e4_5460,
        components::hk_queue_hkp_rigid_body_p_set_capacity(Ptr, i32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0xc000_0001)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(0xe000_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0001)]),
                Region(0, 8),
                Region(3, 0x14),
                Region(4, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0), Zero),
                Set32(Member(13, 0x10), At(14)),
                Answer(0x00c8_5750, &[At(3), At(13)]),
                Slot(4, 4, &[Sample(5)]),
                Slot(14, 8, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 8),
                Region(3, 0x14),
                Region(4, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0), Zero),
                Set32(Member(13, 0x10), At(14)),
                Answer(0x00c8_5750, &[At(3), At(13)]),
                Slot(4, 4, &[Sample(5)]),
                Slot(14, 8, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Region(4, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0), Bits(0x800)),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Zero),
                Set32(Member(13, 0x10), At(14)),
                Answer(0x00c8_5750, &[At(3), At(13)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00cb_1260, &[Sample(10)]),
                Slot(14, 8, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Region(4, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0), Bits(0x800)),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Member(0, 8), Zero),
                Set32(Member(13, 0x10), At(14)),
                Answer(0x00c8_5750, &[At(3), At(13)]),
                Slot(4, 4, &[Sample(5)]),
                Slot(14, 8, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Region(4, 4),
                Region(13, 0x14),
                Region(14, 4),
                Set32(Member(0, 4), Bits(0x8000_0000)),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0), Bits(0x800)),
                Set32(Member(0, 0x10), Bits(0x0002_0000)),
                Set32(Member(0, 0xc), Bits(0x8000_0001)),
                Set32(Member(0, 8), Zero),
                Set32(Member(13, 0x10), At(14)),
                Answer(0x00c8_5750, &[At(3), At(13)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00cb_1260, &[Sample(11), Sample(12)]),
                Slot(14, 8, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Region(4, 4),
                Set32(Member(0, 4), Zero),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0), Bits(0x800)),
                Set32(Member(0, 0x10), Bits(0x0002_0000)),
                Set32(Member(0, 0xc), Bits(0x8000_0001)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00cb_1260, &[Sample(11), Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_5910, components::query_slot(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), At(5), At(6), Sample(7), Sample(8)]), Region(5,4), Region(6,4), Slot(5,0x10, &[Sample(9)]), Slot(6,0x10, &[Sample(10)]), Answer(0x00e4_55f0, &[Sample(11)])]], false).run().assert_same();
    Diff::new(entry!(0x00e4_6f20, components::hkpballgun_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x54),
                    Region(5, 0x14),
                    Region(6, 4),
                    Set32(Member(5, 0x10), At(6)),
                    Answer(0x00e4_66a0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(5)]),
                    Slot(6, 4, &[Zero]),
                    Answer(0x00e4_5460, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Answer(0x00e4_66a0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0x54),
                    Region(5, 0x14),
                    Region(6, 4),
                    Set32(Member(5, 0x10), At(6)),
                    Answer(0x00e4_66a0, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(5)]),
                    Slot(6, 4, &[Bits(1)]),
                    Answer(0x00e4_6e80, &[Sample(8)]),
                    Answer(0x00e4_5460, &[Sample(11)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_7390, components::queue_release_storage(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(3, 0x14),
                    Region(4, 4),
                    Set32(Member(0, 4), Bits(1)),
                    Set32(Member(3, 0x10), At(4)),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 8, &[Sample(5)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 8), Set32(Member(0, 4), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_00e48740() {
    Diff::new(entry!(0x00e4_8740, components::destruct_5(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(3, 0x14),
                    Region(4, 4),
                    Set32(Member(3, 0x10), At(4)),
                    Set32(Member(0, 0x14), Zero),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 0x10, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(3, 0x14),
                    Set32(Member(3, 0x10), Bits(0x3434_0000)),
                    Set32(Member(0, 0x14), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00c68e30() {
    Diff::new(entry!(
        0x00c6_8e30,
        components::bhk_world_set_debug_object_color(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0xc),
                Region(0, 0x88),
                Set32(Member(1, 8), Bits(1)),
                Set32(Member(0, 0x84), Zero),
                Set32(Member(0, 0x80), Bits(0x0400_0000)),
                Set32(Member(0, 0x7c), Bits(0xe000_0000)),
                Answer(0x00c8_5750, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0xc),
                Region(0, 0x88),
                Set32(Member(1, 8), Zero),
                Set32(Member(0, 0x84), Zero),
                Set32(Member(0, 0x80), Bits(0x0400_0000)),
                Set32(Member(0, 0x7c), Bits(0xe000_0000)),
                Answer(0x00c8_5750, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0xc),
                Region(0, 0x88),
                Region(4, 0x14),
                Set32(Member(1, 8), Zero),
                Set32(Member(0, 0x84), Bits(0x0800_0000)),
                Set32(Member(0, 0x80), Bits(0x0800_0000)),
                Set32(Member(0, 0x7c), Bits(0xc000_0000)),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00c9_0940, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0xc),
                Region(0, 0x88),
                Region(4, 0x14),
                Region(9, 0x18),
                Set32(Member(1, 8), Zero),
                Set32(Member(0, 0x84), Bits(2)),
                Set32(Member(0, 0x80), Bits(2)),
                Set32(Member(0, 0x7c), At(9)),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00c9_0940, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_4820,
        components::initialize_offset(u32, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x0aaa_aaab), Bits(1)]),
                Region(0, 0x21f),
                Set8(Member(0, 0x43), Bits(1)),
                Set8(Member(0, 0x21e), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0aaa_aaab), Zero]),
                Region(0, 0x21f),
                Set8(Member(0, 0x21e), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(0x0aaa_aaab), Bits(0x80)]),
                Region(0, 0x21f),
                Set8(Member(0, 0x43), Zero),
                Set8(Member(0, 0x21d), Zero),
                Set8(Member(0, 0x21e), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c7_6030, components::bhkragdollcontroller_destruct_7(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xc),
                    Answer(0x00b6_01a0, &[Sample(3)]),
                    Answer(0x00aa_10f0, &[Sample(5)]),
                    Answer(0x00aa_4060, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Answer(0x00b6_01a0, &[Sample(3)]),
                    Answer(0x00aa_10f0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c7_6070, components::bhkragdollcontroller_destruct_8(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xc),
                    Answer(0x00b6_01a0, &[Sample(3)]),
                    Answer(0x00aa_10f0, &[Sample(5)]),
                    Answer(0x00aa_4060, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Answer(0x00b6_01a0, &[Sample(3)]),
                    Answer(0x00aa_10f0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c7_60b0, components::bhkragdollcontroller_destruct_9(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xc),
                    Answer(0x00b6_01a0, &[Sample(3)]),
                    Answer(0x00aa_10f0, &[Sample(5)]),
                    Answer(0x00aa_4060, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Answer(0x00b6_01a0, &[Sample(3)]),
                    Answer(0x00aa_10f0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c7_6220, components::bhkragdollcontroller_get_offset(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(4)]),
                    Region(0, 0x24),
                    Region(2, 0x14),
                    Set32(Member(0, 0x20), At(2)),
                    Set32(Member(2, 0x10), Bits(0x8000_0000)),
                ],
                &[
                    Arguments(&[At(0), Bits(4)]),
                    Region(0, 0x24),
                    Region(2, 0x14),
                    Region(4, 0x24),
                    Set32(Member(0, 0x20), At(2)),
                    Set32(Member(2, 0x10), Bits(8)),
                    Set32(Member(0, 8), At(4)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c7_62f0, components::bhkragdollcontroller_get_offset_2(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4c),
                    Set32(Member(0, 0x48), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2bc),
                    Region(1, 0x24),
                    Region(3, 0x14),
                    Set32(Member(0, 0x48), At(1)),
                    Set32(Member(0, 0x2b8), Bits(4)),
                    Set32(Member(1, 0x20), At(3)),
                    Set32(Member(3, 0x10), Bits(0x8000_0000)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x2bc),
                    Region(1, 0x24),
                    Region(3, 0x14),
                    Region(5, 0x24),
                    Set32(Member(0, 0x48), At(1)),
                    Set32(Member(0, 0x2b8), Bits(4)),
                    Set32(Member(1, 0x20), At(3)),
                    Set32(Member(3, 0x10), Bits(8)),
                    Set32(Member(1, 8), At(5)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c8_4e20,
        components::bhk_shape_copy_cinfo(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(2, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), At(2)),
            ],
            &[Arguments(&[Zero, At(1)]), Region(1, 4)],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_d170,
        components::bhk_rigid_body_set_position(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00a2_9680, &[Sample(3), Sample(5)]),
                Answer(0x00ca_8800, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_d1a0,
        components::bhk_rigid_body_set_rotation(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00a2_9680, &[Sample(3), Sample(5)]),
                Answer(0x00ca_8830, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_04e0,
        components::hkreferencedobject_initialize_globals()
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Region(0, 0x10),
                Set32(Global(0x0126_81d4), At(0)),
                Set32(Member(0, 0xc), Bits(1)),
                Set32(Global(0x0126_81d8), Sample(2)),
                Answer(0x00fd_f04c, &[Sample(3)]),
                Answer(0x00fd_f100, &[Sample(4)]),
            ],
            &[
                Arguments(&[]),
                Region(0, 0x10),
                Set32(Global(0x0126_81d4), At(0)),
                Set32(Member(0, 0xc), Bits(0x4000_0001)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_9ce0,
        components::hkdebugdisplay_update_enter_critical_section(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(4, 0x14),
                Region(9, 0x14),
                Set32(Member(0, 0x10), Bits(4)),
                Set32(Member(0, 0xc), Bits(4)),
                Set32(Member(0, 8), At(9)),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00c9_0940, &[Sample(8)]),
                Answer(0x00fd_f100, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Region(9, 0x14),
                Set32(Member(0, 0x10), Bits(4)),
                Set32(Member(0, 0xc), Bits(0x8000_0004)),
                Set32(Member(0, 8), At(9)),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00c8_5750, &[Bits(0x3434_0000)]),
                Answer(0x00fd_f100, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_d100,
        components::hkp_motion_construct(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x120)],
            &[Arguments(&[At(0), Zero]), Region(0, 4)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_d130,
        components::hkpentity_construct(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x120)],
            &[Arguments(&[At(0), Zero]), Region(0, 4)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_d190,
        components::hkpentity_construct_2(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x120)],
            &[Arguments(&[At(0), Zero]), Region(0, 4)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_d1c0,
        components::hkpentity_construct_3(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x120)],
            &[Arguments(&[At(0), Zero]), Region(0, 4)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00c9d1f0() {
    Diff::new(entry!(
        0x00c9_d1f0,
        components::hkpentity_construct_4(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x120)],
            &[Arguments(&[At(0), Zero]), Region(0, 4)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_d220,
        components::hkpentity_construct_5(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x120)],
            &[Arguments(&[At(0), Zero]), Region(0, 4)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00ca_a1c0, components::bhklimitedhingeconstraint_construct() -> u32))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8188), Sample(4)),
                    Set32(Global(0x0126_8318), Sample(5)),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00c8_7c30, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_ba90, components::hkp_all_cd_point_collector_add_root_cd_point(Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x1c), Region(2,0x14), Set32(Member(0,0x14),Zero), Set32(Member(0,0x18),Zero), Answer(0x00c8_5750, &[At(2)]), Answer(0x00c9_0940, &[Sample(6)]), Answer(0x0062_12c0, &[Sample(8)])], &[Arguments(&[At(0), Sample(1)]), Region(0,0x1c), Set32(Member(0,0x14),Zero), Set32(Member(0,0x18),Bits(1)), Answer(0x00c8_5750, &[Bits(0x3432_0000)]), Answer(0x0062_12c0, &[Sample(8)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00ca_da30,
        components::hkp_character_proxy_add_character_proxy_listener(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x8c),
                Region(2, 0x14),
                Region(7, 0x14),
                Set32(Member(0, 0x88), Bits(4)),
                Set32(Member(0, 0x84), Bits(4)),
                Set32(Member(0, 0x80), At(7)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c9_0940, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x8c),
                Region(7, 0x14),
                Set32(Member(0, 0x88), Bits(4)),
                Set32(Member(0, 0x84), Bits(0x8000_0004)),
                Set32(Member(0, 0x80), At(7)),
                Answer(0x00c8_5750, &[Bits(0x3432_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_0ad0, components::str_ndup(i32, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(0x10), Sample(1)]),
                    Region(3, 0x14),
                    Region(5, 0x11),
                    Answer(0x00cb_10d0, &[Bits(0x11)]),
                    Answer(0x00c8_5750, &[At(3)]),
                    Answer(0x00c8_5690, &[At(5)]),
                    Answer(0x00cb_10b0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Bits(0x10), Sample(1)]),
                    Region(3, 0x14),
                    Region(5, 0x11),
                    Answer(0x00cb_10d0, &[Bits(0x10)]),
                    Answer(0x00c8_5750, &[At(3)]),
                    Answer(0x00c8_5690, &[At(5)]),
                    Answer(0x00cb_10b0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_0b10, components::assign(i32, Ptr, Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Zero, At(2)]),
                    Region(2, 4),
                    Set32(Member(2, 0), Bits(1)),
                ],
                &[
                    Arguments(&[Zero, Zero, At(2)]),
                    Region(2, 4),
                    Region(4, 0x14),
                    Set32(Member(2, 0), Bits(0x0020_0001)),
                    Set32(Global(0x0126_8358), Sample(7)),
                    Answer(0x00c8_5750, &[At(4)]),
                    Answer(0x00c8_56c0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Zero, Zero, At(2)]),
                    Region(2, 4),
                    Set32(Member(2, 0), Bits(0x0020_0000)),
                    Set32(Global(0x0126_8358), Sample(7)),
                ],
                &[
                    Arguments(&[Zero, Bits(2), At(2)]),
                    Region(2, 4),
                    Set32(Member(2, 0), Bits(0x0020_0000)),
                    Answer(0x00cb_0ad0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[Bits(u32::MAX), Bits(2), At(2)]),
                    Region(2, 4),
                    Region(4, 0x14),
                    Set32(Member(2, 0), Bits(0x0020_0001)),
                    Answer(0x00c8_5750, &[At(4)]),
                    Answer(0x00c8_56c0, &[Sample(6)]),
                    Answer(0x00cb_0aa0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_11b0, components::hkstring_initialize(Ptr, i32, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(0x10), Sample(2)]),
                    Region(4, 0x11),
                    Answer(0x00cb_10d0, &[Bits(0x11)]),
                    Answer(0x00c8_5690, &[At(4)]),
                    Answer(0x00cb_10b0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Sample(0), Bits(0x10), Sample(2)]),
                    Region(4, 0x11),
                    Answer(0x00cb_10d0, &[Bits(0x10)]),
                    Answer(0x00c8_5690, &[At(4)]),
                    Answer(0x00cb_10b0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_1980, components::hk_map_base_u32_get(Ptr, u32, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), At(2)]),
                    Region(0, 0xc),
                    Region(5, 0x18),
                    Region(2, 4),
                    Set32(Member(0, 8), Bits(0x4000_0000)),
                    Set32(Member(0, 0), At(5)),
                    Answer(0x00cb_18f0, &[Bits(2)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x3432_0000)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(0xc000_0000)),
                    Answer(0x00cb_18f0, &[Bits(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_3ca0, components::hkp_world_operation_util_add_constraint_immediately(Ptr, Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Bits(1)]), Region(0,0xa8), Set32(Member(0,0x94),Zero), Set8(Member(0,0x9c),Zero), Set32(Member(0,0x8c),Zero), Set32(Member(0,0xa4),Zero), Answer(0x00d2_7ac0, &[Sample(4)]), Answer(0x00d0_0960, &[Sample(5)])], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0xa8), Set32(Member(0,0x94),Zero), Set8(Member(0,0x9c),Zero), Set32(Member(0,0x8c),Zero), Set32(Member(0,0xa4),Zero), Answer(0x00d2_7ac0, &[Sample(4)])], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0x98), Set32(Member(0,0x94),Bits(1)), Answer(0x00d2_7ac0, &[Sample(4)])], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0xa8), Set32(Member(0,0x94),Zero), Set8(Member(0,0x9c),Zero), Set32(Member(0,0x8c),Bits(1)), Set32(Member(0,0xa4),Zero), Answer(0x00d2_7ac0, &[Sample(4)]), Answer(0x00c9_1120, &[Sample(8)])], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0xa8), Set32(Member(0,0x94),Zero), Set8(Member(0,0x9c),Zero), Set32(Member(0,0x8c),Zero), Set32(Member(0,0xa4),Bits(1)), Set32(Member(0,0x90),Zero), Answer(0x00d2_7ac0, &[Sample(4)])], &[Arguments(&[At(0), Sample(1), Zero]), Region(0,0xa8), Set32(Member(0,0x94),Zero), Set8(Member(0,0x9c),Zero), Set32(Member(0,0x8c),Zero), Set32(Member(0,0xa4),Bits(1)), Set32(Member(0,0x90),Bits(1)), Answer(0x00d2_7ac0, &[Sample(4)]), Answer(0x00c9_1140, &[Sample(11)])]], false).run().assert_same();
    Diff::new(entry!(0x00cb_99a0, components::bhkragdolltemplate_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8188), Sample(6)),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c8_9dd0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8188), Sample(6)),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c8_9dd0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_9a10, components::bhkragdolltemplate_construct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8188), Sample(5)),
                    Set32(Global(0x0126_830c), Sample(7)),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c8_9dd0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8188), Sample(5)),
                    Set32(Global(0x0126_830c), Sample(7)),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c8_9dd0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_9b80, components::bhkragdolltemplate_construct_5(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8188), Sample(5)),
                    Set32(Global(0x0126_860c), Sample(7)),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c8_9dd0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8188), Sample(5)),
                    Set32(Global(0x0126_860c), Sample(7)),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c8_9dd0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_b0c0, components::bhkragdolltemplate_query_operator_new() -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x00cb_af20, &[Sample(1)]),
                    Answer(0x00a5_b950, &[Sample(2)]),
                ],
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[Zero]),
                    Answer(0x00a5_b950, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cc_06f0, components::hk_array_stream_writer_constructor(Ptr, Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x14),
                Region(1, 0xc),
                Region(9, 0x14),
                Region(13, 0x11),
                Set32(Member(1, 4), Bits(0x10)),
                Set32(Member(1, 8), Bits(9)),
                Set32(Member(1, 0), At(13)),
                Answer(0x00c8_5750, &[At(9)]),
                Answer(0x00c9_08c0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x14),
                Region(1, 0xc),
                Region(9, 0x14),
                Region(13, 0x11),
                Set32(Member(1, 4), Bits(0x10)),
                Set32(Member(1, 8), Bits(0x2000_0009)),
                Set32(Member(1, 0), At(13)),
                Answer(0x00c8_5750, &[At(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x14),
                Region(1, 0xc),
                Region(9, 0x14),
                Region(13, 0x11),
                Set32(Member(1, 4), Bits(0x10)),
                Set32(Member(1, 8), Bits(1)),
                Set32(Member(1, 0), At(13)),
                Answer(0x00c8_5750, &[At(9)]),
                Answer(0x00c9_08c0, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cd_12e0, components::hkvisualdebugger_update_array_reserve_more(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(2,0x14), Region(0,0x5c), Set32(Member(0,0x58),Zero), Set32(Member(0,0x54),Zero), Set32(Member(0,0x50),Zero), Answer(0x00c8_5750, &[At(2)]), Answer(0x00c9_0940, &[Sample(6)]), Answer(0x00cb_0c10, &[Sample(9)])], &[Arguments(&[At(0), Sample(1)]), Region(2,0x14), Region(0,0x5c), Set32(Member(0,0x58),Zero), Set32(Member(0,0x54),Bits(1)), Set32(Member(0,0x50),Zero), Answer(0x00c8_5750, &[At(2)]), Answer(0x00cb_0a60, &[Sample(8)]), Answer(0x00cb_0c10, &[Sample(9)])]], false).run().assert_same();
}

#[test]
fn conditions_from_00cd13c0() {
    Diff::new(entry!(
        0x00cd_13c0,
        components::hkvisualdebugger_update_offset(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(3, 0x14),
                Region(0, 0x4c),
                Region(8, 0x14),
                Region(10, 0x14),
                Region(15, 0x24),
                Set32(Member(0, 0x3c), Bits(4)),
                Set32(Member(0, 0x38), Bits(4)),
                Set32(Member(0, 0x34), At(8)),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(0, 0x44), Bits(8)),
                Set32(Member(0, 0x40), At(15)),
                Answer(0x00c8_5750, &[At(3), At(10)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(3, 0x14),
                Region(0, 0x4c),
                Region(8, 0x14),
                Region(10, 0x14),
                Region(15, 0x24),
                Set32(Member(0, 0x3c), Zero),
                Set32(Member(0, 0x38), Bits(4)),
                Set32(Member(0, 0x34), At(8)),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(0, 0x44), Bits(8)),
                Set32(Member(0, 0x40), At(15)),
                Answer(0x00c8_5750, &[At(3), At(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(3, 0x14),
                Region(0, 0x4c),
                Region(8, 0x14),
                Region(10, 0x14),
                Region(15, 0x24),
                Set32(Member(0, 0x3c), Zero),
                Set32(Member(0, 0x38), Bits(4)),
                Set32(Member(0, 0x34), At(8)),
                Set32(Member(0, 0x48), Bits(8)),
                Set32(Member(0, 0x44), Bits(8)),
                Set32(Member(0, 0x40), At(15)),
                Answer(0x00c8_5750, &[At(3), At(10)]),
                Answer(0x00c9_0940, &[Sample(14)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_2b50,
        components::hkp_aabb_phantom_add_overlapping_collidable(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xdd),
                Region(8, 0x14),
                Set32(Member(0, 0xd4), Bits(4)),
                Set32(Member(0, 0xd8), Zero),
                Set32(Member(0, 0xd0), At(8)),
                Answer(0x00ca_94c0, &[Zero]),
                Answer(0x00c8_5750, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x00ca_94c0, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xdd),
                Region(3, 0x14),
                Region(8, 0x14),
                Set32(Member(0, 0xd4), Bits(4)),
                Set32(Member(0, 0xd8), Bits(4)),
                Set32(Member(0, 0xd0), At(8)),
                Answer(0x00ca_94c0, &[Zero]),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_4e30,
        components::hkp_binary_action_get_entities(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x20),
                Region(1, 0xc),
                Region(3, 0x14),
                Region(8, 0x18),
                Set32(Member(1, 8), Bits(4)),
                Set32(Member(1, 4), Bits(4)),
                Set32(Member(1, 0), At(8)),
                Answer(0x00c8_5750, &[At(3), Zero]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x20),
                Region(1, 0xc),
                Region(8, 0x18),
                Set32(Member(1, 8), Bits(4)),
                Set32(Member(1, 4), Bits(0x8000_0004)),
                Set32(Member(1, 0), At(8)),
                Answer(0x00c8_5750, &[Bits(0x3433_0000), Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x20),
                Region(1, 0xc),
                Region(8, 0x18),
                Region(11, 0x14),
                Set32(Member(1, 8), Bits(5)),
                Set32(Member(1, 4), Bits(4)),
                Set32(Member(1, 0), At(8)),
                Answer(0x00c8_5750, &[Bits(0x3433_0000), At(11)]),
                Answer(0x00c9_0940, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_4450,
        components::hkjobqueue_update_offset(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xeb),
                Region(3, 0x1c),
                Region(2, 0x34),
                Set32(Member(0, 0x18), At(3)),
                Set8(Member(0, 0xea), Bits(8)),
                Set16(Member(2, 0x32), Bits(1)),
                Answer(0x00d0_4400, &[At(2)]),
                Answer(0x00d0_43c0, &[Sample(8)]),
                Answer(0x00d0_4420, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xeb),
                Region(3, 0x1c),
                Region(2, 0x34),
                Set32(Member(0, 0x18), At(3)),
                Set8(Member(0, 0xea), Bits(8)),
                Set16(Member(2, 0x32), Zero),
                Answer(0x00d0_4400, &[At(2)]),
                Answer(0x00d0_4420, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_4990,
        components::hk_job_queue_release_one_waiting_thread(Ptr, i32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(8), At(2)]),
                Region(0, 0x9c),
                Region(2, 0x34),
                Set32(Member(0, 0x8c), Bits(9)),
                Set16(Member(2, 0x32), Bits(1)),
                Answer(0x00d0_43c0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(8), Bits(0x3432_0000)]),
                Region(0, 0x90),
                Set32(Member(0, 0x8c), Bits(8)),
                Answer(0x00d0_48e0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0008), At(2)]),
                Region(0, 0x90),
                Region(2, 0x34),
                Set32(Member(0, 0x8c), Bits(8)),
                Set16(Member(2, 0x32), Zero),
                Answer(0x00d0_48e0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_4a20,
        components::hkjobqueue_update_array_reserve_more(Ptr, u32, u8, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(0, 0x1ac),
                Region(9, 0x1c),
                Set32(Member(0, 0x1a4), Bits(0x2aaa_aaac)),
                Set32(Member(0, 0x1a8), Bits(0x2aaa_aaac)),
                Set32(Member(0, 0x1a0), At(9)),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00c9_0940, &[Sample(8)]),
                Answer(0x00d0_4590, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(0, 0x1ac),
                Region(9, 0x1c),
                Set32(Member(0, 0x1a4), Bits(0x2aaa_aaac)),
                Set32(Member(0, 0x1a8), Zero),
                Set32(Member(0, 0x1a0), At(9)),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00d0_4590, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_64a0,
        components::physics_system_add_rigid_body(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x14),
                Region(8, 0x14),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(0, 0xc), Bits(4)),
                Set32(Member(0, 8), At(8)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c8_5750, &[Zero]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Zero])],
            &[
                Arguments(&[At(0), Bits(0x2000_0000)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Region(8, 0x14),
                Set32(Member(0, 0x10), Bits(4)),
                Set32(Member(0, 0xc), Bits(4)),
                Set32(Member(0, 8), At(8)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_64f0,
        components::physics_system_add_phantom(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x38),
                Region(8, 0x14),
                Set32(Member(0, 0x34), Zero),
                Set32(Member(0, 0x30), Bits(4)),
                Set32(Member(0, 0x2c), At(8)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c8_5750, &[Zero]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Zero])],
            &[
                Arguments(&[At(0), Bits(0x2000_0000)]),
                Region(0, 0x38),
                Region(3, 0x14),
                Region(8, 0x14),
                Set32(Member(0, 0x34), Bits(4)),
                Set32(Member(0, 0x30), Bits(4)),
                Set32(Member(0, 0x2c), At(8)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_6540,
        components::physics_system_add_constraint(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x20),
                Region(8, 0x14),
                Set32(Member(0, 0x1c), Zero),
                Set32(Member(0, 0x18), Bits(4)),
                Set32(Member(0, 0x14), At(8)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c8_5750, &[Zero]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Zero])],
            &[
                Arguments(&[At(0), Bits(0x2000_0000)]),
                Region(0, 0x20),
                Region(3, 0x14),
                Region(8, 0x14),
                Set32(Member(0, 0x1c), Bits(4)),
                Set32(Member(0, 0x18), Bits(4)),
                Set32(Member(0, 0x14), At(8)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_6590,
        components::physics_system_add_action(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x2c),
                Region(8, 0x14),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(0, 0x24), Bits(4)),
                Set32(Member(0, 0x20), At(8)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c8_5750, &[Zero]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Zero])],
            &[
                Arguments(&[At(0), Bits(0x2000_0000)]),
                Region(0, 0x2c),
                Region(3, 0x14),
                Region(8, 0x14),
                Set32(Member(0, 0x28), Bits(4)),
                Set32(Member(0, 0x24), Bits(4)),
                Set32(Member(0, 0x20), At(8)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_7470,
        components::hkp_simulation_island_add_action(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(2, 0x14),
                Region(7, 0x14),
                Region(1, 0x10),
                Set32(Member(0, 0x40), Bits(4)),
                Set32(Member(0, 0x3c), Bits(4)),
                Set32(Member(0, 0x38), At(7)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c9_0940, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(7, 0x14),
                Region(1, 0x10),
                Set32(Member(0, 0x40), Bits(4)),
                Set32(Member(0, 0x3c), Bits(0x8000_0004)),
                Set32(Member(0, 0x38), At(7)),
                Answer(0x00c8_5750, &[Bits(0x3432_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_7da0,
        components::hkpphantom_update_array_reserve_more(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x14),
                Region(0, 0xa4),
                Region(7, 0x14),
                Set32(Member(0, 0x9c), Bits(4)),
                Set32(Member(0, 0xa0), Bits(4)),
                Set32(Member(0, 0x98), At(7)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c9_0940, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x14),
                Region(0, 0xa4),
                Region(7, 0x14),
                Set32(Member(0, 0x9c), Bits(4)),
                Set32(Member(0, 0xa0), Zero),
                Set32(Member(0, 0x98), At(7)),
                Answer(0x00c8_5750, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_7de0,
        components::hkp_phantom_add_phantom_overlap_listener(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x14),
                Region(0, 0x98),
                Region(7, 0x14),
                Set32(Member(0, 0x90), Bits(4)),
                Set32(Member(0, 0x94), Bits(4)),
                Set32(Member(0, 0x8c), At(7)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c9_0940, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x14),
                Region(0, 0x98),
                Region(7, 0x14),
                Set32(Member(0, 0x90), Bits(4)),
                Set32(Member(0, 0x94), Zero),
                Set32(Member(0, 0x8c), At(7)),
                Answer(0x00c8_5750, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_8330, components::delete_post_simulation_listener(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_8350, components::delete_kd_tree_cast_collector(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_8c90,
        components::push_back_to_active_list(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x25),
                Set8(Member(0, 0x24), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x50),
                Region(9, 0x14),
                Set8(Member(0, 0x24), Bits(0x80)),
                Set32(Member(0, 0x4c), Zero),
                Set32(Member(0, 0x48), Bits(4)),
                Set32(Member(0, 0x44), At(9)),
                Answer(0x00d0_8400, &[Sample(3)]),
                Answer(0x00c8_5750, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x50),
                Region(4, 0x14),
                Region(9, 0x14),
                Set8(Member(0, 0x24), Bits(0x80)),
                Set32(Member(0, 0x4c), Bits(4)),
                Set32(Member(0, 0x48), Bits(4)),
                Set32(Member(0, 0x44), At(9)),
                Answer(0x00d0_8400, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00c9_0940, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00d0a130() {
    Diff::new(entry!(0x00d0_a130, components::delete_aabb_query_collector(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a150, components::delete_aabb16_query_collector(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_0800, components::update_add_agent(Ptr, Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 8),
                    Region(3, 0x3b),
                    Region(5, 0x2b),
                    Region(2, 0x7c),
                    Region(8, 0x18),
                    Region(10, 0x1c74),
                    Set32(Member(0, 4), At(2)),
                    Set32(Member(1, 0), At(3)),
                    Set8(Member(3, 5), Bits(0x20)),
                    Set32(Member(1, 4), At(5)),
                    Set8(Member(5, 5), Bits(0x10)),
                    Set8(Member(5, 0x2a), Bits(0x30)),
                    Set32(Member(2, 0x78), At(8)),
                    Set8(Member(3, 0x3a), Zero),
                    Set32(Member(8, 0), At(10)),
                    Set8(Member(10, 0x1be0), Bits(1)),
                    Answer(0x00cc_0f40, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 8),
                    Region(1, 8),
                    Region(3, 0x3b),
                    Region(5, 0x2b),
                    Region(2, 0x7c),
                    Region(8, 4),
                    Region(10, 0x1be1),
                    Set32(Member(0, 4), At(2)),
                    Set32(Member(1, 0), At(3)),
                    Set8(Member(3, 5), Bits(0x20)),
                    Set32(Member(1, 4), At(5)),
                    Set8(Member(5, 5), Bits(0x10)),
                    Set8(Member(5, 0x2a), Bits(0x30)),
                    Set32(Member(2, 0x78), At(8)),
                    Set8(Member(3, 0x3a), Zero),
                    Set32(Member(8, 0), At(10)),
                    Set8(Member(10, 0x1be0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_ba90, components::hkgp_mesh_prism_policy_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00d1_bab0, components::hkgp_mesh_internals_triangle_overlap_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00d2_b2f0, components::get_entities(Ptr, Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(2, 0x14),
                    Region(0, 0x1c),
                    Region(7, 0x14),
                    Set32(Member(1, 8), Bits(4)),
                    Set32(Member(1, 4), Bits(4)),
                    Set32(Member(1, 0), At(7)),
                    Answer(0x00c8_5750, &[At(2)]),
                    Answer(0x00c9_0940, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(0, 0x1c),
                    Region(7, 0x14),
                    Set32(Member(1, 8), Bits(4)),
                    Set32(Member(1, 4), Bits(0x8000_0004)),
                    Set32(Member(1, 0), At(7)),
                    Answer(0x00c8_5750, &[Bits(0x3432_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_b600,
        components::hk_default_error_section_begin(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x20),
                Region(3, 0x14),
                Region(8, 0x14),
                Set32(Member(0, 0x18), Bits(4)),
                Set32(Member(0, 0x1c), Bits(4)),
                Set32(Member(0, 0x14), At(8)),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x20),
                Region(8, 0x14),
                Set32(Member(0, 0x18), Bits(0x8000_0004)),
                Set32(Member(0, 0x1c), Bits(4)),
                Set32(Member(0, 0x14), At(8)),
                Answer(0x00c8_5750, &[Bits(0x3433_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_1e50, components::update_argument_2(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x17),
                    Region(1, 0x28),
                    Region(2, 0x14),
                    Region(7, 0x14),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 0x24), Bits(4)),
                    Set32(Member(1, 0x20), Bits(4)),
                    Set32(Member(1, 0x1c), At(7)),
                    Answer(0x00c8_5750, &[At(2)]),
                    Answer(0x00c9_0940, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x17),
                    Region(1, 0x28),
                    Region(7, 0x14),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 0x24), Bits(4)),
                    Set32(Member(1, 0x20), Bits(0x8000_0004)),
                    Set32(Member(1, 0x1c), At(7)),
                    Answer(0x00c8_5750, &[Bits(0x3432_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_1ea0, components::update_argument_3(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(1, 0x28),
                    Region(2, 0x14),
                    Region(7, 0x14),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 0x24), Bits(4)),
                    Set32(Member(1, 0x20), Bits(4)),
                    Set32(Member(1, 0x1c), At(7)),
                    Answer(0x00c8_5750, &[At(2)]),
                    Answer(0x00c9_0940, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(1, 0x28),
                    Region(7, 0x14),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 0x24), Bits(4)),
                    Set32(Member(1, 0x20), Bits(0x8000_0004)),
                    Set32(Member(1, 0x1c), At(7)),
                    Answer(0x00c8_5750, &[Bits(0x3432_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_2ba0, components::update_step(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(2, 0x28),
                    Region(3, 0x14),
                    Region(8, 0x14),
                    Set32(Member(0, 4), At(2)),
                    Set32(Member(2, 0x24), Bits(4)),
                    Set32(Member(2, 0x20), Bits(4)),
                    Set32(Member(2, 0x1c), At(8)),
                    Answer(0x00c8_5750, &[At(3)]),
                    Answer(0x00c9_0940, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(2, 0x28),
                    Region(8, 0x14),
                    Set32(Member(0, 4), At(2)),
                    Set32(Member(2, 0x24), Bits(4)),
                    Set32(Member(2, 0x20), Bits(0x8000_0004)),
                    Set32(Member(2, 0x1c), At(8)),
                    Answer(0x00c8_5750, &[Bits(0x3433_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d5_2be0,
        components::update_argument_4(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 8),
                Region(3, 0x34),
                Region(4, 0x14),
                Region(9, 0x18),
                Region(16, 0x24),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 0x24), Bits(4)),
                Set32(Member(3, 0x20), Bits(4)),
                Set32(Member(3, 0x1c), At(9)),
                Set32(Member(3, 0x30), Zero),
                Set32(Member(3, 0x2c), Bits(8)),
                Set32(Member(3, 0x28), At(16)),
                Answer(0x00c8_5750, &[At(4), Zero, Zero]),
                Answer(0x00c9_0940, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 8),
                Region(3, 0x34),
                Region(9, 0x18),
                Region(16, 0x24),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 0x24), Bits(0x84)),
                Set32(Member(3, 0x20), Bits(4)),
                Set32(Member(3, 0x1c), At(9)),
                Set32(Member(3, 0x30), Zero),
                Set32(Member(3, 0x2c), Bits(8)),
                Set32(Member(3, 0x28), At(16)),
                Answer(0x00c8_5750, &[Bits(0x3434_0000), Zero, Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 8),
                Region(3, 0x34),
                Region(9, 0x18),
                Region(11, 0x14),
                Region(16, 0x24),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 0x24), Bits(0x84)),
                Set32(Member(3, 0x20), Bits(4)),
                Set32(Member(3, 0x1c), At(9)),
                Set32(Member(3, 0x30), Bits(8)),
                Set32(Member(3, 0x2c), Bits(8)),
                Set32(Member(3, 0x28), At(16)),
                Answer(0x00c8_5750, &[Bits(0x3434_0000), At(11), Zero]),
                Answer(0x00c9_0940, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 8),
                Region(3, 0x34),
                Region(9, 0x18),
                Region(11, 0x14),
                Region(16, 0x24),
                Region(18, 0x14),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 0x24), Bits(5)),
                Set32(Member(3, 0x20), Bits(4)),
                Set32(Member(3, 0x1c), At(9)),
                Set32(Member(3, 0x30), Bits(8)),
                Set32(Member(3, 0x2c), Bits(8)),
                Set32(Member(3, 0x28), At(16)),
                Answer(0x00c8_5750, &[Bits(0x3434_0000), At(11), At(18)]),
                Answer(0x00c9_0940, &[Sample(15), Sample(20)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_2ca0, components::update_in_order_2(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0x28),
                    Region(2, 0x14),
                    Region(7, 0x14),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 0x24), Bits(4)),
                    Set32(Member(1, 0x20), Bits(4)),
                    Set32(Member(1, 0x1c), At(7)),
                    Answer(0x00c8_5750, &[At(2)]),
                    Answer(0x00c9_0940, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Region(1, 0x28),
                    Region(7, 0x14),
                    Set32(Member(0, 4), At(1)),
                    Set32(Member(1, 0x24), Bits(4)),
                    Set32(Member(1, 0x20), Bits(0x8000_0004)),
                    Set32(Member(1, 0x1c), At(7)),
                    Answer(0x00c8_5750, &[Bits(0x3432_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_f2d0, components::hk_leak_detect_allocator_buf_realloc(Ptr, u32, i32, Ptr) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Zero, At(3)]), Region(3,4), Set32(Member(3,0),Bits(2)), Answer(0x00d5_f0a0, &[Sample(5)]), Answer(0x00d2_caa0, &[Sample(6)]), Answer(0x00d5_f150, &[Sample(7)])], &[Arguments(&[Sample(0), Sample(1), Bits(0x3680_0000), At(3)]), Region(3,4), Set32(Member(3,0),Bits(0x3600_0001)), Answer(0x00d5_f0a0, &[Sample(5)]), Answer(0x00d2_caa0, &[Sample(6)]), Answer(0x00d5_f150, &[Sample(7)])]], false).run().assert_same();
    Diff::new(
        entry!(0x00d5_fc40, components::hk_free_list_allocator_can_alloc_total(Ptr, u32) -> bool),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xa98),
                Set32(Member(0, 0xe8), Bits(0x8810_1000)),
                Set32(Member(0, 0x1c), Bits(0x7efd_fef5)),
                Set32(Member(0, 0x20), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xa98),
                Set32(Member(0, 0xe8), Bits(0x0500_17a0)),
                Set32(Member(0, 0x1c), Bits(0xe300_0f85)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d6_0bb0, components::hk_process_scalar_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 4)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_0bd0, components::hk_process_handler_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
}

#[test]
fn conditions_from_00d62650() {
    Diff::new(entry!(
        0x00d6_2650,
        components::invoke_add_listener(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(0x20), Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_2680,
        components::invoke_remove_listener(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_18e0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(0x20), Sample(1)]),
                Answer(0x00c9_18e0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_49f0,
        components::invoke_world_add_post_simulation_listener(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(0x20), Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_4a20,
        components::invoke_world_remove_post_simulation_listener(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_18e0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(0x20), Sample(1)]),
                Answer(0x00c9_18e0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_7b90, components::invoke_in_order(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00c9_c670, &[Sample(2)]),
                    Answer(0x00cb_1fb0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Bits(0x30), Sample(1)]),
                    Answer(0x00c9_c670, &[Sample(2)]),
                    Answer(0x00cb_1fb0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_7bc0, components::invoke_in_order_2(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00c9_c670, &[Sample(2)]),
                    Answer(0x00cb_1fb0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Bits(0x30), Sample(1)]),
                    Answer(0x00c9_c670, &[Sample(2)]),
                    Answer(0x00cb_1fb0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_a220,
        components::hkp_midphase_viewer_invoke_add_listener(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(0x20), Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_a250,
        components::invoke_remove_listener_2(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_18e0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(0x20), Sample(1)]),
                Answer(0x00c9_18e0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d9_bef0,
        components::hkaabbtree_update_array_reserve_more(Ptr, u16)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x14),
                Region(0, 0x18),
                Region(7, 0x12),
                Set32(Member(0, 0x10), Bits(8)),
                Set32(Member(0, 0x14), Bits(8)),
                Set32(Member(0, 0xc), At(7)),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c9_0940, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x14),
                Region(0, 0x18),
                Region(7, 0x12),
                Set32(Member(0, 0x10), Bits(8)),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0xc), At(7)),
                Answer(0x00c8_5750, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_7d00, components::hkversionpatchmanager_query_string_map_get_with_default(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Zero])], &[Arguments(&[Sample(0), Bits(1)]), Answer(0x00d8_7800, &[Zero]), Answer(0x00cb_1410, &[Sample(3)]), Answer(0x00d8_74d0, &[Sample(4)])], &[Arguments(&[Sample(0), Bits(1)]), Answer(0x00d8_7800, &[Bits(1)])]], false).run().assert_same();
    Diff::new(entry!(0x00db_a5d0, components::hk_serialize_deprecated_load_old_packfile(u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), At(3)]), Region(3,4), Answer(0x00cb_0c10, &[Sample(5)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Zero])]], false).run().assert_same();
    Diff::new(entry!(0x00db_a5f0, components::hk_serialize_deprecated_load_old_packfile_on_heap(u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), At(3)]), Region(3,4), Answer(0x00cb_0c10, &[Sample(5)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Zero])]], false).run().assert_same();
    Diff::new(entry!(
        0x00db_b490,
        components::hk_data_world_native_set_class_registry(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
                Answer(0x00c9_0510, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00db_da80,
        components::hkp_packfile_writer_add_import(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Region(4, 0x24),
                Region(6, 0x14),
                Region(9, 0x14),
                Set32(Member(0, 8), At(4)),
                Answer(0x00cb_1930, &[Bits(0x1555_5556)]),
                Answer(0x00c8_5750, &[At(6), At(9)]),
                Answer(0x00cb_1870, &[Sample(8), Sample(11)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1), Sample(2)]),
                Region(6, 0x14),
                Region(9, 0x14),
                Answer(0x00cb_1930, &[Bits(0x9555_5556)]),
                Answer(0x00c8_5750, &[At(6), At(9)]),
                Answer(0x00cb_1870, &[Sample(8), Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00db_e710, components::hk_serialize_multi_map_u64_get_free_index(Ptr) -> i32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(2, 0x18),
                Set32(Member(0, 0x18), Bits(2)),
                Set32(Member(0, 0), At(2)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(5, 0x14),
                Set32(Member(0, 0x18), Bits(u32::MAX)),
                Set32(Member(0, 4), Zero),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(5)]),
                Answer(0x00c9_0940, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(5, 0x14),
                Set32(Member(0, 0x18), Bits(u32::MAX)),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 8), Zero),
                Answer(0x00c8_5750, &[At(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dc_3ce0,
        components::hk_packfile_data_add_chunk(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(0, 0x4c),
                Set32(Member(0, 0x44), Zero),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(0, 0x40), Zero),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00c9_0940, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(0, 0x4c),
                Set32(Member(0, 0x44), Bits(1)),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(0, 0x40), Bits(0xffff_fff4)),
                Answer(0x00c8_5750, &[At(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(0, 0x4c),
                Region(9, 0x1c),
                Set32(Member(0, 0x44), Bits(0x2aaa_aaac)),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(0, 0x40), At(9)),
                Answer(0x00c8_5750, &[At(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00dc4f20() {
    Diff::new(entry!(0x00dc_4f20, components::copier_constructor(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x30),
                    Region(10, 0x14),
                    Region(16, 0x14),
                    Answer(0x00c9_0510, &[Sample(3)]),
                    Answer(0x00c8_5750, &[At(10), At(16)]),
                    Answer(0x00cb_1fe0, &[Sample(12)]),
                    Answer(0x00dc_3cc0, &[Sample(18)]),
                ],
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 0x30),
                    Region(10, 0x14),
                    Region(16, 0x14),
                    Answer(0x00c8_5750, &[At(10), At(16)]),
                    Answer(0x00cb_1fe0, &[Sample(12)]),
                    Answer(0x00dc_3cc0, &[Sample(18)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_8d20, components::hk_version_patch_manager_uid_from_class_version_cache(Ptr, Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), At(1), Zero]), Region(1,4)], &[Arguments(&[Sample(0), At(1), Bits(0x8000_0000)]), Region(1,4), Answer(0x00d8_7800, &[Bits(1)])], &[Arguments(&[Sample(0), At(1), Bits(0x8000_0000)]), Region(1,4), Answer(0x00d8_7800, &[Zero]), Answer(0x00cb_1410, &[Sample(5)]), Answer(0x00d8_74d0, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00dc_9f20,
        components::hk_data_class_dict_add_member(Ptr, u32, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(3, 4),
                Region(9, 0x14),
                Region(0, 0x34),
                Set32(Member(3, 0), Bits(1)),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x2c), Bits(0x0200_0800)),
                Set32(Member(0, 0x28), Bits(0xcfff_4000)),
                Answer(0x00c9_0510, &[Sample(5), Sample(7)]),
                Answer(0x00c9_05b0, &[Sample(8), Sample(22)]),
                Answer(0x00c8_5750, &[At(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(3, 4),
                Region(9, 0x14),
                Region(0, 0x34),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x2c), Bits(0x0200_0800)),
                Set32(Member(0, 0x28), Bits(0xcfff_4000)),
                Answer(0x00c9_0510, &[Sample(5)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Answer(0x00c8_5750, &[At(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(3, 4),
                Region(9, 0x14),
                Region(0, 0x34),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x30), Bits(0x0200_0800)),
                Set32(Member(0, 0x2c), Bits(0x0200_0800)),
                Set32(Member(0, 0x28), Bits(0xcfff_4000)),
                Answer(0x00c9_0510, &[Sample(5)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Answer(0x00c8_5750, &[At(9)]),
                Answer(0x00c9_0940, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(3, 4),
                Region(9, 0x14),
                Region(0, 0x34),
                Region(14, 0x28),
                Set32(Member(3, 0), Zero),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x2c), Bits(0x1555_5556)),
                Set32(Member(0, 0x28), At(14)),
                Answer(0x00c9_0510, &[Sample(5)]),
                Answer(0x00c9_05b0, &[Sample(8)]),
                Answer(0x00c8_5750, &[At(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), At(3), Sample(4)]),
                Region(3, 4),
                Region(9, 0x14),
                Region(0, 0x34),
                Region(14, 0x28),
                Set32(Member(3, 0), Bits(0x0080_0000)),
                Set32(Member(0, 0x30), Zero),
                Set32(Member(0, 0x2c), Bits(0x1555_5556)),
                Set32(Member(0, 0x28), At(14)),
                Answer(0x00c9_0510, &[Sample(5), Sample(7), Sample(16)]),
                Answer(0x00c9_05b0, &[Sample(8), Sample(22)]),
                Answer(0x00c8_5750, &[At(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dc_a670,
        components::cstring_array_implementation_set_string(u32, i32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(4), Bits(1)]),
                Region(0, 0x10),
                Region(3, 0x14),
                Set32(Member(0, 0xc), At(3)),
                Answer(0x00cb_13c0, &[Sample(5)]),
                Answer(0x00cb_1410, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(4), Zero]),
                Region(0, 0x10),
                Region(3, 0x14),
                Set32(Member(0, 0xc), At(3)),
                Answer(0x00cb_13c0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dc_e8f0, components::entity_selector_listed_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,4), Answer(0x00c8_5750, &[At(2)]), Answer(0x00cb_1a90, &[Sample(4)]), Answer(0x00a2_9680, &[Sample(5)]), Answer(0x0040_1030, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,4), Answer(0x00c8_5750, &[At(2)]), Answer(0x00cb_1a90, &[Sample(4)]), Answer(0x00a2_9680, &[Sample(5)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00dc_ec70,
        components::hkpphysicssystemwithcontacts_update_add_reference(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x50),
                Region(8, 0x14),
                Set32(Member(0, 0x48), Bits(4)),
                Set32(Member(0, 0x4c), Zero),
                Set32(Member(0, 0x44), At(8)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c8_5750, &[Zero]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Zero])],
            &[
                Arguments(&[At(0), Bits(0x2000_0000)]),
                Region(0, 0x50),
                Region(3, 0x14),
                Region(8, 0x14),
                Set32(Member(0, 0x48), Bits(4)),
                Set32(Member(0, 0x4c), Bits(4)),
                Set32(Member(0, 0x44), At(8)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_8b60, components::advance_chunk_walk(Ptr, Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(0xffff_ff54), At(1), At(2)]),
                    Region(2, 4),
                    Region(1, 1),
                    Set32(Member(2, 0), Zero),
                ],
                &[
                    Arguments(&[Bits(0xffff_ff54), At(1), At(2)]),
                    Region(2, 0xc),
                    Region(3, 8),
                    Region(7, 8),
                    Region(1, 1),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 4), Bits(0x200)),
                    Set32(Member(2, 8), Bits(0x3433_0200)),
                    Set32(Member(2, 4), At(7)),
                    Set32(Member(7, 4), Bits(0xffff_fff8)),
                ],
                &[
                    Arguments(&[Bits(0xffff_ff54), At(1), At(2)]),
                    Region(2, 0xc),
                    Region(3, 8),
                    Region(1, 1),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 4), Bits(0x208)),
                    Set32(Member(2, 8), Bits(0x3433_0200)),
                ],
                &[
                    Arguments(&[Bits(0xffff_ff54), At(1), At(2)]),
                    Region(2, 0xc),
                    Region(3, 8),
                    Region(7, 8),
                    Region(8, 0x18),
                    Region(1, 1),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 4), Bits(0x200)),
                    Set32(Member(2, 8), Bits(0x3433_0200)),
                    Set32(Member(2, 4), At(7)),
                    Set32(Member(7, 4), At(8)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dd_f640,
        components::hk_stream_statistics_collector_pop_dir(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x18), Bits(0x6fff_ffb8)),
                Set32(Member(0, 0x1c), Bits(0x2fff_ffff)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(3, 6),
                Set32(Member(0, 0x18), Bits(0xefff_ffb8)),
                Set32(Member(0, 0x1c), Bits(0x2fff_ffff)),
                Answer(0x00dd_f370, &[At(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_7a60, components::interlocked_exchange_add_query_interlocked_exchange_add(Ptr) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x20), Set32(Member(0,0x1c),Bits(1)), Set32(Member(0,0x10),Zero), Answer(0x00fd_f1ec, &[Sample(2)])], &[Arguments(&[At(0)]), Region(0,0x20), Set32(Member(0,0x1c),Zero), Set32(Member(0,0x10),Zero)], &[Arguments(&[At(0)]), Region(0,0x20), Set32(Member(0,0x1c),Zero), Set32(Member(0,0x10),Bits(1)), Answer(0x00d0_43c0, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x00df_9840, components::interlocked_exchange_add_query_interlocked_exchange_add_2(Ptr) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x1c), Set32(Member(0,0x18),Bits(1)), Set32(Member(0,0x10),Zero), Answer(0x00fd_f1ec, &[Sample(2)])], &[Arguments(&[At(0)]), Region(0,0x1c), Set32(Member(0,0x18),Zero), Set32(Member(0,0x10),Zero)], &[Arguments(&[At(0)]), Region(0,0x1c), Set32(Member(0,0x18),Zero), Set32(Member(0,0x10),Bits(1)), Answer(0x00d0_43c0, &[Sample(4)])]], false).run().assert_same();
    Diff::new(
        entry!(0x00e0_2e70, components::hk_offset_only_stream_writer_write(Ptr, Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8202_0001)]),
                Region(0, 0x10),
                Set32(Member(0, 8), Bits(0x8020_1000)),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0xba94_b205)]),
                Region(0, 0x10),
                Set32(Member(0, 8), Bits(0x066b_59fc)),
                Set32(Member(0, 0xc), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_4cc0,
        components::update_constraint_instance300(u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00cb_1930, &[Bits(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 0x14),
                Answer(0x00cb_1930, &[Zero]),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00cb_1870, &[Sample(5)]),
                Answer(0x00d4_6d40, &[Sample(6)]),
                Answer(0x00cb_0fa0, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(3, 0x14),
                Region(9, 0x14),
                Region(8, 0x11),
                Set16(Member(9, 0x12), Bits(0x10)),
                Answer(0x00cb_1930, &[Zero]),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00cb_1870, &[Sample(5)]),
                Answer(0x00d4_6d40, &[Sample(6)]),
                Answer(0x00cb_0fa0, &[Zero]),
                Answer(0x00d4_6f80, &[At(8)]),
                Answer(0x00d4_6f20, &[At(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_4eb0,
        components::hkobjectresource_update_argument(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c9_0510, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_4ee0,
        components::hkobjectresource_update_argument_2(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00c9_0510, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x18),
                Set32(Member(0, 0x14), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e1_1480, components::hkgp_mesh_iconvex_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(
        entry!(0x00e2_2450, components::hk_gsk_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 4)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00e22500() {
    Diff::new(entry!(0x00e2_2500, components::hkgp_mesh_iconvex_overlap_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(
        0x00e2_e040,
        components::hk_memory_resource_handle_add_external_link(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(3, 0x14),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
                Answer(0x00cb_0c10, &[Sample(11), Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(3, 0x14),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00cb_0a60, &[Sample(9), Sample(10)]),
                Answer(0x00cb_0c10, &[Sample(11), Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e2_fa60,
        components::hkawaveletcompressedanimation_initialize_offset(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x7fff_ffff), At(2)]),
                Region(0, 0x68),
                Region(4, 0x14),
                Region(2, 9),
                Set32(Member(0, 0x64), Bits(0x14)),
                Set32(Member(0, 0x54), At(4)),
                Set32(Member(0, 0x58), Bits(0x8000_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(0x7fff_fffd), At(2)]),
                Region(0, 0x68),
                Region(4, 0x18),
                Region(2, 9),
                Set32(Member(0, 0x64), Bits(0x1c)),
                Set32(Member(0, 0x54), At(4)),
                Set32(Member(0, 0x58), Bits(0x8000_0000)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e4_2610,
        components::hkp_vehicle_ray_cast_wheel_collide_get_phantoms(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(1, 0xc),
                Region(3, 0x14),
                Region(8, 0x14),
                Set32(Member(1, 4), Bits(4)),
                Set32(Member(1, 8), Bits(4)),
                Set32(Member(1, 0), At(8)),
                Answer(0x00c8_5750, &[At(3)]),
                Answer(0x00c9_0940, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(1, 0xc),
                Region(8, 0x14),
                Set32(Member(1, 4), Bits(0x8000_0004)),
                Set32(Member(1, 8), Bits(4)),
                Set32(Member(1, 0), At(8)),
                Answer(0x00c8_5750, &[Bits(0x3433_0000)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_26f0, components::add_vehicle(Ptr, Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x14),
                    Region(3, 0x14),
                    Region(8, 0x14),
                    Set32(Member(0, 0x10), Bits(4)),
                    Set32(Member(0, 0xc), Bits(4)),
                    Set32(Member(0, 8), At(8)),
                    Answer(0x00c9_0510, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(3)]),
                    Answer(0x00c9_0940, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x14),
                    Region(8, 0x14),
                    Set32(Member(0, 0x10), Bits(4)),
                    Set32(Member(0, 0xc), Bits(0x8000_0004)),
                    Set32(Member(0, 8), At(8)),
                    Answer(0x00c9_0510, &[Sample(2)]),
                    Answer(0x00c8_5750, &[Bits(0x3433_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00c6b910() {
    Diff::new(entry!(0x00c6_b910, components::bhknicollisionobject_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Global(0x0126_7b60), Sample(4)),
                Answer(0x00a8_0fa0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_b950, components::bhknicollisionobject_construct_2(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Global(0x0126_7b60), Sample(5)),
                Answer(0x00a8_10d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c7_4870, components::set_stride(u32, u32, f32)))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(0x0aaa_aaab), Sample(2)]),
                Region(0, 0x1c8),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c7_4890, components::set_stride_2(u32, u32, u32)))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(0x0aaa_aaab), Sample(2)]),
                Region(0, 0x1c4),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c7_48d0,
        components::initialize_stride(u32, u32, f32, f32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(0x0ccc_cccd), Sample(2), Sample(3)]),
            Region(0, 0x14c),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_5cc0,
        components::bhkragdollcontroller_destruct(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x00b6_01a0, &[Sample(2)]),
            Answer(0x00aa_10f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_5d90,
        components::bhkragdollcontroller_destruct_2(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x00b6_01a0, &[Sample(2), Sample(3)]),
            Answer(0x00aa_10f0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_5e00,
        components::bhkragdollcontroller_destruct_3(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x00b6_01a0, &[Sample(2)]),
            Answer(0x00aa_10f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_5ed0,
        components::bhkragdollcontroller_destruct_4(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x00b6_01a0, &[Sample(2), Sample(3)]),
            Answer(0x00aa_10f0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_5f80,
        components::bhkragdollcontroller_destruct_5(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x00b6_01a0, &[Sample(2)]),
            Answer(0x00aa_10f0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_5fa0,
        components::bhkragdollcontroller_destruct_6(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xc),
            Answer(0x00b6_01a0, &[Sample(2), Sample(3)]),
            Answer(0x00aa_10f0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c8_f510, components::bhk_rigid_body_cinfo_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xd8),
                Set32(Global(0x0102_2958), Sample(10)),
                Set32(Global(0x010c_60d8), Sample(13)),
                Answer(0x00cf_5ea0, &[Sample(9)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_3860, components::bhkrigidbodyt_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x0126_810c), Sample(5)),
                Set32(Global(0x0126_81fc), Sample(6)),
                Set32(Global(0x0126_81bc), Sample(9)),
                Set32(Global(0x0126_83c0), Sample(10)),
                Answer(0x00c8_7c30, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cb_9a90, components::bhkragdolltemplate_construct_3(Ptr, Ptr, Ptr, f32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x14),
            Set32(Global(0x0126_80f8), Sample(8)),
            Set32(Global(0x0126_8274), Sample(9)),
            Set32(Global(0x0126_8250), Sample(10)),
            Set32(Global(0x0126_8324), Sample(11)),
            Answer(0x00c8_7c30, &[Sample(4)]),
            Answer(0x00ca_b0e0, &[Sample(12)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_9b30, components::bhkragdolltemplate_construct_4(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Global(0x0126_8648), Sample(4)),
                Answer(0x00cb_99a0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_9c30, components::bhkragdolltemplate_construct_6(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
}

#[test]
fn writes_from_00cb9c50() {
    Diff::new(entry!(0x00cb_9c50, components::bhkragdolltemplate_construct_7(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_7590, components::bhkprismaticconstraint_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_f560, components::construct(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x24),
                Set32(Global(0x010c_b790), Sample(4)),
                Set32(Global(0x0108_cb00), Sample(7)),
                Set32(Global(0x0103_0ff0), Sample(9)),
                Set32(Global(0x0101_62c0), Sample(13)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cf_b1f0,
        components::update_offset(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Bits(0x030c_30c4), Bits(0x279e_79e8)]),
            Region(0, 0x30),
            Answer(0x00c9_0510, &[Sample(4), Sample(7)]),
            Answer(0x00c9_05b0, &[Sample(6), Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d7_4d40, components::hkgp_convex_hull_build_config_build_config(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xe),
            Set32(Global(0x0106_ea1c), Sample(1)),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d7_4d90, components::hkgpconvexhull_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Global(0x0104_da4c), Sample(1)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00dc_0380, components::hkbinarytagfilewriter_listener_cache(Ptr, Ptr) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x1c),
            Region(6, 0x14),
            Answer(0x00c8_5750, &[At(6)]),
            Answer(0x00db_edb0, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dc_0500, components::writer_constructor(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x58),
                Region(10, 0x14),
                Answer(0x00d6_0830, &[Sample(3)]),
                Answer(0x00d8_7790, &[Sample(4), Sample(5)]),
                Answer(0x00c8_5750, &[At(10)]),
                Answer(0x00db_edb0, &[Sample(12)]),
                Answer(0x00dc_0380, &[Sample(19)]),
                Answer(0x00d8_74d0, &[Sample(20), Sample(21)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dc_9ec0,
        components::hk_serialize_multi_map_char_ptr_insert(Ptr, u32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(0, 4),
            Region(2, 4),
            Region(5, 0x18),
            Region(9, 0x14),
            Set32(Member(0, 0), At(5)),
            Answer(0x00cb_1930, &[Sample(3)]),
            Answer(0x00db_e710, &[Bits(2)]),
            Answer(0x00c8_5750, &[At(9)]),
            Answer(0x00cb_1870, &[Sample(11)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dc_a2d0,
        components::int_array_implementation_set_int64(u32, i32, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(2), Sample(2), Sample(3)]),
            Region(0, 0x10),
            Region(4, 0x18),
            Set32(Member(0, 0xc), At(4)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dd_4bd0,
        components::hkpmoppcompiler_initialize(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 5)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_83c0, components::allocate_from_top_chunk(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(0x10)]),
                Region(0, 0xc4),
                Region(4, 0x18),
                Set32(Member(0, 0x10), At(4)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dd_ac60,
        components::hk_display_serialize_i_stream_read_quad_vector4(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0x10),
            Answer(0x00dd_8fe0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00de_48a0, components::initialize_step(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x70), Region(1, 0x10)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_48c0, components::initialize_step_2(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x80), Region(1, 0x10)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_4920, components::initialize_step_3(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x90), Region(1, 0x10)]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00de5300() {
    Diff::new(entry!(0x00de_5300, components::initialize_step_4(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x70), Region(1, 0x10)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_5320, components::initialize_step_5(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0x80), Region(1, 0x10)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_32a0,
        components::hkkdtreebuilder_initialize_stride(u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Bits(2)]), Region(0, 0x18)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_30c0, components::get_step(u32, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Bits(0x10), At(1)]),
                Region(1, 4),
                Region(2, 0x14),
                Set32(Member(1, 0), At(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_5110,
        components::hkp_packfile_data_set_name(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x10),
            Region(3, 0x14),
            Answer(0x00c8_5750, &[At(3)]),
            Answer(0x00c8_56c0, &[Sample(5)]),
            Answer(0x00cb_1410, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_5e20,
        components::hkpsavecontactpointsendianutil_update_swap_four_dwords(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x1c),
            Answer(0x00e0_5de0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_3dc0,
        components::hka_spline_compressed_animation_read_nurbs_quaternion(
            Ptr, f32, u32, u32, u32, u32, u32
        )
    ))
    .with_paths(
        &[&[
            Arguments(&[
                At(0),
                Sample(1),
                Sample(2),
                Bits(0xf3),
                Sample(4),
                At(5),
                Sample(6),
            ]),
            Region(0, 0x44),
            Region(5, 4),
            Answer(0x00e3_3960, &[Sample(8)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e3_b8f0, components::powered_chain_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Global(0x0101_8180), Sample(8)),
                Set32(Global(0x010d_0c80), Sample(11)),
                Set32(Global(0x0101_e2bc), Sample(16)),
                Answer(0x00d2_1ce0, &[Sample(18)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_8550, components::get_step_2(Ptr, u32, i32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), Bits(0x80), Sample(3)]),
                Region(0, 0x18),
                Region(4, 4),
                Region(5, 0x14),
                Region(1, 1),
                Set32(Member(0, 0x14), At(4)),
                Set32(Member(4, 0), At(5)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_9fe0, components::hk_array_construct(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x3c),
                Answer(0x00cb_fba0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e5_2fe0, components::initialize(Ptr)))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e5_3000, components::initialize_2(Ptr)))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 6)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e5_3030, components::initialize_3(Ptr)))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
}

#[test]
fn queries_from_00ca4780() {
    Diff::new(entry!(0x00ca_4780, components::get_m_entries(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(0x0020_0000)]),
                Region(0, 0x8c),
                Region(2, 0x18),
                Set32(Member(0, 0x88), At(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_bb00, components::hk_color_rgb_from_chars(u32, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_0aa0, components::str_dup(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(2, 0x14),
                Answer(0x00cb_10d0, &[Sample(1)]),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c8_5690, &[Sample(4)]),
                Answer(0x00cb_1090, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ce_5f90,
        components::hka_skeleton_mapper_utils_compute_chain_mapping(
            u32, Ptr, i16, Ptr, i16, Ptr, f32, f32
        )
    ))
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
                Sample(7),
            ]),
            Answer(0x00ce_5a70, &[Sample(8)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_5070, components::hkp_list_shape_get_offset(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0xc),
                Region(3, 0x14),
                Set32(Member(0, 8), At(3)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_d3f0, components::hkp_simple_constraint_contact_mgr_get_contact_point(Ptr, u16) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(0x10)]), Region(0,0x40), Region(2,0x11), Set32(Member(0,0x20),At(2))]], false).run().assert_same();
    Diff::new(entry!(
        0x00d4_7c60,
        components::hk_vtable_class_registry_register_vtable(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Region(3, 0x14),
            Answer(0x00c8_5750, &[At(3)]),
            Answer(0x00cb_1870, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_e2f0, components::get_offset(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4), Sample(2)]),
                Region(0, 0x34),
                Region(3, 0x14),
                Set32(Member(0, 0x30), At(3)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_1df0, components::hkstringbuf_query_str_len(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(4, 0x10),
                Answer(0x00cb_10d0, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00d6_2630, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_1f30,
        components::hk_string_buf_invoke_string_clear(Ptr, u32, u32, u32, u32, u32, u32)
    ))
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
            Answer(0x00d6_1cc0, &[Sample(7)]),
            Answer(0x00d6_1e30, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d7_52c0, components::hkgpconvexhull_get_step(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x1c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_7430, components::hk_cached_hash_map_get_key(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(0xc)]),
                Region(0, 0xc),
                Region(3, 0x18),
                Set32(Member(0, 8), Bits(0x3fff_fff8)),
                Set32(Member(0, 0), At(3)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_7440, components::hk_cached_hash_map_get_value(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0xc),
                Region(3, 0x1c),
                Set32(Member(0, 8), Zero),
                Set32(Member(0, 0), At(3)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d9_e010, components::hkp_collidable_mediator_get_primitive_id(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(4)]),
            Region(0, 0xc),
            Region(2, 4),
            Region(3, 0x14),
            Set32(Member(0, 8), At(2)),
            Set32(Member(2, 0), At(3)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_7cf0, components::get_offset_2(u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4), Sample(2)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Set32(Member(0, 0x10), At(3)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_bc50, components::hk_data_array_native_as_vec(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x1c)]], false)
        .run()
        .assert_same();
}

#[test]
fn queries_from_00dbdae0() {
    Diff::new(entry!(
        0x00db_dae0,
        components::hkp_packfile_writer_add_export(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Region(3, 0x14),
            Answer(0x00c8_5750, &[At(3)]),
            Answer(0x00cb_1870, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00db_df00,
        components::hkp_packfile_writer_set_section_for_pointer(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Region(4, 0x14),
            Answer(0x00db_dd40, &[Sample(3)]),
            Answer(0x00c8_5750, &[At(4)]),
            Answer(0x00cb_1870, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_9240, components::query_enter_critical_section(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(0x2aaa_aaac)]),
                Region(0, 0x1c),
                Region(4, 0x14),
                Set32(Member(0, 0xc), At(4)),
                Answer(0x00fd_f05c, &[Sample(3)]),
                Answer(0x00fd_f100, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_6690, components::hk_simple_localframe_get_child_frame(Ptr, i32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(4)]),
            Region(0, 0x54),
            Region(2, 0x14),
            Set32(Member(0, 0x50), At(2)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e4_4f30,
        components::hkp_projectile_gun_on_update(Ptr, f32, u32, u32, u32, u32, u32)
    ))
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
            Answer(0x00e4_4de0, &[Sample(7)]),
            Answer(0x00e4_4e10, &[Sample(8)]),
            Answer(0x00e4_4ef0, &[Sample(9)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e5_3580, components::get_stride(Ptr, i32) -> f32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x14)]], true)
        .run()
        .assert_same();
}
