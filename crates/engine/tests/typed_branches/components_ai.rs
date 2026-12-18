use super::*;
use engine_typed::ai::{components, AI};

#[test]
fn writes_from_007cb2e0() {
    Diff::new(entry!(0x007c_b2e0, components::hitdata_update_array_reserve_slot(Ptr, Ptr) -> u32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 4),
                Region(3, 0x14),
                Set32(Member(0, 4), At(3)),
                Answer(0x0076_1540, &[Bits(4)]),
                Answer(0x0072_6bf0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_44d0, components::destruct(Ptr)))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x00aa_10f0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0084_4660, components::destruct_2(Ptr)))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x00aa_10f0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_7420,
        components::highprocess_update_base_load(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x2c),
            Answer(0x006d_c910, &[Sample(2)]),
            Answer(0x0086_4980, &[Sample(3), Sample(4)]),
            Answer(0x0086_48a0, &[Sample(5)]),
            Answer(0x0048_39c0, &[Sample(6)]),
            Answer(0x00ec_43fb, &[Sample(7)]),
            Answer(0x0086_48e0, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_8fd0, components::beam_projectile_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Answer(0x009b_bc70, &[Sample(2)]),
                Answer(0x0063_3c90, &[Sample(5)]),
                Answer(0x004f_15a0, &[Sample(6)]),
                Answer(0x0066_b0d0, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_9070, components::beam_projectile_construct_2(Ptr, u32, u32, u32, u32, u32, u32, f32, f32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)]), Region(0,0x1c), Answer(0x009b_bef0, &[Sample(9)]), Answer(0x0063_3c90, &[Sample(12)]), Answer(0x004f_15a0, &[Sample(13)]), Answer(0x0066_b0d0, &[Sample(14)])]], true).run().assert_same();
    Diff::new(entry!(
        0x0098_0740,
        components::combatcontroller_clear_stride(Ptr, i32)
    ))
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x74)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_1340,
        components::combatcontroller_update_operator_delete(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(4)]),
            Region(0, 0x1a4),
            Answer(0x0040_1030, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_1720,
        components::combat_controller_clear_look_at_target(Ptr, u8)
    ))
    .family(&AI)
    .with_paths(
        &[&[Arguments(&[At(0), Bits(0x10)]), Region(0, 0x151)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_4ea0,
        components::initialize_offset(Ptr, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0xe0),
            Set32(Member(0, 0xdc), Bits(2)),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_5980,
        components::combatplanner_update_stride(Ptr, u32, u32, f32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(4), Sample(2), Sample(3)]),
            Region(0, 0xcc),
            Answer(0x0053_7e90, &[Sample(7)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_59c0,
        components::combatplanner_update_stride_2(Ptr, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Bits(4), Sample(2)]),
            Region(0, 0x74),
            Answer(0x0053_7e90, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0099_64c0, components::combatplanner_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x0099_6ba0, &[Sample(1)]),
                Answer(0x0040_1020, &[Sample(3)]),
                Answer(0x00aa_42e0, &[Sample(4)]),
                Answer(0x006b_3eb0, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0099_6560,
        components::bs_simple_array_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0084_54f0, &[Sample(2)]),
            Answer(0x0099_6540, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0099_65c0, components::combatplanner_construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x0099_6bd0, &[Sample(1)]),
                Answer(0x0040_1020, &[Sample(3)]),
                Answer(0x00aa_42e0, &[Sample(4)]),
                Answer(0x006b_3eb0, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0099_6660,
        components::bs_simple_array_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0084_54f0, &[Sample(2)]),
            Answer(0x0099_6640, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00996c00() {
    Diff::new(entry!(0x0099_6c00, components::combatplanner_construct_3(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x0099_6db0, &[Sample(1)]),
                Answer(0x0040_1020, &[Sample(3)]),
                Answer(0x00aa_42e0, &[Sample(4)]),
                Answer(0x006b_3eb0, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0099_6c80,
        components::bs_simple_array_destruct_3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0084_54f0, &[Sample(2)]),
            Answer(0x0099_66f0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_ad00,
        components::combatworldstate_set_stride(Ptr, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[Arguments(&[At(0), Bits(4), Sample(2)]), Region(0, 0x14)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x009a_aff0, components::continuous_beam_projectile_construct(Ptr, u8) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x1c),
            Answer(0x009b_bc70, &[Sample(2)]),
            Answer(0x0063_3c90, &[Sample(5)]),
            Answer(0x004f_15a0, &[Sample(6)]),
            Answer(0x0066_b0d0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_b090, components::projectile_construct(Ptr, u32, u32, u32, u32, u32, u32, f32, f32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4), Sample(5), Sample(6), Sample(7), Sample(8)]), Region(0,0x1c), Answer(0x009b_bef0, &[Sample(9)]), Answer(0x0063_3c90, &[Sample(12)]), Answer(0x004f_15a0, &[Sample(13)]), Answer(0x0066_b0d0, &[Sample(14)])]], true).run().assert_same();
}

#[test]
fn slots_from_008c8a70() {
    Diff::new(entry!(
        0x008c_8a70,
        components::actor_update_task_data_handle_mob_message(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 4),
                Slot(1, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xbd),
                Region(0, 0x3c),
                Set8(Member(1, 0xbc), Bits(1)),
                Slot(1, 0x100, &[Bits(0x80)]),
                Slot(1, 0x2f8, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xbd),
                Region(0, 0x3c),
                Set8(Member(1, 0xbc), Zero),
                Slot(1, 0x100, &[Bits(0x80)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_9110,
        components::actors_script_task_data_handle_mob_message(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x40),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x005a_c740, &[Bits(1)]),
                Answer(0x0056_5870, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1)]),
                Region(1, 4),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x005a_c740, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_af20,
        components::high_process_post_anim_free_up_special_idle(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x214, &[Zero]),
                Slot(1, 0x1e4, &[Bits(1)]),
                Answer(0x0049_8910, &[Sample(6)]),
                Answer(0x008a_dcb0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x214, &[Bits(8), Bits(4)]),
                Slot(1, 0x1e4, &[Bits(1)]),
                Answer(0x0049_8910, &[Sample(6)]),
                Answer(0x008a_dcb0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x214, &[Bits(8), Bits(0x8000_0004), Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x214, &[Bits(8), Bits(4)]),
                Slot(1, 0x1e4, &[Zero]),
                Answer(0x008a_dcb0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Region(7, 4),
                Set32(Global(0x0101_6264), Sample(8)),
                Slot(1, 0x214, &[Bits(8), Bits(4)]),
                Slot(1, 0x1e4, &[Zero]),
                Answer(0x008a_dcb0, &[At(7)]),
                Slot(7, 0xbc, &[Sample(9)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008e_e370, components::high_process_is_actor_inside_ambush_area(Ptr, Ptr, Ptr) -> bool)).family(&AI).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Region(3,4), Set32(Global(0x0101_2054),Sample(4)), Slot(0,0x27c, &[At(3)]), Slot(3,0x140, &[Sample(5)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Slot(0,0x27c, &[Zero])]], true).run().assert_same();
    Diff::new(entry!(0x008f_3550, components::highprocess_get_slot(Ptr, Ptr, f32) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 4),
                    Slot(0, 0x27c, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 4),
                    Region(3, 4),
                    Set32(Global(0x0101_2054), Sample(5)),
                    Slot(0, 0x27c, &[At(3)]),
                    Slot(0, 0x294, &[Sample(4)]),
                    Slot(3, 0x13c, &[Bits(1)]),
                    Slot(0, 0x118, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 4),
                    Region(3, 4),
                    Region(1, 4),
                    Set32(Global(0x0101_2054), Sample(5)),
                    Slot(0, 0x27c, &[At(3)]),
                    Slot(0, 0x294, &[Sample(4)]),
                    Slot(3, 0x13c, &[Zero]),
                    Slot(1, 0x214, &[Zero]),
                    Slot(0, 0x284, &[Sample(8)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008f_3600, components::highprocess_get_slot_2(Ptr, Ptr, f32) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 4),
                    Slot(0, 0x27c, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 4),
                    Region(3, 4),
                    Set32(Global(0x0101_2054), Sample(5)),
                    Slot(0, 0x27c, &[At(3)]),
                    Slot(0, 0x294, &[Sample(4)]),
                    Slot(3, 0x13c, &[Bits(1)]),
                    Slot(0, 0x118, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 4),
                    Region(3, 4),
                    Region(1, 4),
                    Set32(Global(0x0101_2054), Sample(5)),
                    Slot(0, 0x27c, &[At(3)]),
                    Slot(0, 0x294, &[Sample(4)]),
                    Slot(3, 0x13c, &[Zero]),
                    Slot(1, 0x214, &[Zero]),
                    Slot(0, 0x284, &[Sample(8)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x008f_68a0, components::high_process_get_last_time_detected(Ptr, u32, u32) -> f32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Set32(Global(0x0108_7820), Sample(3)),
                Slot(0, 0x504, &[Bits(1)]),
                Answer(0x006a_7f50, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Set32(Global(0x0108_7820), Sample(3)),
                Slot(0, 0x504, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008f_68f0, components::high_process_get_360_line_sighton_actor(Ptr, u32, u32, u32) -> u8)).family(&AI).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,4), Slot(0,0x504, &[Zero])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,4), Region(4,0x1d), Slot(0,0x504, &[At(4)])]], false).run().assert_same();
    Diff::new(
        entry!(0x008f_6990, components::high_process_get_detection_actor(Ptr, u32, u32) -> i32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Slot(0, 0x504, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Region(3, 0xc),
                Slot(0, 0x504, &[At(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x008f_6ef0, components::high_process_get_emotions_dispostion(Ptr, u32, u32) -> u32),
    )
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(1, 4),
                Region(0, 0x44),
                Region(4, 0xc),
                Set32(Member(0, 0x40), At(4)),
                Set32(Member(4, 8), Zero),
                Slot(1, 0x218, &[Bits(1)]),
                Slot(4, 0x100, &[Bits(1)]),
                Slot(1, 0x344, &[Sample(7)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), At(1), Zero]),
                Region(1, 4),
                Slot(1, 0x218, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(1, 4),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
                Slot(1, 0x218, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[Bits(0xb430_0000), At(1), At(2)]),
                Region(1, 4),
                Region(2, 4),
                Slot(1, 0x218, &[Bits(0x80)]),
                Slot(2, 0x100, &[Zero]),
            ],
            &[
                Arguments(&[Bits(0xb430_0000), At(1), At(2)]),
                Region(1, 4),
                Region(2, 4),
                Slot(1, 0x218, &[Bits(0x80)]),
                Slot(2, 0x100, &[Bits(1)]),
                Slot(1, 0x344, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008f_9180,
        components::high_process_clean_up_after_process_use_weapon(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c6),
                Set16(Member(0, 0x2c4), Zero),
                Slot(0, 0x27c, &[Sample(2)]),
                Answer(0x0067_58f0, &[Sample(3)]),
                Answer(0x0082_4060, &[Zero]),
                Answer(0x008f_21d0, &[Bits(1)]),
                Answer(0x008b_3d30, &[Sample(16)]),
                Answer(0x0093_1d90, &[Sample(17)]),
                Answer(0x008b_b650, &[Sample(18)]),
                Answer(0x005c_e9d0, &[Sample(19)]),
                Slot(0, 0x394, &[Sample(20)]),
                Answer(0x0092_bf20, &[Sample(21)]),
                Slot(0, 0x654, &[Sample(22)]),
                Answer(0x008b_3bb0, &[Zero]),
                Slot(0, 0x294, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Sample(2)]),
                Answer(0x0067_58f0, &[Sample(3)]),
                Answer(0x0082_4060, &[Bits(4)]),
                Answer(0x008b_3d30, &[Sample(16)]),
                Answer(0x0093_1d90, &[Sample(17)]),
                Answer(0x008b_b650, &[Sample(18)]),
                Answer(0x005c_e9d0, &[Sample(19)]),
                Slot(0, 0x394, &[Sample(20)]),
                Answer(0x0092_bf20, &[Sample(21)]),
                Slot(0, 0x654, &[Sample(22)]),
                Answer(0x008b_3bb0, &[Zero]),
                Slot(0, 0x294, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c6),
                Set16(Member(0, 0x2c4), Bits(0x4000)),
                Slot(0, 0x27c, &[Sample(2)]),
                Answer(0x0067_58f0, &[Sample(3)]),
                Answer(0x0082_4060, &[Zero]),
                Answer(0x008f_21d0, &[Bits(1)]),
                Slot(0, 0x148, &[Zero]),
                Answer(0x008b_3d30, &[Sample(16)]),
                Answer(0x0093_1d90, &[Sample(17)]),
                Answer(0x008b_b650, &[Sample(18)]),
                Answer(0x005c_e9d0, &[Sample(19)]),
                Slot(0, 0x394, &[Sample(20)]),
                Answer(0x0092_bf20, &[Sample(21)]),
                Slot(0, 0x654, &[Sample(22)]),
                Answer(0x008b_3bb0, &[Zero]),
                Slot(0, 0x294, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c6),
                Region(8, 0xc),
                Set16(Member(0, 0x2c4), Bits(0x4000)),
                Set32(Member(8, 8), Bits(1)),
                Slot(0, 0x27c, &[Sample(2)]),
                Answer(0x0067_58f0, &[Sample(3)]),
                Answer(0x0082_4060, &[Zero]),
                Answer(0x008f_21d0, &[Bits(1)]),
                Slot(0, 0x148, &[Bits(0x8000_0000), At(8)]),
                Answer(0x0040_1170, &[Zero]),
                Answer(0x008b_3d30, &[Sample(16)]),
                Answer(0x0093_1d90, &[Sample(17)]),
                Answer(0x008b_b650, &[Sample(18)]),
                Answer(0x005c_e9d0, &[Sample(19)]),
                Slot(0, 0x394, &[Sample(20)]),
                Answer(0x0092_bf20, &[Sample(21)]),
                Slot(0, 0x654, &[Sample(22)]),
                Answer(0x008b_3bb0, &[Zero]),
                Slot(0, 0x294, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c6),
                Region(8, 0xc),
                Set16(Member(0, 0x2c4), Bits(0x4000)),
                Set32(Member(8, 8), Zero),
                Slot(0, 0x27c, &[Sample(2)]),
                Answer(0x0067_58f0, &[Sample(3)]),
                Answer(0x0082_4060, &[Zero]),
                Answer(0x008f_21d0, &[Bits(1)]),
                Slot(0, 0x148, &[Bits(0x8000_0000), At(8)]),
                Answer(0x008b_3d30, &[Sample(16)]),
                Answer(0x0093_1d90, &[Sample(17)]),
                Answer(0x008b_b650, &[Sample(18)]),
                Answer(0x005c_e9d0, &[Sample(19)]),
                Slot(0, 0x394, &[Sample(20)]),
                Answer(0x0092_bf20, &[Sample(21)]),
                Slot(0, 0x654, &[Sample(22)]),
                Answer(0x008b_3bb0, &[Zero]),
                Slot(0, 0x294, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c6),
                Region(8, 0xc),
                Region(11, 0xc),
                Set16(Member(0, 0x2c4), Bits(0x4000)),
                Set32(Member(8, 8), Bits(0x8000_0000)),
                Set32(Member(11, 8), Zero),
                Slot(0, 0x27c, &[Sample(2)]),
                Answer(0x0067_58f0, &[Sample(3)]),
                Answer(0x0082_4060, &[Zero]),
                Answer(0x008f_21d0, &[Bits(1)]),
                Slot(0, 0x148, &[Bits(0x8000_0000), At(8), At(11)]),
                Answer(0x0040_1170, &[Bits(0x28)]),
                Answer(0x008b_3d30, &[Sample(16)]),
                Answer(0x0093_1d90, &[Sample(17)]),
                Answer(0x008b_b650, &[Sample(18)]),
                Answer(0x005c_e9d0, &[Sample(19)]),
                Slot(0, 0x394, &[Sample(20)]),
                Answer(0x0092_bf20, &[Sample(21)]),
                Slot(0, 0x654, &[Sample(22)]),
                Answer(0x008b_3bb0, &[Zero]),
                Slot(0, 0x294, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c6),
                Region(8, 0xc),
                Region(11, 0xc),
                Set16(Member(0, 0x2c4), Bits(0x4000)),
                Set32(Member(8, 8), Bits(0x8000_0000)),
                Set32(Member(11, 8), Bits(0x0100_0000)),
                Slot(0, 0x27c, &[Sample(2)]),
                Answer(0x0067_58f0, &[Sample(3)]),
                Answer(0x0082_4060, &[Zero]),
                Answer(0x008f_21d0, &[Bits(1)]),
                Slot(0, 0x148, &[Bits(0x8000_0000), At(8), At(11)]),
                Answer(0x0040_1170, &[Bits(0x28)]),
                Answer(0x004c_0bf0, &[Zero]),
                Answer(0x008b_3d30, &[Sample(16)]),
                Answer(0x0093_1d90, &[Sample(17)]),
                Answer(0x008b_b650, &[Sample(18)]),
                Answer(0x005c_e9d0, &[Sample(19)]),
                Slot(0, 0x394, &[Sample(20)]),
                Answer(0x0092_bf20, &[Sample(21)]),
                Slot(0, 0x654, &[Sample(22)]),
                Answer(0x008b_3bb0, &[Zero]),
                Slot(0, 0x294, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c6),
                Region(8, 0xc),
                Region(11, 0xc),
                Set16(Member(0, 0x2c4), Bits(0x4000)),
                Set32(Member(8, 8), Bits(0x8000_0000)),
                Set32(Member(11, 8), Bits(1)),
                Slot(0, 0x27c, &[Sample(2)]),
                Answer(0x0067_58f0, &[Sample(3)]),
                Answer(0x0082_4060, &[Zero]),
                Answer(0x008f_21d0, &[Bits(1)]),
                Slot(0, 0x148, &[Bits(0x8000_0000), At(8), At(11)]),
                Answer(0x0040_1170, &[Bits(0x28)]),
                Answer(0x004c_0bf0, &[Bits(1)]),
                Answer(0x008a_6840, &[Sample(14)]),
                Answer(0x0088_c790, &[Sample(15)]),
                Answer(0x008b_3d30, &[Sample(16)]),
                Answer(0x0093_1d90, &[Sample(17)]),
                Answer(0x008b_b650, &[Sample(18)]),
                Answer(0x005c_e9d0, &[Sample(19)]),
                Slot(0, 0x394, &[Sample(20)]),
                Answer(0x0092_bf20, &[Sample(21)]),
                Slot(0, 0x654, &[Sample(22)]),
                Answer(0x008b_3bb0, &[Zero]),
                Slot(0, 0x294, &[Sample(24)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c6),
                Region(8, 0xc),
                Set16(Member(0, 0x2c4), Bits(0x4000)),
                Set32(Member(8, 8), Bits(0x8000_0000)),
                Slot(0, 0x27c, &[Sample(2)]),
                Answer(0x0067_58f0, &[Sample(3)]),
                Answer(0x0082_4060, &[Zero]),
                Answer(0x008f_21d0, &[Bits(1)]),
                Slot(0, 0x148, &[Bits(0x8000_0000), At(8)]),
                Answer(0x0040_1170, &[Bits(0x0004_0028)]),
                Answer(0x008b_3d30, &[Sample(16)]),
                Answer(0x0093_1d90, &[Sample(17)]),
                Answer(0x008b_b650, &[Sample(18)]),
                Answer(0x005c_e9d0, &[Sample(19)]),
                Slot(0, 0x394, &[Sample(20)]),
                Answer(0x0092_bf20, &[Sample(21)]),
                Slot(0, 0x654, &[Sample(22)]),
                Answer(0x008b_3bb0, &[Bits(1)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_3a80,
        components::high_process_start_new_package(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 4),
                Answer(0x0090_3bd0, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_8830, &[Sample(5)]),
                Answer(0x005a_c1e0, &[Sample(6)]),
                Answer(0x0054_6930, &[Bits(8)]),
                Slot(0, 0x44, &[Sample(8)]),
                Slot(0, 0x588, &[Sample(9)]),
                Answer(0x0090_3bb0, &[Bits(1)]),
                Slot(0, 0x2a4, &[Sample(16)]),
            ],
            &[Arguments(&[Bits(0x3430_0000), Zero, Zero])],
            &[
                Arguments(&[At(0), At(1), Bits(2)]),
                Region(0, 0x111),
                Region(1, 4),
                Answer(0x0090_3bd0, &[Zero]),
                Answer(0x0054_6930, &[Zero]),
                Slot(1, 0x1e4, &[Zero]),
                Answer(0x0090_3bb0, &[Bits(1)]),
                Slot(0, 0x2a4, &[Sample(16)]),
                Answer(0x0088_4f80, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(2)]),
                Region(0, 0x111),
                Region(1, 4),
                Answer(0x0090_3bd0, &[Zero]),
                Answer(0x0054_6930, &[Zero]),
                Slot(1, 0x1e4, &[Bits(0x8000_0000), Sample(12)]),
                Answer(0x0049_85f0, &[Zero]),
                Slot(0, 0x44, &[Sample(14)]),
                Answer(0x0090_3bb0, &[Bits(1)]),
                Slot(0, 0x2a4, &[Sample(16)]),
                Answer(0x0088_4f80, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(2)]),
                Region(0, 0x111),
                Region(1, 4),
                Answer(0x0090_3bd0, &[Zero]),
                Answer(0x0054_6930, &[Zero]),
                Slot(1, 0x1e4, &[Bits(0x8000_0000), Sample(12)]),
                Answer(0x0049_85f0, &[Bits(0x80)]),
                Answer(0x0090_3bb0, &[Bits(1)]),
                Slot(0, 0x2a4, &[Sample(16)]),
                Answer(0x0088_4f80, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(2)]),
                Region(0, 0x111),
                Region(1, 4),
                Answer(0x0090_3bd0, &[Zero]),
                Answer(0x0054_6930, &[Zero]),
                Slot(1, 0x1e4, &[Bits(0x8000_0000), Sample(12)]),
                Answer(0x0049_85f0, &[Bits(0x80)]),
                Answer(0x0090_3bb0, &[Zero]),
                Answer(0x0088_4f80, &[Sample(17)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_3bf0, components::high_process_change_package(Ptr, Ptr, Ptr) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Bits(1)]),
                    Region(0, 4),
                    Answer(0x0090_3cf0, &[Zero]),
                    Answer(0x0066_98d0, &[Bits(1)]),
                    Slot(0, 0x44, &[Sample(10)]),
                    Answer(0x0090_3cd0, &[Bits(1)]),
                    Slot(0, 0x2a4, &[Sample(12)]),
                    Slot(0, 0x22c, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 4),
                    Slot(0, 0x22c, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x8000_0000)]),
                    Region(3, 0x34),
                    Region(0, 4),
                    Set32(Member(3, 0x30), Bits(0x8000_0000)),
                    Answer(0x0090_3cf0, &[At(3)]),
                    Answer(0x005d_43c0, &[Sample(6)]),
                    Answer(0x0041_8830, &[Sample(7)]),
                    Answer(0x005a_c1e0, &[Sample(8)]),
                    Answer(0x0066_98d0, &[Zero]),
                    Answer(0x0090_3cd0, &[Zero]),
                    Slot(0, 0x22c, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x8000_0000)]),
                    Region(3, 0x34),
                    Region(0, 4),
                    Set32(Member(3, 0x30), Zero),
                    Answer(0x0090_3cf0, &[At(3)]),
                    Answer(0x0055_b980, &[Bits(0x8000_0000)]),
                    Answer(0x005d_43c0, &[Sample(6)]),
                    Answer(0x0041_8830, &[Sample(7)]),
                    Answer(0x005a_c1e0, &[Sample(8)]),
                    Answer(0x0066_98d0, &[Zero]),
                    Answer(0x0090_3cd0, &[Zero]),
                    Slot(0, 0x22c, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x8000_0000)]),
                    Region(3, 0x34),
                    Region(0, 4),
                    Set32(Member(3, 0x30), Zero),
                    Answer(0x0090_3cf0, &[At(3)]),
                    Answer(0x0055_b980, &[Zero]),
                    Answer(0x0066_98d0, &[Zero]),
                    Answer(0x0090_3cd0, &[Zero]),
                    Slot(0, 0x22c, &[Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_3d10,
        components::high_process_package_done(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1), Zero])],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 4),
                Answer(0x0090_3e20, &[Bits(1)]),
                Answer(0x005d_43c0, &[Sample(4)]),
                Answer(0x0041_8830, &[Sample(5)]),
                Answer(0x005a_c1e0, &[Sample(6)]),
                Answer(0x0090_3de0, &[Bits(1)]),
                Slot(0, 0x44, &[Sample(8)]),
                Answer(0x0067_efd0, &[Bits(1)]),
                Slot(0, 0x590, &[Sample(10)]),
                Answer(0x0090_3e00, &[Bits(1)]),
                Slot(0, 0x2a4, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 4),
                Answer(0x0090_3e20, &[Zero]),
                Answer(0x0090_3de0, &[Bits(1)]),
                Slot(0, 0x44, &[Sample(8)]),
                Answer(0x0067_efd0, &[Bits(1)]),
                Slot(0, 0x590, &[Sample(10)]),
                Answer(0x0090_3e00, &[Bits(1)]),
                Slot(0, 0x2a4, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 4),
                Answer(0x0090_3e20, &[Zero]),
                Answer(0x0090_3de0, &[Zero]),
                Answer(0x0090_3e00, &[Bits(1)]),
                Slot(0, 0x2a4, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 4),
                Answer(0x0090_3e20, &[Zero]),
                Answer(0x0090_3de0, &[Bits(2)]),
                Slot(0, 0x44, &[Sample(8)]),
                Answer(0x0067_efd0, &[Zero]),
                Answer(0x0090_3e00, &[Bits(1)]),
                Slot(0, 0x2a4, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 4),
                Answer(0x0090_3e20, &[Zero]),
                Answer(0x0090_3de0, &[Bits(2)]),
                Slot(0, 0x44, &[Sample(8)]),
                Answer(0x0067_efd0, &[Zero]),
                Answer(0x0090_3e00, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0092_0fd0, components::middle_high_process_should_disable_char_controller(Ptr, u32, u32) -> bool)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2)]), Region(1,0x24), Answer(0x0050_9510, &[Bits(1)]), Answer(0x0050_94f0, &[Bits(1)]), Slot(1,0x1d0, &[Sample(6)]), Answer(0x004b_66d0, &[Sample(7)])], &[Arguments(&[Sample(0), Zero, Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0095_3d80,
        components::player_character_initiate_sit_sleep_package(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x194),
                Region(0, 0x6c),
                Region(7, 4),
                Set32(Global(0x011d_ea3c), At(2)),
                Set32(Member(0, 0x68), At(7)),
                Answer(0x008b_3bb0, &[Zero]),
                Answer(0x009d_af80, &[Sample(5)]),
                Answer(0x0093_a5f0, &[Sample(6)]),
                Slot(7, 0x3e4, &[Zero]),
                Answer(0x0067_0b90, &[Sample(10)]),
                Answer(0x0067_0fc0, &[Sample(11)]),
                Answer(0x0082_6b40, &[Sample(12)]),
                Answer(0x0082_6b90, &[Sample(13)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0067_f3c0, &[Sample(16)]),
                Answer(0x0067_1d30, &[Sample(17)]),
                Answer(0x0098_4f60, &[Sample(19)]),
                Slot(0, 0x2f4, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6c),
                Region(7, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3432_0000)),
                Set32(Member(0, 0x68), At(7)),
                Answer(0x008b_3bb0, &[Bits(0x80)]),
                Answer(0x0093_a5f0, &[Sample(6)]),
                Slot(7, 0x3e4, &[Zero]),
                Answer(0x0067_0b90, &[Sample(10)]),
                Answer(0x0067_0fc0, &[Sample(11)]),
                Answer(0x0082_6b40, &[Sample(12)]),
                Answer(0x0082_6b90, &[Sample(13)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0067_f3c0, &[Sample(16)]),
                Answer(0x0067_1d30, &[Sample(17)]),
                Answer(0x0098_4f60, &[Sample(19)]),
                Slot(0, 0x2f4, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6c),
                Region(7, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3432_0000)),
                Set32(Member(0, 0x68), At(7)),
                Answer(0x008b_3bb0, &[Bits(0x80)]),
                Answer(0x0093_a5f0, &[Sample(6)]),
                Slot(7, 0x3e4, &[Bits(7)]),
                Answer(0x0089_4cc0, &[Sample(9)]),
                Answer(0x0067_0b90, &[Sample(10)]),
                Answer(0x0067_0fc0, &[Sample(11)]),
                Answer(0x0082_6b40, &[Sample(12)]),
                Answer(0x0082_6b90, &[Sample(13)]),
                Answer(0x0040_1000, &[Zero]),
                Answer(0x0067_f3c0, &[Sample(16)]),
                Answer(0x0067_1d30, &[Sample(17)]),
                Answer(0x0098_4f60, &[Sample(19)]),
                Slot(0, 0x2f4, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6c),
                Region(7, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3432_0000)),
                Set32(Member(0, 0x68), At(7)),
                Answer(0x008b_3bb0, &[Bits(0x80)]),
                Answer(0x0093_a5f0, &[Sample(6)]),
                Slot(7, 0x3e4, &[Zero]),
                Answer(0x0067_0b90, &[Sample(10)]),
                Answer(0x0067_0fc0, &[Sample(11)]),
                Answer(0x0082_6b40, &[Sample(12)]),
                Answer(0x0082_6b90, &[Sample(13)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0067_f030, &[Zero]),
                Answer(0x0067_f3c0, &[Sample(16)]),
                Answer(0x0067_1d30, &[Sample(17)]),
                Answer(0x0098_4f60, &[Sample(19)]),
                Slot(0, 0x2f4, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x6c),
                Region(7, 4),
                Set32(Global(0x011d_ea3c), Bits(0x3432_0000)),
                Set32(Member(0, 0x68), At(7)),
                Answer(0x008b_3bb0, &[Bits(0x80)]),
                Answer(0x0093_a5f0, &[Sample(6)]),
                Slot(7, 0x3e4, &[Zero]),
                Answer(0x0067_0b90, &[Sample(10)]),
                Answer(0x0067_0fc0, &[Sample(11)]),
                Answer(0x0082_6b40, &[Sample(12)]),
                Answer(0x0082_6b90, &[Sample(13)]),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x0067_f030, &[Bits(1)]),
                Answer(0x0067_f3c0, &[Sample(16)]),
                Answer(0x0067_1d30, &[Sample(17)]),
                Answer(0x0067_0b30, &[Sample(18)]),
                Answer(0x0098_4f60, &[Sample(19)]),
                Slot(0, 0x2f4, &[Sample(20)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00992480() {
    Diff::new(entry!(
        0x0099_2480,
        components::combatmanager_invoke_slot(Ptr, Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Zero])],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x6c),
                Region(3, 4),
                Set32(Member(1, 0x68), At(3)),
                Slot(3, 0x22c, &[Bits(1)]),
                Answer(0x0041_ca90, &[Bits(0x18), Zero]),
                Answer(0x0099_29e0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x6c),
                Region(3, 4),
                Set32(Member(1, 0x68), At(3)),
                Slot(3, 0x22c, &[Zero, Zero]),
                Slot(1, 0x40c, &[Sample(6)]),
                Answer(0x0099_29e0, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 0x6c),
                Region(3, 4),
                Set32(Member(1, 0x68), At(3)),
                Slot(3, 0x22c, &[Bits(0x2000_0000)]),
                Answer(0x0041_ca90, &[Bits(0x18), Bits(0x18)]),
                Answer(0x009f_8330, &[Sample(9)]),
                Answer(0x0099_29e0, &[Sample(10)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0099_a360, components::combatstate_test_p_last_target(Ptr, u32, u32) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0x1c4),
                Set32(Member(0, 0x1c0), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x1c4),
                Set32(Member(0, 0x1c0), Zero),
                Set32(Member(0, 0x6c), Bits(0x8000_0001)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x1c8),
                Set32(Member(0, 0x1c0), Zero),
                Set32(Member(0, 0x6c), Bits(1)),
                Answer(0x004f_d3e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x1c8),
                Region(6, 4),
                Set32(Member(0, 0x1c0), Zero),
                Set32(Member(0, 0x6c), Bits(1)),
                Answer(0x004f_d3e0, &[At(6)]),
                Slot(6, 0x34, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x1c8),
                Region(6, 4),
                Set32(Member(0, 0x1c0), Zero),
                Set32(Member(0, 0x6c), Bits(1)),
                Answer(0x004f_d3e0, &[At(6)]),
                Slot(6, 0x34, &[Bits(7)]),
                Answer(0x0099_a3e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x1c8),
                Region(6, 4),
                Set32(Member(0, 0x1c0), Zero),
                Set32(Member(0, 0x6c), Bits(1)),
                Answer(0x004f_d3e0, &[At(6)]),
                Slot(6, 0x34, &[Bits(7)]),
                Answer(0x0099_a3e0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_39f0,
        components::combatstate_update_argument(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(2)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x009a_3950, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(1)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x009a_3950, &[Sample(7)]),
            ],
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_3bc0,
        components::combatstate_update_argument_2(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(2)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x009a_3a80, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xefc0_0000), Bits(0xef80_0001)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x009a_3a80, &[Sample(7)]),
            ],
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009b_b6d0,
        components::muzzleflash_invoke_process_lists_muzzle_flash(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Slot(0, 0x100, &[Zero]),
                Answer(0x0097_8740, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x68), Zero),
                Slot(0, 0x100, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x6c),
                Region(4, 4),
                Set32(Member(0, 0x68), At(4)),
                Slot(0, 0x100, &[Bits(0x80)]),
                Slot(4, 0x6b8, &[Bits(1), Sample(6), Bits(1), Sample(15)]),
                Answer(0x0082_5c00, &[Bits(1)]),
                Answer(0x0041_81e0, &[Zero]),
                Slot(4, 0x6c4, &[Sample(12)]),
                Slot(4, 0x6b4, &[Sample(13)]),
                Answer(0x009b_b690, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x6c),
                Region(4, 4),
                Set32(Member(0, 0x68), At(4)),
                Slot(0, 0x100, &[Bits(0x80)]),
                Slot(4, 0x6b8, &[Zero, Bits(1), Sample(15)]),
                Slot(4, 0x6c4, &[Sample(12)]),
                Slot(4, 0x6b4, &[Sample(13)]),
                Answer(0x009b_b690, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x6c),
                Region(4, 4),
                Set32(Member(0, 0x68), At(4)),
                Slot(0, 0x100, &[Bits(0x80)]),
                Slot(
                    4,
                    0x6b8,
                    &[Bits(0x0200_0000), Sample(6), Sample(9), Bits(1), Sample(15)],
                ),
                Answer(0x0082_5c00, &[Bits(1)]),
                Answer(0x0041_81e0, &[Bits(1)]),
                Answer(0x0096_11e0, &[Bits(0x1000_0001)]),
                Answer(0x0047_6c90, &[Zero]),
                Slot(4, 0x6c4, &[Sample(12)]),
                Slot(4, 0x6b4, &[Sample(13)]),
                Answer(0x009b_b690, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x6c),
                Region(4, 4),
                Set32(Member(0, 0x68), At(4)),
                Slot(0, 0x100, &[Bits(0x80)]),
                Slot(
                    4,
                    0x6b8,
                    &[Bits(0x0200_0000), Sample(6), Sample(9), Bits(1), Sample(15)],
                ),
                Answer(0x0082_5c00, &[Bits(1)]),
                Answer(0x0041_81e0, &[Bits(1)]),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0047_6c90, &[Zero]),
                Answer(0x009b_b690, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x6c),
                Region(4, 4),
                Set32(Member(0, 0x68), At(4)),
                Slot(0, 0x100, &[Bits(0x80)]),
                Slot(4, 0x6b8, &[Bits(0x0200_0000), Sample(6), Sample(9), Zero]),
                Answer(0x0082_5c00, &[Bits(1)]),
                Answer(0x0041_81e0, &[Bits(1)]),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0047_6c90, &[Zero]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009f_65f0,
        components::sandboxpackage_update_choice_array_construct_items(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(2)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x009f_6460, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xc000_0000), Bits(0x8000_0001)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x009f_6460, &[Sample(7)]),
            ],
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009f_90f0,
        components::spectatorpackage_update_threats_construct(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(2)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x009f_8de0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8800_0000), Bits(0x8000_0001)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x009f_8de0, &[Sample(7)]),
            ],
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_d2d0])
    .run()
    .assert_same();
}

#[test]
fn conditions_from_008d7220() {
    Diff::new(entry!(
        0x008d_7220,
        components::actor_update_type_actor(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_7340,
        components::tes_object_refr_update_offset(Ptr)
    ))
    .family(&AI)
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
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_4db0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_74a0,
        components::highprocess_update_offset(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(1)),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Member(0, 0x30), Bits(1)),
                Answer(0x0048_39c0, &[Sample(2)]),
                Answer(0x00ec_43fb, &[Bits(1)]),
                Answer(0x0056_4db0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_02f0, components::high_process_get_actor_float_value(Ptr, u32, u32, u32) -> f32)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0x42c), Set32(Member(0,0x428),Zero), Answer(0x0040_1000, &[Zero]), Answer(0x0090_0400, &[Zero]), Answer(0x0090_03e0, &[Sample(10)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0x42c), Set32(Member(0,0x428),Bits(1)), Answer(0x0090_0400, &[Zero]), Answer(0x0090_03e0, &[Sample(10)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0x42c), Set32(Member(0,0x428),Zero), Answer(0x0040_1000, &[Bits(1)]), Answer(0x008c_6e90, &[Sample(6)]), Answer(0x0090_0400, &[Zero]), Answer(0x0090_03e0, &[Sample(10)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0x42c), Set32(Member(0,0x428),Zero), Answer(0x0040_1000, &[Bits(1)]), Answer(0x008c_6e90, &[Sample(6)]), Answer(0x0090_0400, &[Bits(1)]), Answer(0x0092_ce00, &[Sample(8)]), Answer(0x008c_6f00, &[Sample(9)]), Answer(0x0090_03e0, &[Sample(10)])]], true).run().assert_same();
    Diff::new(entry!(
        0x0090_0780,
        components::high_process_set_cached_actor_value_out_of_date(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Zero),
                Answer(0x0040_1000, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Bits(1)),
                Answer(0x008c_6f40, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x42c),
                Set32(Member(0, 0x428), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x008c_6e90, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_3f50,
        components::high_process_remove_detection_event(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3e0),
                Set32(Member(0, 0x3dc), Bits(1)),
                Answer(0x0040_1030, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3e0),
                Set32(Member(0, 0x3dc), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_5250,
        components::high_process_set_path_look_at_target(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x2b0),
                Answer(0x0056_4db0, &[Sample(3)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x2b0)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_cce0,
        components::player_character_position_player_exterior(
            Ptr, f32, f32, f32, f32, f32, f32, Ptr, bool
        )
    ))
    .with_paths(
        &[
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Bits(1),
                    Sample(8),
                ]),
                Set32(Global(0x011c_9618), Zero),
                Set32(Global(0x011c_3f2c), Sample(16)),
                Answer(0x0040_6d90, &[Sample(11), Sample(12)]),
                Answer(0x0058_75a0, &[Zero]),
                Answer(0x0093_d500, &[Sample(14)]),
                Answer(0x0058_5b30, &[Zero]),
                Answer(0x0046_1330, &[Zero]),
            ],
            &[Arguments(&[
                Sample(0),
                Sample(1),
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
                Sample(6),
                Zero,
                Sample(8),
            ])],
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Bits(1),
                    Sample(8),
                ]),
                Set32(Global(0x011c_9618), Bits(1)),
                Set32(Global(0x011c_3f2c), Sample(16)),
                Answer(0x0052_8540, &[Sample(10)]),
                Answer(0x0040_6d90, &[Sample(11), Sample(12)]),
                Answer(0x0058_75a0, &[Zero]),
                Answer(0x0093_d500, &[Sample(14)]),
                Answer(0x0058_5b30, &[Zero]),
                Answer(0x0046_1330, &[Zero]),
            ],
            &[
                Arguments(&[
                    Sample(0),
                    Sample(1),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                    Sample(6),
                    Bits(1),
                    Sample(8),
                ]),
                Set32(Global(0x011c_9618), Zero),
                Set32(Global(0x011d_ea3c), Sample(18)),
                Answer(0x0040_6d90, &[Sample(11), Sample(12)]),
                Answer(0x0058_75a0, &[Bits(1)]),
                Answer(0x0093_d500, &[Sample(14)]),
                Answer(0x0093_c200, &[Sample(19)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0094_eb40,
        components::playercharacter_set3_d(Ptr, Ptr, u8)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x694),
                Set32(Global(0x011d_ea0c), Bits(1)),
                Set32(Member(0, 0x68c), Bits(1)),
                Set32(Member(0, 0x690), Bits(1)),
                Set32(Global(0x011e_07d0), Sample(13)),
                Set32(Global(0x011e_07d4), Sample(14)),
                Set32(Global(0x011e_07d8), Sample(15)),
                Set32(Global(0x011c_3b3c), Sample(19)),
                Answer(0x005d_c960, &[Bits(1)]),
                Answer(0x0057_02e0, &[Sample(7)]),
                Answer(0x0041_8e00, &[Sample(9)]),
                Answer(0x0041_8d20, &[Sample(11)]),
                Answer(0x0066_b0d0, &[Sample(12)]),
                Answer(0x0040_3d30, &[Sample(16)]),
                Answer(0x0040_3df0, &[Sample(17)]),
                Answer(0x0046_4f30, &[Sample(18)]),
                Answer(0x0045_a5e0, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x694),
                Set32(Global(0x011d_ea0c), Zero),
                Set32(Member(0, 0x68c), Bits(1)),
                Set32(Member(0, 0x690), Bits(1)),
                Set32(Global(0x011e_07d0), Sample(13)),
                Set32(Global(0x011e_07d4), Sample(14)),
                Set32(Global(0x011e_07d8), Sample(15)),
                Set32(Global(0x011c_3b3c), Sample(19)),
                Answer(0x0057_02e0, &[Sample(7)]),
                Answer(0x0041_8e00, &[Sample(9)]),
                Answer(0x0041_8d20, &[Sample(11)]),
                Answer(0x0066_b0d0, &[Sample(12)]),
                Answer(0x0040_3d30, &[Sample(16)]),
                Answer(0x0040_3df0, &[Sample(17)]),
                Answer(0x0046_4f30, &[Sample(18)]),
                Answer(0x0045_a5e0, &[Sample(20)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x694),
                Set32(Global(0x011d_ea0c), Bits(0x8000_0000)),
                Set32(Member(0, 0x68c), Bits(1)),
                Set32(Member(0, 0x690), Bits(1)),
                Set32(Global(0x011e_07d0), Sample(13)),
                Set32(Global(0x011e_07d4), Sample(14)),
                Set32(Global(0x011e_07d8), Sample(15)),
                Set32(Global(0x011c_3b3c), Sample(19)),
                Answer(0x005d_c960, &[Zero]),
                Answer(0x0067_8ce0, &[Bits(1)]),
                Answer(0x0057_02e0, &[Sample(7)]),
                Answer(0x0041_8e00, &[Sample(9)]),
                Answer(0x0041_8d20, &[Sample(11)]),
                Answer(0x0066_b0d0, &[Sample(12)]),
                Answer(0x0040_3d30, &[Sample(16)]),
                Answer(0x0040_3df0, &[Sample(17)]),
                Answer(0x0046_4f30, &[Sample(18)]),
                Answer(0x0045_a5e0, &[Sample(20)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x8000_0000), Sample(2)]),
                Set32(Global(0x011d_ea0c), Bits(0x8000_0000)),
                Answer(0x005d_c960, &[Zero]),
                Answer(0x0067_8ce0, &[Zero]),
                Answer(0x0057_02e0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Zero, Sample(2)]),
                Set32(Global(0x011d_ea0c), Bits(0x8000_0000)),
                Answer(0x005d_c960, &[Zero]),
                Answer(0x0067_8ce0, &[Zero]),
                Answer(0x005b_5e40, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x694),
                Set32(Global(0x011d_ea0c), Bits(0x8000_0000)),
                Set32(Member(0, 0x68c), Zero),
                Set32(Member(0, 0x690), Zero),
                Set32(Global(0x011e_07d0), Sample(13)),
                Set32(Global(0x011e_07d4), Sample(14)),
                Set32(Global(0x011e_07d8), Sample(15)),
                Set32(Global(0x011c_3b3c), Sample(19)),
                Answer(0x005d_c960, &[Bits(0x80)]),
                Answer(0x0057_02e0, &[Sample(7)]),
                Answer(0x0066_b0d0, &[Sample(12)]),
                Answer(0x0040_3d30, &[Sample(16)]),
                Answer(0x0040_3df0, &[Sample(17)]),
                Answer(0x0046_4f30, &[Sample(18)]),
                Answer(0x0045_a5e0, &[Sample(20)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0095_3ee0,
        components::player_character_initiate_get_up_package(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x194),
                Set32(Global(0x011d_ea3c), At(1)),
                Answer(0x008b_3bb0, &[Zero]),
                Answer(0x009d_af80, &[Sample(4)]),
                Answer(0x0093_a6f0, &[Sample(5)]),
                Answer(0x008a_75a0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Answer(0x008b_3bb0, &[Bits(0x80)]),
                Answer(0x0093_a6f0, &[Sample(5)]),
                Answer(0x008a_75a0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_24d0,
        components::playercharacter_invoke_add_44_to_address(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0041_8250, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0041_8250, &[Bits(1)]),
                Answer(0x004b_0460, &[Zero, Zero]),
                Answer(0x0088_b4e0, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0041_8250, &[Bits(1)]),
                Answer(0x004b_0460, &[Bits(1), Zero]),
                Answer(0x0095_0bb0, &[Sample(4)]),
                Answer(0x0045_6610, &[Zero]),
                Answer(0x0088_b4e0, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0041_8250, &[Bits(1)]),
                Answer(0x004b_0460, &[Bits(1)]),
                Answer(0x0095_0bb0, &[Sample(4)]),
                Answer(0x0045_6610, &[Bits(1)]),
                Answer(0x006e_5cc0, &[Sample(6)]),
                Answer(0x0088_b4e0, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0041_8250, &[Bits(8)]),
                Answer(0x004b_0460, &[Bits(1), Bits(1)]),
                Answer(0x0095_0bb0, &[Sample(4), Sample(8)]),
                Answer(0x0045_6610, &[Zero, Zero]),
                Answer(0x0088_b4e0, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x005d_43c0, &[Sample(1)]),
                Answer(0x0041_8250, &[Bits(2)]),
                Answer(0x004b_0460, &[Bits(1), Bits(1)]),
                Answer(0x0095_0bb0, &[Sample(4), Sample(8)]),
                Answer(0x0045_6610, &[Zero, Bits(1)]),
                Answer(0x006e_5cc0, &[Sample(10)]),
                Answer(0x0088_b4e0, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_b840, components::combat_action_attack_grenade_flush_target_can_execute(Ptr, u32, u32, u32) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Answer(0x0097_9e90, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Answer(0x0097_9e90, &[Bits(1)]), Answer(0x0058_6150, &[Sample(5)]), Answer(0x0099_ac20, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0098_05b0,
        components::combatcontroller_invoke_p_combat_plan(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa8),
                Set32(Member(0, 0xa0), Bits(1)),
                Answer(0x0044_edb0, &[Zero]),
                Answer(0x0098_0700, &[Bits(1)]),
                Answer(0x009a_0650, &[Sample(6)]),
                Answer(0x0098_0720, &[Zero]),
                Answer(0x0098_0740, &[Sample(9)]),
                Answer(0x009a_03d0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa4),
                Set32(Member(0, 0xa0), Zero),
                Answer(0x009a_0680, &[Sample(14)]),
                Answer(0x009a_03d0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa8),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Answer(0x0044_edb0, &[Zero]),
                Answer(0x0098_0700, &[Zero]),
                Answer(0x0077_8970, &[Bits(1)]),
                Answer(0x0082_5c00, &[Zero]),
                Answer(0x0097_b050, &[Zero]),
                Answer(0x009a_03d0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa8),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Answer(0x0044_edb0, &[Zero]),
                Answer(0x0098_0700, &[Bits(0x200)]),
                Answer(0x009a_0650, &[Sample(6)]),
                Answer(0x0098_0720, &[Bits(0x4000_0000)]),
                Answer(0x009a_0370, &[Sample(8)]),
                Answer(0x0098_0740, &[Sample(9)]),
                Answer(0x0098_0770, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa8),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Answer(0x0044_edb0, &[Zero]),
                Answer(0x0098_0700, &[Zero]),
                Answer(0x0077_8970, &[Zero]),
                Answer(0x0097_b050, &[Zero]),
                Answer(0x009a_0680, &[Sample(14)]),
                Answer(0x009a_03d0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xa8),
                Region(12, 8),
                Set32(Member(0, 0xa0), Bits(0x8000_0000)),
                Set32(Member(12, 4), Zero),
                Answer(0x0044_edb0, &[Zero]),
                Answer(0x0098_0700, &[Zero]),
                Answer(0x0077_8970, &[Zero]),
                Answer(0x0097_b050, &[At(12)]),
                Answer(0x009a_0680, &[Sample(14)]),
                Answer(0x0098_0770, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_f690, components::bs_simple_array_combat_target_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0098_ed60, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0098_ed60, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0098_f6c0, components::bs_simple_array_combat_member_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0098_f020, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0098_f020, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0098_f6f0, components::bs_simple_array_combat_search_location_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0098_f2d0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0098_f2d0, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn conditions_from_0098f720() {
    Diff::new(entry!(0x0098_f720, components::bs_simple_array_combat_search_door_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0098_f4f0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0098_f4f0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0098_f750, components::bs_simple_array_combat_group_cluster_pointer_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0098_f540, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0098_f540, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0098_f780, components::bs_simple_array_group_member_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0098_f560, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0098_f560, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0099_47f0, components::query_resolve_value(Ptr, i32, i32) -> i32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(u32::MAX), Sample(2)]),
                    Answer(0x0099_4830, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Zero, Sample(2)]),
                    Answer(0x0099_4830, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Zero, Sample(2)]),
                    Answer(0x0099_4830, &[Bits(1)]),
                    Answer(0x0098_4470, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_6710, components::bs_simple_array_combat_plan_node_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0099_6540, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0099_6540, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0099_6740, components::bs_scrap_array_combat_plan_node_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0099_6560, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0099_6560, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0099_6770, components::bs_simple_array_combat_plan_link_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0099_6640, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0099_6640, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0099_67a0, components::bs_scrap_array_combat_plan_link_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0099_6660, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0099_6660, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0099_67d0, components::bs_simple_array_a_star_node_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0099_66f0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0099_66f0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0099_6d80, components::bs_scrap_array_a_star_node_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0099_6c80, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0099_6c80, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0099_7cb0,
        components::combatstate_invoke_in_order(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x0093_1850, &[Zero]),
                Answer(0x0099_7cf0, &[Sample(4)]),
                Answer(0x0099_8a50, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x0093_1850, &[Bits(1)]),
                Answer(0x0099_9160, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_9160,
        components::combatstate_invoke_controller_group(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(15, 4),
                Set8(Member(0, 0x77), Zero),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x0040_30b0, &[Bits(1)]),
                Answer(0x004f_b070, &[Sample(4)]),
                Answer(0x0098_87b0, &[Sample(5)]),
                Answer(0x008d_7f80, &[Zero, Bits(1)]),
                Answer(0x009a_1060, &[Sample(14)]),
                Answer(0x0040_3e20, &[At(15)]),
                Answer(0x008d_7f40, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(15, 4),
                Set8(Member(0, 0x77), Zero),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x0040_30b0, &[Zero]),
                Answer(0x008d_7f80, &[Zero, Bits(1)]),
                Answer(0x009a_1060, &[Sample(14)]),
                Answer(0x0040_3e20, &[At(15)]),
                Answer(0x008d_7f40, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(15, 4),
                Set8(Member(0, 0x77), Bits(1)),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x0040_30b0, &[Zero]),
                Answer(0x0099_93c0, &[Sample(7)]),
                Answer(0x008d_7f80, &[Zero, Bits(1)]),
                Answer(0x009a_1060, &[Sample(14)]),
                Answer(0x0040_3e20, &[At(15)]),
                Answer(0x008d_7f40, &[Sample(17)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(10, 4),
                Region(15, 4),
                Set8(Member(0, 0x77), Zero),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x0040_30b0, &[Zero]),
                Answer(0x008d_7f80, &[Bits(0x80), Bits(1)]),
                Answer(0x009a_1010, &[Sample(9)]),
                Answer(0x0040_3e20, &[At(10), At(15)]),
                Answer(0x008d_7f40, &[Sample(12), Sample(17)]),
                Answer(0x009a_1060, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c8),
                Region(10, 4),
                Set8(Member(0, 0x77), Zero),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x0040_30b0, &[Zero]),
                Answer(0x008d_7f80, &[Bits(0x80), Zero]),
                Answer(0x009a_1010, &[Sample(9)]),
                Answer(0x0040_3e20, &[At(10)]),
                Answer(0x008d_7f40, &[Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_0510,
        components::combat_cover_map_reserve_cover_location(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[Zero, Bits(0x8000_0000)]),
                Answer(0x005d_c960, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x1c8),
                Set32(Global(0x011f_1958), Sample(4)),
                Answer(0x005d_c960, &[Zero]),
                Answer(0x0096_11e0, &[Sample(5)]),
                Answer(0x0098_3280, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_0560, components::combatcovermap_test_reserve_test(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[Zero, Bits(0x8000_0000)]),
                    Answer(0x005d_c960, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0x1c8),
                    Set32(Global(0x011f_1958), Sample(4)),
                    Answer(0x005d_c960, &[Zero]),
                    Answer(0x0096_11e0, &[Sample(5)]),
                    Answer(0x0098_3420, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009a_05b0,
        components::combat_cover_map_unreserve_cover_location(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x8000_0000)]),
                Region(0, 0x1c8),
                Set32(Global(0x011f_1958), Sample(4)),
                Answer(0x005d_c960, &[Bits(1)]),
                Answer(0x0096_11e0, &[Sample(5)]),
                Answer(0x0098_3520, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_0a80, components::combatstate_test_p_combat_controller(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c8),
                    Answer(0x0040_30b0, &[Bits(1)]),
                    Answer(0x0097_ee90, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c8),
                    Set32(Member(0, 0xc4), Zero),
                    Answer(0x0040_30b0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c8),
                    Answer(0x0040_30b0, &[Bits(0x8000_0000)]),
                    Answer(0x0097_ee90, &[Zero]),
                    Answer(0x0098_1420, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c8),
                    Answer(0x0040_30b0, &[Bits(0x8000_0000)]),
                    Answer(0x0097_ee90, &[Zero]),
                    Answer(0x0098_1420, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c8),
                    Region(5, 1),
                    Set32(Member(0, 0xc4), At(5)),
                    Answer(0x0040_30b0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_009a2cc0() {
    Diff::new(entry!(
        0x009a_2cc0,
        components::combatstate_update_offset(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x0048_39c0, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_3220,
        components::combatstate_update_offset_2(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x0048_39c0, &[Sample(3)]),
                Answer(0x00ec_43fb, &[Sample(4)]),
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
    Diff::new(entry!(0x009a_3850, components::bs_simple_array_tes_object_weap_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x009a_3410, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x009a_3410, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x009a_3880, components::bs_simple_array_unreachable_cover_location_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x009a_3460, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x009a_3460, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x009a_38b0, components::bs_simple_array_unreachable_location_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x009a_35f0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x009a_35f0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x009a_38e0, components::bs_simple_array_weapon_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x009a_3810, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x009a_3810, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x009a_a150,
        components::invoke_format_into(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(u32::MAX)]),
                Region(0, 8),
                Answer(0x009a_a1b0, &[Sample(6)]),
                Answer(0x009a_a120, &[Sample(7)]),
                Answer(0x0040_6d00, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                Region(0, 4),
                Answer(0x009a_a1b0, &[Sample(6)]),
                Answer(0x009a_a120, &[Sample(7)]),
                Answer(0x0040_6d00, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009b_5720,
        components::hit_data_initialize_hit_data_ov5(Ptr, u32, u32, f32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1), Sample(2), Sample(3)])],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x1c),
                Answer(0x009b_5a30, &[Sample(9)]),
                Answer(0x009b_73d0, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009c_71c0, components::vats_get_current_action(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(2)),
                    Set32(Member(0, 0), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009c_b830,
        components::combat_procedure_attack_grenade_fired_projectile(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x31),
                Region(3, 4),
                Set8(Member(0, 0x30), Bits(1)),
                Set8(Member(0, 0x14), Zero),
                Answer(0x0040_3e20, &[At(3)]),
                Answer(0x0096_6a00, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x31),
                Set8(Member(0, 0x30), Zero),
                Set8(Member(0, 0x14), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x31),
                Set8(Member(0, 0x30), Zero),
                Set8(Member(0, 0x14), Bits(1)),
                Answer(0x0058_6150, &[Sample(8)]),
                Answer(0x009c_b440, &[Sample(9)]),
                Answer(0x009c_aae0, &[Sample(10)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x009e_98d0, components::detailedactorpathhandler_get_m_us_size(Ptr, u32) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x0001_0000)]),
                Region(0, 0xc),
                Set16(Member(0, 0xa), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0xc),
                Region(3, 0x14),
                Set16(Member(0, 0xa), Bits(9)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0xe),
                Region(3, 0x14),
                Set16(Member(0, 0xa), Bits(9)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 0x10), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0xe),
                Region(3, 0x14),
                Set16(Member(0, 0xa), Bits(5)),
                Set32(Member(0, 4), At(3)),
                Set32(Member(3, 0x10), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_2b30, components::patrolpackage_release(Ptr)))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Set32(Member(0, 0x24), Bits(0x4000_0001)),
                    Set32(Member(0, 0x34), Bits(0x6000_0000)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Region(3, 0x14),
                    Set32(Member(0, 0x24), Bits(0x8000_0005)),
                    Set32(Member(0, 0x34), Bits(0x4000_0004)),
                    Set32(Member(0, 0x20), At(3)),
                    Set32(Member(3, 0x10), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Region(3, 0x14),
                    Set32(Member(0, 0x24), Bits(0x8000_0005)),
                    Set32(Member(0, 0x34), Bits(0x4000_0004)),
                    Set32(Member(0, 0x20), At(3)),
                    Set32(Member(3, 0x10), Bits(1)),
                    Answer(0x005d_43c0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x38),
                    Region(3, 0x14),
                    Set32(Member(0, 0x24), Bits(0x8000_0005)),
                    Set32(Member(0, 0x34), Bits(0x4000_0004)),
                    Set32(Member(0, 0x20), At(3)),
                    Set32(Member(3, 0x10), Bits(1)),
                    Answer(0x005d_43c0, &[Bits(1)]),
                    Answer(0x0042_f300, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_2d40, components::patrol_actor_package_data_get_initial_reference_for_setup(u32, u32) -> u32)).family(&AI).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x0055_b980, &[Bits(1)]), Answer(0x0067_f390, &[Zero]), Answer(0x0056_9b80, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x0055_b980, &[Zero]), Answer(0x0056_9b80, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x0055_b980, &[Bits(1)]), Answer(0x0067_f390, &[Bits(1)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x0055_b980, &[Bits(1)]), Answer(0x0067_f390, &[Zero]), Answer(0x0056_9b80, &[Bits(1)])]], false).run().assert_same();
    Diff::new(entry!(0x009f_3390, components::patrol_actor_package_data_get_current_reference(Ptr) -> u32)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[Zero]), Answer(0x0076_b610, &[Bits(1)])], &[Arguments(&[At(0)]), Region(0,0x38), Region(3,0x14), Set32(Member(0,0x34),Bits(4)), Set32(Member(0,0x20),At(3)), Answer(0x0076_b610, &[Zero])]], false).run().assert_same();
    Diff::new(entry!(0x009f_3c10, components::sand_box_actor_package_data_move_to_next_location(Ptr) -> bool)).family(&AI).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x14), Set32(Member(0,0x10),Zero)], &[Arguments(&[At(0)]), Region(0,0x20), Set32(Member(0,0x10),Bits(1)), Set32(Member(0,0x1c),Zero), Answer(0x0082_5c00, &[Zero])], &[Arguments(&[At(0)]), Region(0,0x20), Set32(Member(0,0x10),Bits(1)), Set32(Member(0,0x1c),Bits(u32::MAX))], &[Arguments(&[At(0)]), Region(0,0x20), Set32(Member(0,0x10),Bits(1)), Set32(Member(0,0x1c),Zero), Answer(0x0082_5c00, &[Bits(1)]), Answer(0x005d_43c0, &[Sample(4)]), Answer(0x0041_e410, &[Zero])], &[Arguments(&[At(0)]), Region(0,0x20), Set32(Member(0,0x10),Bits(1)), Set32(Member(0,0x1c),Zero), Answer(0x0082_5c00, &[Bits(1)]), Answer(0x005d_43c0, &[Sample(4)]), Answer(0x0041_e410, &[Bits(1)])], &[Arguments(&[At(0)]), Region(0,0x20), Set32(Member(0,0x10),Bits(1)), Set32(Member(0,0x1c),Zero), Answer(0x0082_5c00, &[Bits(1)]), Answer(0x005d_43c0, &[Sample(4)]), Answer(0x0041_e410, &[Bits(2)])]], false).run().assert_same();
    Diff::new(
        entry!(0x009f_9500, components::trespasspackage_query_tes_package_save_size(Ptr) -> u16),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_e45c), Sample(2)),
                Answer(0x0067_8fd0, &[Sample(1)]),
                Answer(0x008d_f040, &[Bits(0x80)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Set32(Global(0x011d_e45c), Sample(2)),
                Answer(0x0067_8fd0, &[Sample(1)]),
                Answer(0x008d_f040, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_009003e0() {
    Diff::new(entry!(0x0090_03e0, components::highprocess_get_stride(Ptr, u32) -> f32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Bits(2)]), Region(0, 0x18)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_0400, components::highprocess_get_stride_2(Ptr, u32) -> u8))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Bits(2)]), Region(0, 0x11)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0092_69f0, components::middlehighprocess_test_argument(u32) -> bool))
        .family(&AI)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0062_1270, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0092_b9c0, components::middle_high_process_get_damage_node(Ptr, u32) -> u32),
    )
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x1f0)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_ae40,
        components::playercharacter_invoke_in_order(Ptr, u32, f32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0088_0700, &[Sample(3)]),
            Answer(0x0070_4e10, &[Sample(4)]),
            Answer(0x0088_08f0, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_ac90, components::combataction_get_stride(Ptr, u32) -> f32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x50)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_bd00, components::combatactions_get_stride(Ptr, u32) -> f32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0xcc)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_beb0, components::combatactions_test_find_combat_location(u32, u32, u32) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)]), Answer(0x0058_6150, &[Sample(3)]), Answer(0x0099_ac20, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x0097_c150, components::combatactions_get_stride_2(Ptr, u32) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x20)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_ccf0,
        components::combat_action_ignore_blocked_target_execute(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0058_6150, &[Sample(3)]),
            Answer(0x0097_cd10, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_cfc0, components::combatactions_get_stride_3(Ptr, u32) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x1a4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_d110, components::combatactions_get_stride_4(Ptr, u32) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x1b8)]], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0098_00e0, components::combatcontroller_test_in_order(Ptr, u32, Ptr) -> bool),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0097_ae90, &[Sample(3)]),
            Answer(0x0097_fd80, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_0700, components::combatcontroller_get_stride(Ptr, i32) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x1c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_0720, components::combatcontroller_get_stride_2(Ptr, i32) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x74)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_48b0, components::combatplanner_get_stride(Ptr, u32) -> u32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 4),
                Region(2, 0x14),
                Region(3, 4),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0x10), At(3)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_009948d0() {
    Diff::new(entry!(0x0099_48d0, components::combatplanner_get_stride_2(Ptr, u32) -> u32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 4),
                Region(2, 0x14),
                Region(3, 0x10),
                Set32(Member(0, 0), At(2)),
                Set32(Member(2, 0x10), At(3)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009c_ef70, components::combatprocedureattackmelee_get_stride(u32, u32) -> f32),
    )
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x110)]], true)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x009c_ef90, components::combatprocedureattackmelee_get_stride_2(u32, u32) -> f32),
    )
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Bits(4)]), Region(0, 0x124)]], true)
    .run()
    .assert_same();
}
