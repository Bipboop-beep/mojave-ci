use super::*;
use engine_typed::scripts::{components, SCRIPTS};

#[test]
fn queries_from_005bd5c0() {
    Diff::new(entry!(0x005b_d5c0, components::tesscriptfunctions_get_stride(u32, u32) -> u32))
        .family(&SCRIPTS)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
}

#[test]
fn slots_from_005e01b0() {
    Diff::new(
        entry!(0x005e_01b0, components::tesscriptfunctions_test_setting_step(Ptr, u32) -> bool),
    )
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x005e_0830, &[Bits(1)]),
                Slot(0, 0x20, &[Sample(3)]),
                Slot(0, 0x1c, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x005e_0830, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_005e0620() {
    Diff::new(entry!(0x005e_0620, components::tesscriptfunctions_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005e_02e0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005e_02e0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_0650, components::tesscriptfunctions_destruct_2(Ptr, u32) -> Ptr))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005d_d810, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005d_d810, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_0680, components::tesscriptfunctions_destruct_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005e_0340, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005e_0340, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_06b0, components::tesscriptfunctions_destruct_4(Ptr, u32) -> Ptr))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005d_d7b0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005d_d7b0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_06e0, components::tesscriptfunctions_destruct_5(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005e_03a0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005e_03a0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_0710, components::tesscriptfunctions_destruct_6(Ptr, u32) -> Ptr))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005d_d7d0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005d_d7d0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_0740, components::tesscriptfunctions_destruct_7(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005e_0460, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005e_0460, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_0770, components::tesscriptfunctions_destruct_8(Ptr, u32) -> Ptr))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x005d_d7f0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x005d_d7f0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_07a0, components::bs_simple_array_tes_object_refr_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x005e_04f0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x005e_04f0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x005e_07d0, components::bs_simple_array_nav_mesh_info_const_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x005e_0540, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x005e_0540, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x005e_0800, components::bs_simple_array_tesnpc_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x005e_0590, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x005e_0590, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x005e_08e0, components::tesscriptfunctions_construct(Ptr, u16, u16) -> Ptr))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x10),
                    Answer(0x005e_0ba0, &[Sample(8)]),
                ],
                &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005e_0950, components::tesscriptfunctions_construct_2(Ptr, u16, u16) -> Ptr),
    )
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x10),
                Answer(0x0096_afc0, &[Sample(8)]),
            ],
            &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005e_09c0, components::tesscriptfunctions_construct_3(Ptr, u16, u16) -> Ptr),
    )
    .family(&SCRIPTS)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x10),
                Answer(0x0096_afc0, &[Sample(8)]),
            ],
            &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
}
