use super::*;
use engine_typed::scripts::{operations, SCRIPTS};

#[test]
fn queries_from_005b9f50() {
    Diff::new(entry!(
        0x005b_9f50,
        operations::tesscriptfunctions_invoke_image_space_array_get(Ptr, f32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x004e_bbc0, &[Sample(2)]),
            Answer(0x005b_9f80, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005b_ac50, operations::ni_pointer_read_global_slot_splatter_scene() -> u32))
        .family(&SCRIPTS)
        .family(&LEAVES)
        .with_paths(
            &[&[Arguments(&[]), Set32(Global(0x011c_786c), Sample(0))]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005b_ac60, operations::ni_pointer_read_global_slot_interface_scene() -> u32),
    )
    .family(&SCRIPTS)
    .family(&LEAVES)
    .with_paths(
        &[&[Arguments(&[]), Set32(Global(0x011d_ee84), Sample(0))]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005b_ac70, operations::ni_pointer_read_global_slot_interface_3d_scene() -> u32),
    )
    .family(&SCRIPTS)
    .family(&LEAVES)
    .with_paths(
        &[&[Arguments(&[]), Set32(Global(0x011d_eca4), Sample(0))]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_0860, operations::tesscriptfunctions_test_limit(Ptr) -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x005c_0880, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_8b40, operations::tesscriptfunctions_read_global_2() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x011d_ea3c), Sample(0)),
                Answer(0x0096_6d70, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_c440, operations::tesscriptfunctions_query(f32) -> f32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x005d_c460, &[Sample(1)])]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005d_d6f0,
        operations::tesscriptfunctions_destruct(Ptr)
    ))
    .family(&SCRIPTS)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0047_0470, &[Sample(1)]),
            Answer(0x0046_ffb0, &[Sample(2)]),
            Answer(0x005d_d810, &[Sample(3)]),
            Answer(0x005d_d7f0, &[Sample(4)]),
            Answer(0x005d_d7d0, &[Sample(5)]),
            Answer(0x005d_d7b0, &[Sample(6)]),
            Answer(0x00ec_5fce, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005e_05d0, operations::tesscriptfunctions_construct_9(Ptr, u32, u32) -> Ptr),
    )
    .goes_by_address(&[0x0062_40d0])
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0062_40d0, &[Sample(3)]),
            Answer(0x005e_0aa0, &[Sample(4)]),
            Answer(0x0053_7e90, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_005ba690() {
    Diff::new(entry!(0x005b_a690, operations::tesscriptfunctions_test_in_order() -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x005b_9b00, &[Bits(1)]),
                    Answer(0x005b_a6b0, &[Sample(1)]),
                ],
                &[Arguments(&[]), Answer(0x005b_9b00, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_ac20, operations::ni_pointer_read_global() -> bool))
        .family(&SCRIPTS)
        .family(&LEAVES)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011c_786c), Zero)],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011c_786c), Bits(1)),
                    Answer(0x0045_3470, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_8570, operations::tesscriptfunctions_read_global() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Answer(0x008d_6f30, &[Bits(1), Sample(2)]),
                    Answer(0x0055_78f0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011d_ea3c), Sample(0)),
                    Answer(0x008d_6f30, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_005d8af0() {
    Diff::new(entry!(0x005d_8af0, operations::tesscriptfunctions_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x005d_8b10, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005e_0310, operations::tesscriptfunctions_construct_2(Ptr, u16, u16) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 4),
            Answer(0x005e_08e0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_0340, operations::ni_t_array_destruct(Ptr)))
        .family(&SCRIPTS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x004e_de70, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005e_0370, operations::tesscriptfunctions_construct_3(Ptr, u16, u16) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 4),
            Answer(0x005e_0950, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_03a0, operations::ni_t_array_destruct_2(Ptr)))
        .family(&SCRIPTS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x004e_de70, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005e_0430, operations::tesscriptfunctions_construct_4(Ptr, u16, u16) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 4),
            Answer(0x005e_09c0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_0460, operations::ni_t_array_destruct_3(Ptr)))
        .family(&SCRIPTS)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x004e_de70, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005e_0490, operations::tesscriptfunctions_construct_5(Ptr, u16, u16) -> Ptr),
    )
    .family(&SCRIPTS)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 4),
            Answer(0x005e_0a30, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x005e_04c0, operations::tesscriptfunctions_construct_6(Ptr) -> Ptr))
        .family(&SCRIPTS)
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
    Diff::new(entry!(
        0x005e_04f0,
        operations::bs_simple_array_destruct(Ptr)
    ))
    .family(&SCRIPTS)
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
    Diff::new(entry!(0x005e_0510, operations::tesscriptfunctions_construct_7(Ptr) -> Ptr))
        .family(&SCRIPTS)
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
    Diff::new(entry!(
        0x005e_0540,
        operations::bs_simple_array_destruct_2(Ptr)
    ))
    .family(&SCRIPTS)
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
    Diff::new(entry!(0x005e_0560, operations::tesscriptfunctions_construct_8(Ptr) -> Ptr))
        .family(&SCRIPTS)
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
    Diff::new(entry!(
        0x005e_0590,
        operations::bs_simple_array_destruct_3(Ptr)
    ))
    .family(&SCRIPTS)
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
}

#[test]
fn slots_from_005d8b60() {
    Diff::new(entry!(0x005d_8b60, operations::script_exit_game() -> bool))
        .family(&SCRIPTS)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(2, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Global(0x011c_3f3c), Sample(4)),
                    Answer(0x0048_39c0, &[Sample(0)]),
                    Answer(0x00ec_43fb, &[Sample(1)]),
                    Slot(2, 0x4a0, &[Bits(1)]),
                    Answer(0x0046_dce0, &[Sample(5)]),
                    Answer(0x0070_3da0, &[Sample(6)]),
                    Answer(0x007d_0a70, &[Sample(7)]),
                ],
                &[
                    Arguments(&[]),
                    Region(2, 4),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Global(0x011c_3f3c), Sample(4)),
                    Answer(0x0048_39c0, &[Sample(0)]),
                    Answer(0x00ec_43fb, &[Sample(1)]),
                    Slot(2, 0x4a0, &[Zero]),
                    Answer(0x0046_dce0, &[Sample(5)]),
                    Answer(0x0070_3da0, &[Sample(6)]),
                    Answer(0x007d_0a70, &[Sample(7)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}
