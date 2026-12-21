use super::*;
use engine_typed::ai::{operations, AI};

#[test]
fn writes_from_006f25d0() {
    Diff::new(entry!(
        0x006f_25d0,
        operations::bs_simple_array_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0084_54f0, &[Sample(2)]),
            Answer(0x006f_25b0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_26f0,
        operations::bs_simple_array_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0084_54f0, &[Sample(2)]),
            Answer(0x006f_26d0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x006f_2810,
        operations::bs_simple_array_destruct_3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0084_54f0, &[Sample(2)]),
            Answer(0x006f_27f0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0084_4470, operations::ni_t_map_base_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x0084_44d0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0084_4600,
        operations::ni_t_map_base_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0084_4660, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_7630, operations::ai_linear_task_thread_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x50),
                Answer(0x008c_76a0, &[Sample(2)]),
                Answer(0x00c8_5770, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_82a0, operations::aitaskmanager_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x40),
                Answer(0x008c_82e0, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_8430, operations::aitaskmanager_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x008c_83a0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_8830, operations::aitaskmanager_construct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x008c_82e0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_8890,
        operations::aitaskmanager_destruct_2(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x008c_83a0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_89a0, operations::aitaskmanager_construct_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x3c),
                Answer(0x008c_82e0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_8a00,
        operations::aitaskmanager_destruct_3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x008c_83a0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_8ae0, operations::aitaskmanager_construct_4(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Answer(0x008c_82e0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_8b50,
        operations::aitaskmanager_destruct_4(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x008c_83a0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_8b70,
        operations::package_update_task_data_handle_count_message(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x44),
            Set32(Global(0x011d_ea3c), Sample(5)),
            Answer(0x008c_8bd0, &[Sample(4)]),
            Answer(0x008c_8bb0, &[Sample(6)]),
            Answer(0x0045_38a0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_9020, operations::aitaskmanager_construct_5(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x40),
                Answer(0x008c_82e0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_008c9080() {
    Diff::new(entry!(
        0x008c_9080,
        operations::aitaskmanager_destruct_5(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x008c_83a0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_9170, operations::movement_task_data_constructor(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x3c),
                Answer(0x008c_82e0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_91d0,
        operations::movement_task_data_destructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x008c_83a0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_a680, operations::ai_task_message_pool_constructor(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x008c_a800, &[Sample(1)]),
                Answer(0x00ec_782f, &[Sample(3)]),
                Answer(0x008c_a830, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_10f0,
        operations::high_process_clear_default_head_track_target(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x411),
            Answer(0x0090_14d0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_5580, operations::highprocess_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Answer(0x0090_5990, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_af30, operations::construct_2(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0096_afe0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0097_ad10, operations::combat_action_attack_ranged_construct(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x0097_9bd0, &[Sample(2)]),
            Answer(0x0097_ade0, &[Sample(4)]),
            Answer(0x0098_4390, &[Sample(5), Sample(6), Sample(7), Sample(8)]),
            Answer(0x0097_adc0, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_bbd0, operations::combatactions_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0097_9bd0, &[Sample(2)]),
                Answer(0x0097_ade0, &[Sample(4)]),
                Answer(0x0098_4390, &[Sample(5)]),
                Answer(0x0097_adc0, &[Sample(6)]),
                Answer(0x0097_bc60, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_bfe0, operations::combatactions_construct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0097_bbd0, &[Sample(2)]),
                Answer(0x0097_c070, &[Sample(4)]),
                Answer(0x0097_ade0, &[Sample(5)]),
                Answer(0x0097_bc60, &[Sample(6), Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_c170, operations::combatactions_construct_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0097_ad10, &[Sample(2)]),
                Answer(0x0097_c260, &[Sample(4), Sample(5)]),
                Answer(0x0097_c070, &[Sample(6), Sample(7), Sample(8)]),
                Answer(0x0097_c240, &[Sample(9)]),
                Answer(0x0097_ade0, &[Sample(10), Sample(11)]),
                Answer(0x0097_adc0, &[Sample(12)]),
                Answer(0x0097_bc60, &[Sample(13)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_c3a0, operations::combatactions_construct_4(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0097_b0b0, &[Sample(2)]),
                Answer(0x0097_c260, &[Sample(4), Sample(5)]),
                Answer(0x0097_c070, &[Sample(6), Sample(7), Sample(8)]),
                Answer(0x0097_c240, &[Sample(9)]),
                Answer(0x0097_ade0, &[Sample(10), Sample(11)]),
                Answer(0x0097_adc0, &[Sample(12)]),
                Answer(0x0097_bc60, &[Sample(13)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_c560, operations::combatactions_construct_5(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0097_b620, &[Sample(2)]),
                Answer(0x0097_c260, &[Sample(4)]),
                Answer(0x0097_c070, &[Sample(5), Sample(6), Sample(7)]),
                Answer(0x0097_c240, &[Sample(8)]),
                Answer(0x0097_ade0, &[Sample(9), Sample(10)]),
                Answer(0x0097_adc0, &[Sample(11)]),
                Answer(0x0097_bc60, &[Sample(12)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0098_1660,
        operations::combat_controller_clear_move_mode(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xcc),
            Answer(0x0098_15f0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_3380, operations::combatcovermap_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x17),
                Answer(0x0098_36d0, &[Sample(1)]),
                Answer(0x0063_3c90, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_3670, operations::ni_t_map_base_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0098_37b0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00983820() {
    Diff::new(entry!(
        0x0098_3820,
        operations::ni_t_map_base_destruct_3(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0043_8af0, &[Sample(2)]),
            Answer(0x0098_3880, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_ed30, operations::combatgroup_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0098_fab0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_eff0, operations::combatgroup_construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0098_fbe0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_f2a0, operations::combatgroup_construct_3(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0098_fd10, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_ff80, operations::combatgroupstrategy_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0098_ffb0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_ffe0, operations::combatgroupstrategy_construct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0098_ffb0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_0010, operations::combatgroupstrategy_construct_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0098_ffb0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_0040, operations::combatgroupstrategy_construct_4(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0098_ffb0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_1080, operations::combat_timer_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Set32(Global(0x0108_d9b0), Sample(2)),
                Answer(0x0099_3960, &[Sample(1)]),
                Answer(0x0043_5de0, &[Sample(3)]),
                Answer(0x0090_6f60, &[Sample(4), Sample(5)]),
                Answer(0x0063_3c90, &[Sample(7)]),
                Answer(0x0099_11c0, &[Sample(8)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_3820, operations::combatmanager_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x0099_3990, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_3960, operations::ni_t_array_construct(Ptr, u16, u16) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0099_3cf0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_3b60, operations::combatmanager_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0043_8af0, &[Sample(2)]),
                Answer(0x0099_3bc0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_59f0, operations::combatplanner_construct(Ptr, u32, u32, u32) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 0x10),
                Region(0, 0x3c),
                Set32(Global(0x011d_ea0c), At(4)),
                Answer(0x004d_61b0, &[Sample(7)]),
                Answer(0x0099_5aa0, &[Sample(11)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_0370, operations::combatstate_clear(Ptr, u32)))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe8),
                Answer(0x009a_03d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009a_03a0,
        operations::combatstate_clear_2(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xec),
            Answer(0x009a_0470, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_0650,
        operations::combatstate_update_p_combat_location(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x190),
            Answer(0x009a_0680, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_009a3430() {
    Diff::new(entry!(0x009a_3430, operations::bs_simple_array_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x009a_39f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_35c0, operations::bs_simple_array_construct_2(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x009a_3bc0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_4290, operations::ni_t_map_base_construct_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x009a_43b0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_2cb0, operations::explosion_initialize(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x0062_99a0, &[Sample(2)]),
                Answer(0x009b_2e60, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_7870, operations::hitdata_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Answer(0x009b_7940, &[Sample(1)]),
                Answer(0x0043_8660, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009c_8a90,
        operations::vats_quit_vats_playback_ov2(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x48),
            Answer(0x009c_8950, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009e_9950, operations::detailedactorpathhandler_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x009e_9b20, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009e_a7c0,
        operations::virtual_actor_path_handler_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x009e_b040, &[Sample(2)]),
            Answer(0x009d_fed0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009f_09b0,
        operations::escort_actor_package_data_destruct(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x0047_0470, &[Sample(2)]),
            Answer(0x0046_ffb0, &[Sample(3)]),
            Answer(0x0067_d970, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_10c0, operations::flee_package_destruct(Ptr)))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0047_0470, &[Sample(2)]),
                Answer(0x0046_ffb0, &[Sample(3)]),
                Answer(0x0067_08b0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_3a70,
        operations::sand_box_actor_package_data_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Answer(0x009f_4060, &[Sample(2)]),
            Answer(0x0084_54f0, &[Sample(3)]),
            Answer(0x009f_61e0, &[Sample(4)]),
            Answer(0x0067_d970, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009f_41c0,
        operations::sandboxpackage_update_should_pick_new_procedure(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x35),
            Answer(0x009f_4060, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_8ae0, operations::spectatorpackage_construct(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Answer(0x009f_90f0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_8c70,
        operations::spectatorpackage_update_move_count(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0xc),
            Answer(0x0042_f5a0, &[Sample(4)]),
            Answer(0x009f_8f60, &[Sample(6)]),
            Answer(0x009f_8fa0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_00815340() {
    Diff::new(entry!(
        0x0081_5340,
        operations::playercharacter_start_aim(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0081_5360, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_8490,
        operations::detection_task_data_handle_end_message(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x011d_ea3c), Sample(2)),
            Answer(0x0096_4260, &[Sample(3)]),
            Answer(0x0045_38c0, &[Sample(4), Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_9430,
        operations::ai_task_manager_destructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x008c_a350, &[Sample(1)]),
            Answer(0x008c_91d0, &[Sample(2)]),
            Answer(0x008c_9080, &[Sample(3)]),
            Answer(0x008c_8a00, &[Sample(4)]),
            Answer(0x008c_8b50, &[Sample(5)]),
            Answer(0x008c_8890, &[Sample(6)]),
            Answer(0x008c_8430, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_a770,
        operations::message_pool_release_node(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 4),
            Answer(0x0048_3710, &[Sample(3)]),
            Answer(0x008c_a8d0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_5590, operations::construct(u32) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x008d_55b0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_5660, operations::invoke(u32, u32)))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x008d_56c0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_5680, operations::invoke_2(u32, u32)))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x008d_56f0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_56a0, operations::invoke_3(u32, u32)))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x008d_5720, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x008d_7e40, operations::low_process_get_current_action_complete(Ptr) -> bool),
    )
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x008d_7e60, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_7e80, operations::low_process_is_a_follower(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x008d_7e60, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_7ec0, operations::low_process_get_is_aggressor(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x008d_7e60, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_7f20,
        operations::low_process_set_combat_delay_timer(Ptr, f32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x008d_7f40, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_7f60, operations::low_process_check_combat_delay_timer(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x008d_7f80, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_7fc0, operations::low_process_is_target_activated(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x008d_7e60, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_8000, operations::low_process_is_package_done_once(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x008d_7e60, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_8060, operations::low_process_get_locked_location(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x008d_7e60, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_008d80a0() {
    Diff::new(entry!(0x008d_80a0, operations::low_process_get_alert(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x008d_7e60, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x008d_80e0, operations::dialogue_package_get_target_of_conversation(Ptr) -> Ptr),
    )
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xb8)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008e_7c00, operations::highprocess_test_argument(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x008d_7e60, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0090_59c0,
        operations::bst_free_list_actor_pathing_message_deallocate(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 4),
            Answer(0x0090_5ae0, &[Sample(3)]),
            Answer(0x006e_cc70, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0091_5d00, operations::middle_high_process_get_want_weapon_drawn(Ptr) -> u8),
    )
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x135)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_7770,
        operations::middle_high_process_process_accompany_one_hour(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Set32(Global(0x0108_4838), Sample(2)),
            Answer(0x0091_d3c0, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0091_85e0, operations::middlehighprocess_get_u32(u32) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x98)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_4400, operations::playercharacter_test_argument(Ptr) -> bool))
        .family(&AI)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0062_1270, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_4460, operations::playercharacter_query_in_order(i32, i32) -> i32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0047_6c00, &[Sample(2)]),
                Answer(0x0094_4480, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_a0a0, operations::playercharacter_get_u8(Ptr) -> u8))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x199)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_c460, operations::actor_value_owner_query_actor_value_owner_base(Ptr, u32) -> f32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x0094_c3d0, &[Sample(2)])]], true).run().assert_same();
    Diff::new(entry!(0x0095_0ad0, operations::playercharacter_query_in_order_2(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0052_4d10, &[Sample(1)]),
                Answer(0x0095_0b00, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_2720, operations::playercharacter_query(Ptr) -> u8))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0095_26b0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_f6a0, operations::playercharacter_query_2(Ptr) -> Ptr))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0096_1280, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_a950, operations::invoke_4(Ptr)))
        .family(&AI)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0096_a930, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_9e60,
        operations::combat_action_get_debug_text(Ptr, u32, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x0097_9e20, &[Sample(4)]),
            Answer(0x0040_6d30, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_0097bc80() {
    Diff::new(
        entry!(0x0097_bc80, operations::combat_action_move_check_identical(Ptr, u32, u32) -> bool),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0097_bd20, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_bca0,
        operations::combat_action_move_execute(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0097_bed0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_f200, operations::call_member_offset(Ptr)))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0097_f220, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0098_0250,
        operations::combatcontroller_invoke_in_order(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0098_0110, &[Sample(1)]),
            Answer(0x0098_01b0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_0790,
        operations::combatcontroller_release(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xa0),
            Answer(0x0098_07b0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_1970, operations::combat_controller_is_switching_weapons(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0098_0400, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0098_2310,
        operations::combatcontroller_invoke_in_order_2(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x009d_ace0, &[Sample(2)]),
            Answer(0x0097_f390, &[Sample(3)]),
            Answer(0x0097_f3f0, &[Sample(4)]),
            Answer(0x0097_d9d0, &[Sample(5)]),
            Answer(0x0097_ff60, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_3970, operations::combat_dialogue_manager_start_dialogue(Ptr, u32, u32, u32, u8) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Answer(0x0040_30b0, &[Sample(5)]), Answer(0x0097_ae90, &[Sample(6)]), Answer(0x0098_39b0, &[Sample(7)])]], false).run().assert_same();
    Diff::new(entry!(0x0098_65b0, operations::combat_group_is_target(Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0098_65d0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_65d0, operations::combat_target_query(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Answer(0x0098_6610, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_65f0, operations::combat_member_query(Ptr, Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Answer(0x0098_6670, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_6a80, operations::combat_group_is_member(Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0098_65f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_1150, operations::ni_pointer_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0099_1310, &[Sample(1)]),
                Answer(0x0045_cec0, &[Sample(2)]),
                Answer(0x0099_1130, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0099_26c0,
        operations::combatmanager_invoke(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0099_2a50, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_26e0,
        operations::combatmanager_invoke_2(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0099_2b00, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_2700,
        operations::combatmanager_invoke_3(Ptr, u32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x0099_29e0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_009928a0() {
    Diff::new(entry!(0x0099_28a0, operations::combatmanager_test_argument(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0099_28c0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_28e0, operations::combatmanager_test_argument_2(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0099_28c0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_2900, operations::combatmanager_test_argument_3(Ptr) -> bool))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0099_28c0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_50a0, operations::query(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Answer(0x0099_4a90, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_6de0, operations::combat_procedure_get_attacker(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x0097_ae90, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_6e00, operations::combat_procedure_get_target(Ptr) -> u32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x0040_30b0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0099_6e20,
        operations::combat_procedure_set_move_mode(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 8),
            Answer(0x0098_1570, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_6e40,
        operations::combat_procedure_clear_move_mode(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 8),
            Answer(0x0098_1660, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_6e60,
        operations::combat_procedure_set_look_at_target(Ptr, Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 8),
            Answer(0x0098_1690, &[Sample(4)]),
            Answer(0x0098_16d0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_6ea0,
        operations::combat_procedure_clear_look_at_target(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 8),
            Answer(0x0098_1690, &[Sample(2)]),
            Answer(0x0098_1720, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_7bf0,
        operations::combatstate_call_member_cover_search_info(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0099_75c0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_7c10,
        operations::combatstate_call_member_secondary_cover_search_info(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x0099_75c0, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_a2a0,
        operations::combatstate_call_member_fill_bytes(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Answer(0x0040_3d30, &[Sample(1)]),
            Answer(0x0084_54f0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_40c0, operations::combat_target_data_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x009a_42f0, &[Sample(1)]),
                Answer(0x0063_3c90, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_a470, operations::query_2(Ptr) -> Ptr))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x009a_a4b0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_e4a0, operations::explosion_query_offset(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x009a_e4d0, &[Sample(2)]),
                Answer(0x004b_4e50, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_009b2e00() {
    Diff::new(entry!(0x009b_2e00, operations::explosion_invoke(Ptr, i32)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x009b_2e90, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_4d90, operations::hit_data_constructor(Ptr) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x009b_4dc0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_78e0, operations::hitdata_destruct(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0043_8690, &[Sample(1)]),
                Answer(0x009b_7970, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009c_d410,
        operations::combatprocedureattackmelee_invoke(Ptr)
    ))
    .with_paths(
        &[&[Arguments(&[Sample(0)]), Answer(0x009c_f660, &[Sample(1)])]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009c_e190,
        operations::combatprocedureattackmelee_invoke_set_move_mode(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x0101_7718), Sample(3)),
            Answer(0x009c_f660, &[Sample(1)]),
            Answer(0x0099_6e20, &[Sample(2)]),
            Answer(0x008d_7f40, &[Sample(4)]),
            Answer(0x009c_e1d0, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009c_fbd0, operations::combatprocedureattackmelee_test_movement_restrictions(Ptr, u16) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x009c_dde0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x009c_fc60, operations::stop_moving(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Answer(0x0099_6de0, &[Sample(1)]),
                Answer(0x008b_3a50, &[Sample(2)]),
                Answer(0x008b_3ab0, &[Sample(3)]),
                Answer(0x009c_fc90, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_09a0, operations::shutdown(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x0099_6de0, &[Sample(1)]),
                Answer(0x0099_6ea0, &[Sample(2)]),
                Answer(0x009d_0a10, &[Sample(4)]),
                Answer(0x009d_1c30, &[Sample(5)]),
                Answer(0x009d_09f0, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_2570, operations::shutdown_2(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Answer(0x0097_ae90, &[Sample(2)]),
                Answer(0x008b_3ab0, &[Sample(3)]),
                Answer(0x0099_6e40, &[Sample(4)]),
                Answer(0x0099_6ea0, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_3970, operations::detailedactorpathhandler_get_offset(Ptr) -> f32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x564)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009e_9dc0,
        operations::player_mover_set_move_mode_preference(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x009e_a360, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009e_9de0,
        operations::player_mover_clear_move_mode(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x009e_a3b0, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009e_e040, operations::dialogue_package_get_actor_started_conversation(Ptr) -> Ptr)).family(&AI).with_paths(&[&[Arguments(&[At(0)]), Region(0,0xb4)]], false).run().assert_same();
    Diff::new(entry!(0x009e_f510, operations::dialoguepackage_get_actor_head_track(Ptr) -> u8))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xbd)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_45e0, operations::sandboxpackage_get_offset(Ptr) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x26)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_4600, operations::sandboxpackage_get_bool(Ptr) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x26)]], false)
        .run()
        .assert_same();
}

#[test]
fn queries_from_009f4620() {
    Diff::new(entry!(0x009f_4620, operations::sandboxpackage_get_bool_2(Ptr) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x26)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_54b0, operations::sandboxpackage_get_bool_3(Ptr) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x26)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_5690, operations::sandboxpackage_get_bool_4(Ptr) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x26)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_8aa0, operations::spectatorpackage_query(Ptr) -> Ptr))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x009f_8ac0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_008ca7c0() {
    Diff::new(entry!(0x008c_a7c0, operations::message_pool_allocate(Ptr, Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Zero, Sample(2)]),
                    Answer(0x008c_a940, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1), Sample(2)]),
                    Region(1, 4),
                    Answer(0x008c_a940, &[Bits(0x80)]),
                    Answer(0x008c_a9e0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_1740, operations::bs_player_distance_check_controller_create_clone(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x00aa_13e0, &[Zero]), Answer(0x008d_17d0, &[Sample(4)])], &[Arguments(&[Sample(0), Sample(1)]), Answer(0x00aa_13e0, &[Bits(1)]), Answer(0x008d_15d0, &[Sample(3)]), Answer(0x008d_17d0, &[Sample(4)])]], false).goes_by_address(&[0x00a6_cfe0, 0x00a6_d220]).run().assert_same();
    Diff::new(entry!(
        0x0090_5dc0,
        operations::lip_task_cancel(Ptr, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x3c),
                Answer(0x00c3_cb70, &[Sample(3)]),
                Answer(0x0090_60f0, &[Sample(6)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(5), Sample(2)]),
                Answer(0x00c3_cb70, &[Sample(3)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_4b40,
        operations::middle_high_process_clear_reservation(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Zero]),
                Set32(Global(0x011c_3f2c), Sample(1)),
                Answer(0x0042_26e0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1ac),
                Set32(Global(0x011c_3f2c), Sample(1)),
                Set32(Member(0, 0x40), Bits(1)),
                Set32(Member(0, 0x1a8), Zero),
                Set32(Member(0, 0x140), Bits(1)),
                Set32(Global(0x011d_df38), Sample(7)),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0056_8150, &[Sample(5)]),
                Answer(0x0042_ce10, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x144),
                Set32(Global(0x011c_3f2c), Sample(1)),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x140), Bits(1)),
                Set32(Global(0x011d_df38), Sample(7)),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0042_ce10, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x144),
                Set32(Global(0x011c_3f2c), Sample(1)),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x140), Zero),
                Answer(0x0042_26e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x145),
                Set32(Global(0x011c_3f2c), Sample(1)),
                Set32(Member(0, 0x40), Zero),
                Set32(Member(0, 0x140), Bits(0x8000_0000)),
                Set32(Global(0x011d_df38), Sample(7)),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x0042_ce10, &[Zero]),
                Answer(0x0056_8150, &[Sample(10)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0091_e9f0, operations::middle_high_process_set_current_ammo(Ptr, u32) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x11c),
                Set32(Member(0, 0x118), Bits(1)),
                Answer(0x0044_59e0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x11c),
                Set32(Member(0, 0x118), Zero),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_fe80,
        operations::middle_high_process_set_animation(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c4),
                Set32(Member(0, 0x1c0), Bits(1)),
                Answer(0x0040_3d30, &[Sample(3)]),
                Answer(0x0086_8330, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1c4),
                Set32(Member(0, 0x1c0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1c4),
                Set32(Member(0, 0x1c0), Bits(1)),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0092_2af0, operations::middle_high_process_get_weapon_bone(Ptr, u32) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[At(0), Zero]), Region(0, 0x130)],
            &[
                Arguments(&[Bits(0x3430_0000), Bits(0x8000_0000)]),
                Answer(0x004a_b230, &[Sample(3)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0092_2b20, operations::middle_high_process_get_right_weapon_bone(Ptr, u32) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[At(0), Zero]), Region(0, 0x130)],
            &[Arguments(&[Bits(0x3430_0000), Bits(0x8000_0000)])],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_be30,
        operations::player_character_request_position_player(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1f0),
                Set32(Member(0, 0x1ec), Bits(1)),
                Set32(Global(0x011d_ea10), Sample(5)),
                Answer(0x0040_1030, &[Sample(4)]),
                Answer(0x0045_1530, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1f0),
                Set32(Member(0, 0x1ec), Zero),
                Set32(Global(0x011d_ea10), Sample(5)),
                Answer(0x0045_1530, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1f0),
                Set32(Member(0, 0x1ec), Bits(1)),
                Set32(Global(0x011d_ea10), Sample(5)),
                Answer(0x005b_5e40, &[Sample(3)]),
                Answer(0x0040_1030, &[Sample(4)]),
                Answer(0x0045_1530, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x1f0),
                Set32(Member(0, 0x1ec), Bits(1)),
                Set32(Global(0x011d_ea10), Sample(5)),
                Answer(0x0040_1030, &[Sample(4)]),
                Answer(0x0045_1530, &[Bits(1)]),
                Answer(0x0093_bea0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_e770,
        operations::playercharacter_update_game_timer(Ptr, i32, bool)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(2), Zero]),
                Region(0, 0xe1c),
                Set32(Global(0x011d_ea3c), Sample(11)),
                Set8(Global(0x011f_21d0), Sample(16)),
                Answer(0x0093_e840, &[Sample(3)]),
                Answer(0x004e_af60, &[Sample(4), Sample(6)]),
                Answer(0x0095_0a60, &[Bits(1), Sample(7)]),
                Answer(0x0088_b030, &[Sample(8)]),
                Answer(0x004a_4040, &[Zero]),
                Answer(0x0095_f530, &[Sample(12)]),
                Answer(0x009c_8950, &[Sample(13)]),
                Answer(0x009c_6ba0, &[Sample(14)]),
                Answer(0x009c_6c30, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(2), Zero]),
                Region(0, 0xe1c),
                Set32(Global(0x011d_ea3c), Sample(11)),
                Set8(Global(0x011f_21d0), Sample(16)),
                Answer(0x0093_e840, &[Sample(3)]),
                Answer(0x004e_af60, &[Sample(4)]),
                Answer(0x0095_0a60, &[Zero]),
                Answer(0x004a_4040, &[Zero]),
                Answer(0x0095_f530, &[Sample(12)]),
                Answer(0x009c_8950, &[Sample(13)]),
                Answer(0x009c_6ba0, &[Sample(14)]),
                Answer(0x009c_6c30, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x8000_0002), Zero]),
                Region(0, 0xe1c),
                Answer(0x0093_e840, &[Sample(3)]),
                Answer(0x004e_af60, &[Sample(4)]),
                Answer(0x0095_0a60, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(2), Bits(0x80)]),
                Region(0, 0xe1c),
                Set32(Global(0x011d_ea3c), Sample(11)),
                Set8(Global(0x011f_21d0), Sample(16)),
                Answer(0x0093_e840, &[Sample(3)]),
                Answer(0x004e_af60, &[Sample(4)]),
                Answer(0x0095_0a60, &[Zero]),
                Answer(0x0095_f530, &[Sample(12)]),
                Answer(0x009c_8950, &[Sample(13)]),
                Answer(0x009c_6ba0, &[Sample(14)]),
                Answer(0x009c_6c30, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), Bits(2), Zero]),
                Region(0, 0xe1c),
                Answer(0x0093_e840, &[Sample(3)]),
                Answer(0x004e_af60, &[Sample(4)]),
                Answer(0x0095_0a60, &[Zero]),
                Answer(0x004a_4040, &[Bits(0x80)]),
            ],
        ],
        true,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
    .run()
    .assert_same();
    Diff::new(entry!(0x0094_c680, operations::player_character_add_spell(Ptr, Ptr) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x008c_32f0, &[Bits(1)]),
                    Answer(0x0094_c6c0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x008c_32f0, &[Zero]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_c7a0, operations::playercharacter_remove_spell(Ptr, Ptr) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x008c_3400, &[Bits(1)]),
                    Answer(0x0094_c8c0, &[Zero]),
                    Answer(0x0094_c8e0, &[Sample(4)]),
                ],
                &[Arguments(&[Sample(0), Zero]), Answer(0x008c_3400, &[Zero])],
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x008c_3400, &[Bits(1)]),
                    Answer(0x0094_c8c0, &[Zero]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_08b0, operations::playercharacter_damage_equipment(Ptr, u32, f32, u8) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Answer(0x0095_26b0, &[Bits(1)])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Answer(0x0095_26b0, &[Zero]), Answer(0x0089_1360, &[Sample(5)])]], true).goes_by_address(&[0x00a6_cfe0, 0x00a6_d220]).run().assert_same();
    Diff::new(entry!(0x0095_0be0, operations::player_character_get_current_3d(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[Zero]),
                    Answer(0x0052_4d10, &[Bits(1)]),
                    Answer(0x0043_fcd0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x698),
                    Answer(0x0052_4d10, &[Zero]),
                ],
            ],
            false,
        )
        .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0095_8fc0,
        operations::playercharacter_update_list_clear(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x75e),
                Set32(Global(0x011d_e45c), Sample(7)),
                Set32(Global(0x011e_0784), Sample(9)),
                Set32(Global(0x011e_078c), Sample(10)),
                Answer(0x008d_3330, &[Sample(2)]),
                Answer(0x0095_90d0, &[Sample(3)]),
                Answer(0x005d_14d0, &[Sample(6)]),
                Answer(0x0055_f5b0, &[Bits(1)]),
                Answer(0x0095_00a0, &[Sample(11)]),
                Answer(0x0095_0010, &[Sample(12)]),
                Answer(0x0047_0470, &[Sample(13), Sample(20)]),
                Answer(0x0080_61b0, &[Sample(15)]),
                Answer(0x0085_1d10, &[Sample(18)]),
                Answer(0x0096_1280, &[Sample(19)]),
                Answer(0x0045_34f0, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x75e),
                Set32(Global(0x011d_e45c), Sample(7)),
                Answer(0x008d_3330, &[Sample(2)]),
                Answer(0x0095_90d0, &[Sample(3)]),
                Answer(0x005d_14d0, &[Sample(6)]),
                Answer(0x0055_f5b0, &[Zero]),
                Answer(0x0045_34f0, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1000_0000)]),
                Region(0, 0x75e),
                Set32(Global(0x011d_e45c), Sample(7)),
                Set32(Global(0x011e_0784), Sample(9)),
                Set32(Global(0x011e_078c), Sample(10)),
                Set32(Member(0, 0x690), Zero),
                Answer(0x008d_3330, &[Sample(2)]),
                Answer(0x0095_90d0, &[Sample(3)]),
                Answer(0x005d_14d0, &[Sample(6)]),
                Answer(0x0055_f5b0, &[Bits(1)]),
                Answer(0x0095_00a0, &[Sample(11)]),
                Answer(0x0095_0010, &[Sample(12)]),
                Answer(0x0047_0470, &[Sample(13), Sample(20)]),
                Answer(0x0080_61b0, &[Sample(15)]),
                Answer(0x0085_1d10, &[Sample(18)]),
                Answer(0x0096_1280, &[Sample(19)]),
                Answer(0x0045_34f0, &[Sample(21)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x1000_0000)]),
                Region(0, 0x75e),
                Set32(Global(0x011d_e45c), Sample(7)),
                Set32(Global(0x011e_0784), Sample(9)),
                Set32(Global(0x011e_078c), Sample(10)),
                Set32(Member(0, 0x690), Bits(1)),
                Answer(0x008d_3330, &[Sample(2)]),
                Answer(0x0095_90d0, &[Sample(3)]),
                Answer(0x005d_14d0, &[Sample(6)]),
                Answer(0x0055_f5b0, &[Bits(1)]),
                Answer(0x0095_00a0, &[Sample(11)]),
                Answer(0x0095_0010, &[Sample(12)]),
                Answer(0x0047_0470, &[Sample(13), Sample(20)]),
                Answer(0x0080_61b0, &[Sample(15)]),
                Answer(0x0049_a920, &[Sample(17)]),
                Answer(0x0085_1d10, &[Sample(18)]),
                Answer(0x0096_1280, &[Sample(19)]),
                Answer(0x0045_34f0, &[Sample(21)]),
            ],
        ],
        true,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0095_f530,
        operations::playercharacter_invoke_uc_controls_disabled(Ptr, u8, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x681),
                Answer(0x0095_f590, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x681),
                Answer(0x0095_f590, &[Sample(4)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x00a6_cfe0, 0x00a6_d220])
    .run()
    .assert_same();
}

#[test]
fn conditions_from_0097c490() {
    Diff::new(entry!(0x0097_c490, operations::combat_action_move_and_attack_ranged_can_execute(Ptr, u32, u32, u32) -> bool)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Answer(0x0097_9e90, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Answer(0x0097_9e90, &[Bits(1)]), Answer(0x0097_beb0, &[Sample(5)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0097_d990,
        operations::combatcontroller_invoke_p_combat_state(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc0),
                Answer(0x0097_f390, &[Sample(1)]),
                Answer(0x0099_7c30, &[Sample(3)]),
                Answer(0x0093_1850, &[Zero]),
                Answer(0x0097_d9d0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc0),
                Answer(0x0097_f390, &[Sample(1)]),
                Answer(0x0099_7c30, &[Sample(3)]),
                Answer(0x0093_1850, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0098_0470, operations::combatcontroller_test_p_action_procedure(Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x8c),
                Set32(Member(0, 0x84), Bits(1)),
                Set32(Member(0, 0x88), Zero),
                Answer(0x0097_e310, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x8c),
                Set32(Member(0, 0x84), Zero),
                Set32(Member(0, 0x88), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x88),
                Set32(Member(0, 0x84), Bits(1)),
                Answer(0x0097_e310, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x8c),
                Set32(Member(0, 0x84), Zero),
                Set32(Member(0, 0x88), Bits(1)),
                Answer(0x0097_e310, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x8c),
                Set32(Member(0, 0x84), Zero),
                Set32(Member(0, 0x88), Bits(1)),
                Answer(0x0097_e310, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_1940, operations::combat_plan_contains_action(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xa4),
                    Set32(Member(0, 0xa0), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xa4),
                    Set32(Member(0, 0xa0), Bits(1)),
                    Answer(0x0099_4860, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0098_74b0,
        operations::combat_group_increment_attacker_count(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x4c),
                Answer(0x0098_65d0, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0098_65d0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_74f0,
        operations::combatgroup_update_s_attacker_count(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x4c),
                Answer(0x0098_65d0, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0098_65d0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_9090, operations::combatgroup_initialize(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Zero, Sample(2)]),
                    Set32(Global(0x0108_d540), Sample(4)),
                    Answer(0x0098_65d0, &[Zero]),
                    Answer(0x0043_5de0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1), Sample(2)]),
                    Region(3, 0x54),
                    Region(1, 4),
                    Answer(0x0098_65d0, &[At(3)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0098_91a0, operations::combatgroup_query_c_member_los_count(Ptr, Ptr) -> u8),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0098_65d0, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0x65),
                Answer(0x0098_65d0, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_91d0,
        operations::combatgroup_invoke_p_group_strategy(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x2c),
                Set32(Member(0, 0x28), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x2c),
                Set32(Member(0, 0x28), Bits(1)),
                Answer(0x0097_ae90, &[Sample(4)]),
                Answer(0x0096_11e0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x2c),
                Set32(Member(0, 0x28), Bits(1)),
                Answer(0x0097_ae90, &[Sample(4)]),
                Answer(0x0096_11e0, &[Bits(1)]),
                Answer(0x0098_a310, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x2c),
                Set32(Member(0, 0x28), Bits(1)),
                Answer(0x0097_ae90, &[Sample(4)]),
                Answer(0x0096_11e0, &[Bits(1)]),
                Answer(0x0098_a310, &[Bits(1)]),
                Answer(0x0098_a360, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_a310, operations::combatgroup_query_i_group_strategy_assignment(Ptr, Ptr) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Answer(0x0098_65f0, &[Zero])], &[Arguments(&[Sample(0), Sample(1)]), Region(2,8), Answer(0x0098_65f0, &[At(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0098_a360,
        operations::combatgroup_update_i_group_strategy_assignment(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Region(3, 8),
                Answer(0x0098_65f0, &[At(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0098_65f0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_c6e0,
        operations::combatgroup_update_offset(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0xa),
                Answer(0x0098_c590, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0098_c590, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_c710,
        operations::combat_group_failed_to_investigate_search_door(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0xb),
                Answer(0x0098_c590, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0098_c590, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_c750,
        operations::combatgroup_update_offset_2(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0xb),
                Answer(0x0098_c590, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0098_c590, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_c780,
        operations::combat_group_unreserve_search_door(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 0xb),
                Answer(0x0098_c590, &[At(2)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0098_c590, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_de00, operations::combatgroup_query_p_cluster(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0098_65f0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Region(2, 0x14),
                    Answer(0x0098_65f0, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00990540() {
    Diff::new(
        entry!(0x0099_0540, operations::combatgroupstrategy_query_data_min_detection(Ptr) -> i32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x7fff_ffff)),
                Answer(0x0099_05a0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0099_0570, operations::combatgroupstrategy_compute_min_max_target_detection(Ptr) -> i32)).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x14), Set32(Member(0,0x10),Bits(0x8000_0000)), Answer(0x0099_05a0, &[Sample(2)])], &[Arguments(&[At(0)]), Region(0,0x14), Set32(Member(0,0x10),Zero)]], false).run().assert_same();
    Diff::new(entry!(0x0099_08b0, operations::combat_group_strategy_flank_can_execute(Ptr, Ptr, Ptr) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Zero)], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Bits(0x4000_0000)), Answer(0x0099_0890, &[Zero])], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Bits(0x4000_0000)), Set32(Global(0x0101_8f5c),Sample(5)), Answer(0x0099_0890, &[Bits(0x4000_0000)]), Answer(0x0098_a470, &[Zero])], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Bits(0x4000_0000)), Set32(Global(0x0101_8f5c),Sample(5)), Answer(0x0099_0890, &[Bits(0x4000_0000)]), Answer(0x0098_a470, &[Bits(1)]), Answer(0x0099_0570, &[Zero])], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Bits(0x4000_0000)), Set32(Global(0x0101_8f5c),Sample(5)), Answer(0x0099_0890, &[Bits(0x4000_0000)]), Answer(0x0098_a470, &[Bits(1)]), Answer(0x0099_0570, &[Bits(1)]), Answer(0x0099_04c0, &[Sample(8)])]], true).run().assert_same();
    Diff::new(entry!(0x0099_0c40, operations::combat_group_strategy_ambush_can_execute(Ptr, Ptr, Ptr) -> bool)).family(&LEAVES).with_paths(&[&[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Zero)], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Bits(0x4000_0000)), Set32(Global(0x0103_4294),Sample(4)), Answer(0x0098_a470, &[Zero])], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Bits(0x4000_0000)), Set32(Global(0x0103_4294),Sample(4)), Answer(0x0098_a470, &[Bits(1)]), Answer(0x0099_0570, &[Zero])], &[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,8), Set32(Member(2,4),Bits(0x4000_0000)), Set32(Global(0x0103_4294),Sample(4)), Answer(0x0098_a470, &[Bits(1)]), Answer(0x0099_0570, &[Bits(1)]), Answer(0x0099_04c0, &[Sample(7)])]], true).run().assert_same();
    Diff::new(entry!(0x0099_0ff0, operations::destruct()))
        .goes_by_address(&[0x0097_aa40])
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x011f_1958), Bits(1)),
                    Answer(0x0097_aa40, &[Sample(0)]),
                    Answer(0x0098_4a90, &[Sample(1)]),
                    Answer(0x0099_00b0, &[Sample(2)]),
                    Answer(0x0098_3940, &[Sample(3)]),
                    Answer(0x0099_1050, &[Sample(5)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011f_1958), Zero),
                    Answer(0x0097_aa40, &[Sample(0)]),
                    Answer(0x0098_4a90, &[Sample(1)]),
                    Answer(0x0099_00b0, &[Sample(2)]),
                    Answer(0x0098_3940, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0099_7ba0,
        operations::combatstate_invoke_clear_cover_location(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Zero, Zero])],
            &[Arguments(&[Sample(0), Bits(1), Sample(2)])],
            &[
                Arguments(&[Sample(0), Zero, Bits(1)]),
                Answer(0x009a_03d0, &[Sample(3)]),
                Answer(0x0099_7bf0, &[Sample(4)]),
                Answer(0x009a_0470, &[Sample(5)]),
                Answer(0x0099_7c10, &[Sample(6)]),
                Answer(0x009a_0680, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_a650,
        operations::combatstate_invoke_argument(Ptr, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Answer(0x0097_f220, &[Sample(3)]),
            ],
            &[Arguments(&[Sample(0), Sample(1), Bits(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_a780,
        operations::combat_state_pre_activate_reference(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Zero]),
                Region(2, 4),
                Set32(Member(2, 0), Bits(1)),
                Answer(0x0097_cfc0, &[At(2)]),
                Answer(0x0099_a420, &[Sample(6)]),
            ],
            &[
                Arguments(&[Zero, Zero]),
                Answer(0x0097_cfc0, &[Zero]),
                Answer(0x0099_a420, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(2, 4),
                Region(0, 0x1c8),
                Set32(Member(2, 0), Bits(1)),
                Answer(0x0097_cfc0, &[At(2)]),
                Answer(0x0098_1380, &[Sample(5)]),
                Answer(0x0099_a420, &[Sample(6)]),
            ],
        ],
        false,
    )
    .goes_by_address(&[0x0099_a420])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_aa10,
        operations::combatstate_invoke_controller_group(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(0xf)]),
                Region(0, 0x1c8),
                Set32(Member(0, 0x18c), Bits(1)),
                Answer(0x004f_b070, &[Sample(4)]),
                Answer(0x0098_bd70, &[Sample(5)]),
                Answer(0x0082_5c00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0xb)]),
                Region(0, 0x190),
                Set32(Member(0, 0x18c), Bits(1)),
                Answer(0x0082_5c00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0xb)]),
                Region(0, 0x190),
                Set32(Member(0, 0x18c), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x190),
                Set32(Member(0, 0x18c), Bits(0x8000_0000)),
                Answer(0x0082_5c00, &[Zero]),
                Answer(0x009a_0680, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x009a_0b00, operations::combat_state_get_location_target_distance(Ptr) -> f32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc8),
                Region(2, 0x20),
                Set32(Member(0, 0xc4), At(2)),
                Answer(0x009a_0a80, &[Bits(1)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x009a_0a80, &[Zero]),
                Answer(0x009a_0b30, &[Sample(4)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_a250, operations::state_matches_kind_and_value(Ptr, u32, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x009a_a280, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009b_0cf0,
        operations::explosion_invoke_in_order(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Bits(1)]),
                Answer(0x00a2_9680, &[Sample(3), Sample(5)]),
                Answer(0x009b_0d30, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009b_5120,
        operations::hit_data_initialize_hit_data_ov2(Ptr, u32, u32, u32, u32, u32)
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
                    Bits(1),
                ]),
                Answer(0x009b_5650, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4), Zero]),
                Answer(0x009b_5170, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009b_b7f0,
        operations::muzzleflash_call_member_projectile_light(Ptr)
    ))
    .family(&AI)
    .family(&LEAVES)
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
                Answer(0x004f_d3a0, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x004f_d3a0, &[Bits(1), Sample(4)]),
                Answer(0x0050_d810, &[Sample(5)]),
                Answer(0x0066_b0d0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009b_b850,
        operations::muzzleflash_call_member_shadow_scene_node(Ptr)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x0045_0b80, &[Sample(2)]),
                Answer(0x00b5_eed0, &[Sample(3)]),
                Answer(0x0066_b0d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009c_a5f0, operations::combat_procedure_activate_object_construct(Ptr, Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1), Sample(2)]), Region(0,0x19), Answer(0x009c_a680, &[Sample(3)]), Answer(0x0056_4db0, &[Sample(8)])], &[Arguments(&[At(0), Zero, Sample(2)]), Region(0,0x19), Answer(0x009c_a680, &[Sample(3)])]], false).run().assert_same();
}

#[test]
fn conditions_from_009cab00() {
    Diff::new(entry!(
        0x009c_ab00,
        operations::combat_procedure_activate_object_clear_reference_pointers(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x009c_aac0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009c_ce70, operations::start_attack(Ptr, u32, u32)))
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(0xff), Sample(2)])],
                &[
                    Arguments(&[At(0), Bits(0x8000_00ff), Sample(2)]),
                    Region(0, 0x20),
                    Answer(0x0082_5c00, &[Bits(2)]),
                    Answer(0x0099_6de0, &[Sample(4)]),
                    Answer(0x0089_35f0, &[Bits(1)]),
                    Answer(0x009c_f6d0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), Bits(0x8000_00ff), Sample(2)]),
                    Answer(0x0082_5c00, &[Bits(2)]),
                    Answer(0x0099_6de0, &[Sample(4)]),
                    Answer(0x0089_35f0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009c_d3d0,
        operations::combatprocedureattackmelee_invoke_word_at_14(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[Sample(0)]), Answer(0x0082_5c00, &[Zero])],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0082_5c00, &[Bits(2)]),
                Answer(0x008d_7f80, &[Zero]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0082_5c00, &[Bits(2)]),
                Answer(0x008d_7f80, &[Bits(1)]),
                Answer(0x009c_f6d0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009c_f660,
        operations::combatprocedureattackmelee_update_empty_hook(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x009c_fc00, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x009c_fc00, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(4)),
                Answer(0x009c_fd70, &[Zero]),
                Answer(0x0048_3710, &[Sample(5)]),
                Answer(0x009c_fc00, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(4)),
                Answer(0x009c_fd70, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0), Bits(4)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0048_3710, &[Sample(5)]),
                Answer(0x009c_fc00, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009c_fc00,
        operations::combatprocedureattackmelee_invoke_get_attacker(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0099_6de0, &[Sample(1)]),
                Answer(0x008b_3bd0, &[Zero]),
                Answer(0x009c_fc40, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x0099_6de0, &[Sample(1)]),
                Answer(0x008b_3bd0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_3b00, operations::scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x009d_3b30, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x009d_3b30, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_60f0, operations::scalar_deleting_destructor_2(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x009d_6120, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x009d_6120, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_6b70, operations::scalar_deleting_destructor_3(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x009d_6ba0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x009d_6ba0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_9a20, operations::bs_simple_array_actor_avoidance_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x009e_9980, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x009e_9980, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x009e_f530,
        operations::dialoguepackage_invoke_talking_actor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                Set32(Member(0, 0x94), Bits(1)),
                Answer(0x0093_4250, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x98),
                Set32(Member(0, 0x94), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009f_2a70,
        operations::actor_package_data_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Answer(0x0042_26e0, &[Zero]),
                Answer(0x009f_2b30, &[Sample(4)]),
                Answer(0x006f_2290, &[Sample(5)]),
                Answer(0x005e_04f0, &[Sample(10)]),
                Answer(0x0067_d970, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x011c_3f2c), Sample(2)),
                Answer(0x0042_26e0, &[Bits(1)]),
                Answer(0x006f_2290, &[Sample(5)]),
                Answer(0x005e_04f0, &[Sample(10)]),
                Answer(0x0067_d970, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009f_8d00,
        operations::spectatorpackage_update_array_free_buffer(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x009f_8f60, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x009f_8f60, &[Sample(4)]),
                Answer(0x006a_8500, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00902640() {
    Diff::new(entry!(
        0x0090_2640,
        operations::highprocess_invoke_slot(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 4),
            Slot(0, 0x7f8, &[Sample(3)]),
            Answer(0x0090_26a0, &[Sample(4)]),
            Answer(0x0090_2680, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_2bd0,
        operations::high_process_process_guard_warn(Ptr, u32, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0xc),
                Region(0, 4),
                Slot(0, 0x128, &[Bits(1)]),
                Answer(0x0056_7790, &[Sample(5)]),
                Answer(0x0061_a2d0, &[Sample(6)]),
                Answer(0x0090_2c60, &[Sample(7)]),
                Answer(0x0090_2680, &[Sample(8)]),
                Slot(0, 0x2a4, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0xc),
                Region(0, 4),
                Slot(0, 0x128, &[Zero]),
                Answer(0x0061_a2d0, &[Sample(6)]),
                Answer(0x0090_2c60, &[Sample(7)]),
                Answer(0x0090_2680, &[Sample(8)]),
                Slot(0, 0x2a4, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_5d20, operations::lip_task_finish(Ptr)))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Region(1, 0x6c),
                    Region(2, 4),
                    Set32(Member(0, 0x30), At(1)),
                    Set32(Member(1, 0x68), At(2)),
                    Set32(Member(0, 0x34), Bits(1)),
                    Slot(2, 0x380, &[Sample(4)]),
                    Slot(2, 0x370, &[Sample(5)]),
                    Answer(0x0090_60f0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Region(1, 0x6c),
                    Set32(Member(0, 0x30), At(1)),
                    Set32(Member(1, 0x68), Zero),
                    Answer(0x0090_60f0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x3c),
                    Region(1, 0x6c),
                    Region(2, 4),
                    Set32(Member(0, 0x30), At(1)),
                    Set32(Member(1, 0x68), At(2)),
                    Set32(Member(0, 0x34), Zero),
                    Slot(2, 0x380, &[Sample(4)]),
                    Slot(2, 0x370, &[Sample(5)]),
                    Slot(2, 0x374, &[Sample(6)]),
                    Answer(0x0090_60f0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0091_3fb0,
        operations::middlehighprocess_invoke_slot(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 4),
            Slot(1, 0xc, &[Sample(2)]),
            Answer(0x0091_3a20, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_5400,
        operations::middle_high_process_setup_new_package(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x22c),
            Answer(0x0048_3710, &[Sample(1)]),
            Slot(0, 0x4e4, &[Sample(4)]),
            Slot(0, 0x118, &[Sample(5)]),
            Slot(0, 0x4ec, &[Sample(6)]),
            Answer(0x0090_ac20, &[Sample(7)]),
            Slot(0, 0x5a8, &[Sample(8)]),
            Slot(0, 0x12c, &[Sample(9)]),
            Slot(0, 0x330, &[Sample(10)]),
            Answer(0x0091_4b40, &[Sample(11)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_5d60,
        operations::middle_high_process_set_weapon_drawn(Ptr, u32, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x4000_0000), Bits(0x40)]),
                Region(0, 0x136),
                Set8(Member(0, 0x135), Zero),
                Set32(Global(0x011d_ea3c), Bits(0x4000_0000)),
                Answer(0x0088_4f80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x4000_0000), Bits(0x40)]),
                Region(0, 0x136),
                Set8(Member(0, 0x135), Bits(0x40)),
                Set32(Global(0x011d_ea3c), Bits(0x4000_0000)),
                Answer(0x0088_4f80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(0x40)]),
                Region(0, 0x136),
                Set8(Member(0, 0x135), Bits(0x60)),
                Answer(0x0088_4f80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(0, 0x136),
                Region(1, 4),
                Set8(Member(0, 0x135), Bits(0x60)),
                Set32(Global(0x011d_ea3c), Bits(0x3431_0000)),
                Slot(1, 0x1e4, &[Sample(4)]),
                Slot(1, 0x1e8, &[Sample(5)]),
                Slot(0, 0x1cc, &[Sample(6)]),
                Answer(0x0088_4f80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(0, 0x136),
                Region(1, 4),
                Set8(Member(0, 0x135), Bits(0x60)),
                Set32(Global(0x011d_ea3c), Bits(0x3c31_0000)),
                Slot(1, 0x1e4, &[Sample(4)]),
                Slot(1, 0x1e8, &[Sample(5)]),
                Slot(0, 0x1cc, &[Sample(6)]),
                Answer(0x0088_4f80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000), Bits(0x20)]),
                Region(0, 0x136),
                Set8(Member(0, 0x135), Bits(0x60)),
                Set32(Global(0x011d_ea3c), Bits(0x3c31_0000)),
                Set32(Member(0, 0x114), Zero),
                Answer(0x0088_4f80, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x20)]),
                Region(0, 0x136),
                Region(8, 0xc),
                Region(1, 4),
                Set8(Member(0, 0x135), Bits(0x60)),
                Set32(Global(0x011d_ea3c), Bits(0x3c31_0000)),
                Set32(Member(0, 0x114), At(8)),
                Answer(0x004b_da70, &[Sample(9)]),
                Slot(1, 0x3ec, &[Sample(11)]),
                Answer(0x0088_4f80, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_ea40,
        operations::middle_high_process_set_target(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x278, &[Sample(4)]),
                Answer(0x0040_3550, &[Sample(5)]),
                Answer(0x0056_4db0, &[Sample(7)]),
                Slot(0, 0x22c, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x294, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Bits(1)),
                Answer(0x0091_4b40, &[Sample(3)]),
                Slot(0, 0x278, &[Sample(4)]),
                Answer(0x0040_3550, &[Sample(5)]),
                Slot(0, 0x294, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Bits(1)),
                Answer(0x0056_4db0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(2)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Bits(1)),
                Answer(0x0091_4b40, &[Sample(3)]),
                Slot(0, 0x278, &[Sample(4)]),
                Answer(0x0040_3550, &[Sample(5)]),
                Answer(0x0056_4db0, &[Sample(7)]),
                Slot(0, 0x22c, &[Bits(1)]),
                Answer(0x0067_8d00, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Bits(0xffff_fffc)]),
                Region(0, 0x1ac),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x278, &[Sample(4)]),
                Answer(0x0040_3550, &[Sample(5)]),
                Answer(0x0056_4db0, &[Sample(7)]),
                Slot(0, 0x22c, &[Bits(1)]),
                Answer(0x0067_8d00, &[Bits(1)]),
                Answer(0x0056_82c0, &[Sample(10)]),
                Answer(0x0056_8150, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_eb20,
        operations::middle_high_process_reset_target(Ptr)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x27c, &[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 0x34),
                Set32(Member(1, 0x30), Zero),
                Slot(0, 0x27c, &[At(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x44),
                Region(1, 0x34),
                Region(4, 0xc),
                Set32(Member(1, 0x30), Bits(0x4000_0000)),
                Set32(Member(4, 8), Zero),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x27c, &[At(1)]),
                Answer(0x0068_0020, &[Bits(1), At(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 0x34),
                Set32(Member(1, 0x30), Bits(0x4000_0000)),
                Slot(0, 0x27c, &[At(1)]),
                Answer(0x0068_0020, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 0x34),
                Region(4, 0xc),
                Set32(Member(1, 0x30), Bits(0x4000_0000)),
                Set32(Member(4, 8), Bits(0x20)),
                Slot(0, 0x27c, &[At(1)]),
                Answer(0x0068_0020, &[Bits(0x8000_0000), At(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x44),
                Region(1, 0x34),
                Region(4, 0xc),
                Set32(Member(1, 0x30), Bits(0x4000_0000)),
                Set32(Member(4, 8), Zero),
                Set32(Member(0, 0x40), Bits(1)),
                Slot(0, 0x27c, &[At(1)]),
                Answer(0x0068_0020, &[Bits(0x8000_0000), At(4)]),
                Slot(0, 0x12c, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0092_1250, operations::middle_high_process_reload_dynamic_idle_on_1st_person(Ptr, u32) -> bool)).family(&AI).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x145), Set32(Global(0x011d_ea3c),Zero), Set32(Global(0x011c_b6a0),Sample(8)), Answer(0x004e_af60, &[Zero]), Slot(0,0x4c0, &[Sample(7), Sample(10)]), Answer(0x0060_0950, &[Zero])], &[Arguments(&[Bits(0x3430_0000), Zero]), Set32(Global(0x011d_ea3c),Bits(1)), Answer(0x004e_af60, &[Zero])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x145), Set32(Global(0x011d_ea3c),Bits(1)), Set32(Global(0x011c_b6a0),Sample(8)), Answer(0x004e_af60, &[Bits(0x80)]), Answer(0x005c_4210, &[Sample(4), Sample(14)]), Slot(0,0x4c0, &[Sample(7), Sample(10)]), Answer(0x0060_0950, &[Zero])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x145), Set32(Global(0x011d_ea3c),Bits(1)), Set32(Global(0x011c_b6a0),Sample(8)), Answer(0x004e_af60, &[Bits(0x80)]), Answer(0x005c_4210, &[Sample(4), Sample(14)]), Slot(0,0x4c0, &[Sample(7), Sample(10)]), Answer(0x0060_0950, &[Bits(1)]), Answer(0x0095_0a60, &[Zero])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x145), Set32(Global(0x011d_ea3c),Bits(1)), Set32(Global(0x011c_b6a0),Sample(8)), Answer(0x004e_af60, &[Bits(0x80)]), Answer(0x005c_4210, &[Sample(4), Sample(14)]), Slot(0,0x4c0, &[Sample(7), Sample(10)]), Answer(0x0060_0950, &[Bits(1)]), Answer(0x0095_0a60, &[Bits(1)]), Answer(0x005f_f160, &[Sample(12)]), Answer(0x0049_8030, &[Sample(13)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0092_4100,
        operations::middle_high_process_remove_and_attach_items(Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)]), Answer(0x00ec_43fb, &[Zero])],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x11c),
                Region(9, 0xc),
                Set32(Member(0, 0x114), At(9)),
                Set32(Member(0, 0x118), Zero),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000), Sample(18)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_8520, &[Bits(1)]),
                Answer(0x008b_0b00, &[Sample(5)]),
                Answer(0x004c_8c10, &[Sample(6)]),
                Slot(0, 0x160, &[Sample(7)]),
                Answer(0x0057_1b50, &[Sample(8)]),
                Answer(0x0057_1760, &[Sample(11)]),
                Answer(0x0048_3710, &[Sample(12), Sample(17)]),
                Answer(0x0045_34f0, &[Sample(16)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000), Sample(1)]),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_8520, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x11c),
                Set32(Member(0, 0x114), Zero),
                Set32(Member(0, 0x118), Zero),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000), Sample(18)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_8520, &[Bits(2)]),
                Answer(0x008b_0b00, &[Sample(5)]),
                Answer(0x004c_8c10, &[Sample(6)]),
                Slot(0, 0x160, &[Sample(7)]),
                Answer(0x0057_1b50, &[Sample(8)]),
                Answer(0x0048_3710, &[Sample(12), Sample(17)]),
                Answer(0x0045_34f0, &[Sample(16)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x11c),
                Region(13, 0xc),
                Set32(Member(0, 0x114), Zero),
                Set32(Member(0, 0x118), At(13)),
                Answer(0x00ec_43fb, &[Bits(0x8000_0000), Sample(18)]),
                Answer(0x005d_43c0, &[Sample(3)]),
                Answer(0x0041_8520, &[Bits(2)]),
                Answer(0x008b_0b00, &[Sample(5)]),
                Answer(0x004c_8c10, &[Sample(6)]),
                Slot(0, 0x160, &[Sample(7)]),
                Answer(0x0057_1b50, &[Sample(8)]),
                Answer(0x0048_3710, &[Sample(12), Sample(17)]),
                Answer(0x0045_34f0, &[Sample(15), Sample(16)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_a5f0,
        operations::playercharacter_update_b_ai_controlled_to_pos(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x799),
            Answer(0x0093_a740, &[Sample(3)]),
            Slot(0, 0x258, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_a6f0,
        operations::playercharacter_update_b_ai_controlled_from_pos(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x79a),
            Answer(0x0093_a740, &[Sample(3)]),
            Slot(0, 0x258, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0095_0030,
        operations::player_character_update_player_3d(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(1, 4),
                Set32(Member(0, 0x68), At(1)),
                Slot(1, 0x474, &[Zero]),
                Answer(0x0070_4ad0, &[Zero]),
                Slot(1, 0x464, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(1, 4),
                Set32(Member(0, 0x68), At(1)),
                Slot(1, 0x474, &[Bits(1)]),
                Slot(1, 0x464, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(1, 4),
                Set32(Member(0, 0x68), At(1)),
                Slot(1, 0x474, &[Zero]),
                Answer(0x0070_4ad0, &[Bits(1)]),
                Answer(0x0048_3710, &[Sample(4)]),
                Slot(1, 0x464, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_2d10,
        operations::combatcovermap_destruct(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x0096_11e0, &[Bits(1)]),
                Answer(0x008c_7aa0, &[Bits(1)]),
                Answer(0x0045_37b0, &[Sample(6)]),
                Answer(0x0087_ac60, &[Sample(7)]),
                Answer(0x0045_cec0, &[Sample(8)]),
                Answer(0x0098_3700, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
                Answer(0x0045_cec0, &[Sample(8)]),
                Answer(0x0098_3700, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0045_cec0, &[Sample(8)]),
                Answer(0x0098_3700, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(4, 4),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Answer(0x0096_11e0, &[Bits(0x8000_0000), At(4)]),
                Answer(0x008c_7aa0, &[Zero]),
                Slot(4, 0xe8, &[Sample(5)]),
                Answer(0x0045_cec0, &[Sample(8)]),
                Answer(0x0098_3700, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0098_fa00,
        operations::update_offset(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x10),
                Set32(Member(0, 4), Zero),
                Slot(0, 4, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Slot(0, 0xc, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Slot(0, 4, &[Sample(7)]),
                Answer(0x0098_f960, &[Sample(8)]),
                Answer(0x006a_8500, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009b_5050,
        operations::hit_data_initialize_hit_data(Ptr, Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[
                Arguments(&[Bits(0x8000_0000), At(1)]),
                Region(1, 0x10),
                Set32(Member(1, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x10),
                Region(0, 0x58),
                Region(2, 4),
                Region(8, 0x6c),
                Region(9, 4),
                Set32(Member(1, 0xc), At(2)),
                Set32(Global(0x011d_ea3c), At(8)),
                Set32(Member(8, 0x68), At(9)),
                Answer(0x0066_de30, &[Bits(1)]),
                Slot(2, 0x100, &[Bits(1)]),
                Slot(9, 0x148, &[Sample(10)]),
                Answer(0x009b_5170, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x10),
                Region(0, 0x58),
                Region(2, 4),
                Region(8, 0x6c),
                Region(9, 4),
                Set32(Member(1, 0xc), At(2)),
                Set32(Global(0x011d_ea3c), At(8)),
                Set32(Member(8, 0x68), At(9)),
                Answer(0x0066_de30, &[Zero]),
                Slot(2, 0x100, &[Bits(1)]),
                Slot(9, 0x148, &[Sample(10)]),
                Answer(0x009b_5170, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x10),
                Region(0, 0x58),
                Region(2, 4),
                Region(8, 0x6c),
                Region(9, 4),
                Set32(Member(1, 0xc), At(2)),
                Set32(Global(0x011d_ea3c), At(8)),
                Set32(Member(8, 0x68), At(9)),
                Answer(0x0066_de30, &[Zero]),
                Slot(2, 0x100, &[Zero]),
                Slot(9, 0x148, &[Sample(10)]),
                Answer(0x009b_5170, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_009badc0() {
    Diff::new(entry!(0x009b_adc0, operations::muzzle_flash_destruct(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 4),
                    Region(0, 0x10),
                    Set32(Global(0x011c_3b3c), Sample(4)),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x009b_aee0, &[At(1)]),
                    Answer(0x0048_cee0, &[Bits(1)]),
                    Slot(1, 0x14, &[Sample(3)]),
                    Answer(0x0045_a5e0, &[Sample(5)]),
                    Answer(0x0096_11e0, &[Bits(1)]),
                    Answer(0x008c_7aa0, &[Bits(1)]),
                    Answer(0x0045_37b0, &[Sample(11)]),
                    Answer(0x0087_ac60, &[Sample(12)]),
                    Answer(0x0066_b0d0, &[Sample(13)]),
                    Answer(0x009b_b850, &[Sample(14)]),
                    Answer(0x0045_cec0, &[Sample(15), Sample(16)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x009b_aee0, &[Bits(0x3431_0000)]),
                    Answer(0x0048_cee0, &[Zero]),
                    Answer(0x0096_11e0, &[Bits(1)]),
                    Answer(0x008c_7aa0, &[Bits(1)]),
                    Answer(0x0045_37b0, &[Sample(11)]),
                    Answer(0x0087_ac60, &[Sample(12)]),
                    Answer(0x0066_b0d0, &[Sample(13)]),
                    Answer(0x009b_b850, &[Sample(14)]),
                    Answer(0x0045_cec0, &[Sample(15), Sample(16)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x009b_aee0, &[Bits(0x3431_0000)]),
                    Answer(0x0048_cee0, &[Zero]),
                    Answer(0x0066_b0d0, &[Sample(13)]),
                    Answer(0x009b_b850, &[Sample(14)]),
                    Answer(0x0045_cec0, &[Sample(15), Sample(16)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(0x8000_0000)),
                    Answer(0x009b_aee0, &[Bits(0x3431_0000)]),
                    Answer(0x0048_cee0, &[Zero]),
                    Answer(0x0096_11e0, &[Zero]),
                    Answer(0x0066_b0d0, &[Sample(13)]),
                    Answer(0x009b_b850, &[Sample(14)]),
                    Answer(0x0045_cec0, &[Sample(15), Sample(16)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Region(9, 4),
                    Set32(Member(0, 0xc), Bits(0x8000_0000)),
                    Answer(0x009b_aee0, &[Bits(0x3431_0000)]),
                    Answer(0x0048_cee0, &[Zero]),
                    Answer(0x0096_11e0, &[Bits(0x8000_0000), At(9)]),
                    Answer(0x008c_7aa0, &[Zero]),
                    Slot(9, 0xe8, &[Sample(10)]),
                    Answer(0x0066_b0d0, &[Sample(13)]),
                    Answer(0x009b_b850, &[Sample(14)]),
                    Answer(0x0045_cec0, &[Sample(15), Sample(16)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_ced0, operations::handle_attack(Ptr)))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0082_5c00, &[Bits(1)])],
                &[
                    Arguments(&[Zero]),
                    Region(2, 4),
                    Answer(0x0082_5c00, &[Zero]),
                    Answer(0x0099_6de0, &[At(2)]),
                    Answer(0x0099_6e00, &[Sample(3)]),
                    Slot(2, 0x1e4, &[Sample(4)]),
                    Answer(0x0043_01b0, &[Sample(5)]),
                    Answer(0x005f_2540, &[Zero]),
                    Answer(0x009c_f6d0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 4),
                    Region(0, 8),
                    Answer(0x0082_5c00, &[Zero]),
                    Answer(0x0099_6de0, &[At(2)]),
                    Answer(0x0099_6e00, &[Sample(3)]),
                    Slot(2, 0x1e4, &[Sample(4), Sample(8)]),
                    Answer(0x0043_01b0, &[Sample(5)]),
                    Answer(0x005f_2540, &[Bits(0x80)]),
                    Answer(0x0070_f490, &[Bits(3)]),
                    Answer(0x009c_f6d0, &[Sample(10)]),
                    Answer(0x009c_c510, &[Sample(11)]),
                    Answer(0x0070_31c0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 4),
                    Region(0, 8),
                    Answer(0x0082_5c00, &[Zero]),
                    Answer(0x0099_6de0, &[At(2)]),
                    Answer(0x0099_6e00, &[Sample(3)]),
                    Slot(2, 0x1e4, &[Sample(4), Sample(8)]),
                    Answer(0x0043_01b0, &[Sample(5)]),
                    Answer(0x005f_2540, &[Bits(0x80)]),
                    Answer(0x0070_f490, &[Bits(0x8000_0003)]),
                    Answer(0x0070_31c0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 4),
                    Region(0, 8),
                    Answer(0x0082_5c00, &[Zero]),
                    Answer(0x0099_6de0, &[At(2)]),
                    Answer(0x0099_6e00, &[Sample(3)]),
                    Slot(2, 0x1e4, &[Sample(4), Sample(8)]),
                    Answer(0x0043_01b0, &[Sample(5)]),
                    Answer(0x005f_2540, &[Bits(0x80)]),
                    Answer(0x0070_f490, &[Bits(0x8000_0003)]),
                    Answer(0x0070_31c0, &[Bits(1)]),
                    Answer(0x0051_f5f0, &[Sample(14)]),
                    Answer(0x005f_25d0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(2, 4),
                    Region(0, 8),
                    Answer(0x0082_5c00, &[Zero]),
                    Answer(0x0099_6de0, &[At(2)]),
                    Answer(0x0099_6e00, &[Sample(3)]),
                    Slot(2, 0x1e4, &[Sample(4), Sample(8)]),
                    Answer(0x0043_01b0, &[Sample(5)]),
                    Answer(0x005f_2540, &[Bits(0x80)]),
                    Answer(0x0070_f490, &[Bits(0x8000_0003)]),
                    Answer(0x0070_31c0, &[Bits(1)]),
                    Answer(0x0051_f5f0, &[Sample(14), Sample(16)]),
                    Answer(0x005f_25d0, &[Bits(1)]),
                    Answer(0x0089_35f0, &[Sample(17)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_1bc0,
        operations::combatprocedureattackranged_invoke_controller_actor(Ptr, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 8),
            Region(3, 0x6c),
            Region(4, 4),
            Set32(Member(3, 0x68), At(4)),
            Answer(0x0097_ae90, &[At(3)]),
            Slot(4, 0x6e0, &[Sample(5)]),
            Slot(4, 0x434, &[Sample(6)]),
            Answer(0x0091_0b10, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_1c30, operations::stop_firing(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(2, 0x6c),
                Region(3, 4),
                Set32(Member(2, 0x68), At(3)),
                Answer(0x0097_ae90, &[At(2)]),
                Slot(3, 0x6e0, &[Sample(4)]),
                Slot(3, 0x434, &[Sample(5)]),
                Answer(0x0091_0b10, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_0b70,
        operations::escort_actor_package_data_handle_deleted_reference(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x100, &[Bits(1)]),
                Answer(0x009f_0a60, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Slot(1, 0x100, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x009f_1140, operations::flee_package_find_teleport_door(Ptr, u32, u32) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 0x81),
                Set8(Member(0, 0x80), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 0xa4),
                Set8(Member(0, 0x80), Bits(0x80)),
                Set32(Global(0x011f_2f1c), Sample(4)),
                Set32(Global(0x011f_2f10), Sample(12)),
                Answer(0x0056_53d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Zero, Zero]),
                Region(0, 0x81),
                Set8(Member(0, 0x80), Bits(0x80)),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(0x8000_0000)]),
                Region(0, 0xa4),
                Region(1, 4),
                Set8(Member(0, 0x80), Bits(0x80)),
                Set32(Global(0x011f_2f1c), Sample(4)),
                Set32(Global(0x0104_fabc), Sample(6)),
                Set32(Global(0x011c_3f2c), Sample(10)),
                Set32(Global(0x011f_2f10), Sample(12)),
                Answer(0x0056_53d0, &[Bits(0x80)]),
                Slot(1, 0x1f4, &[Sample(7), Sample(8)]),
                Answer(0x008d_6f30, &[Sample(9)]),
                Answer(0x0046_f280, &[Sample(11)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_2ba0, operations::patrol_actor_package_data_init(Ptr, u32, u32) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1), Sample(2)]),
                    Region(0, 0x38),
                    Region(1, 4),
                    Answer(0x0067_5920, &[Sample(5)]),
                    Answer(0x009f_2da0, &[Bits(1)]),
                    Answer(0x004f_1540, &[Bits(1)]),
                    Slot(1, 0x1f4, &[Sample(12)]),
                    Answer(0x009f_31c0, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x3431_0000), Sample(2)]),
                    Region(0, 0x38),
                    Answer(0x0067_5920, &[Sample(5)]),
                    Answer(0x009f_2da0, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x3431_0000), Sample(2)]),
                    Region(0, 0x38),
                    Answer(0x0067_5920, &[Sample(5)]),
                    Answer(0x009f_2da0, &[Bits(0x80)]),
                    Answer(0x004f_1540, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_7410,
        operations::spectator_package_destruct(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xb4),
                Set32(Member(0, 0xb0), Bits(1)),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0066_b0d0, &[Sample(6)]),
                Answer(0x0045_cec0, &[Sample(7)]),
                Answer(0x009f_8b10, &[Sample(8)]),
                Answer(0x0067_08b0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xb4),
                Set32(Member(0, 0xb0), Zero),
                Answer(0x0045_cec0, &[Sample(7)]),
                Answer(0x009f_8b10, &[Sample(8)]),
                Answer(0x0067_08b0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xb4),
                Region(4, 4),
                Set32(Member(0, 0xb0), Bits(0x8000_0000)),
                Answer(0x0096_11e0, &[Bits(0x8000_0000), At(4)]),
                Slot(4, 0xe8, &[Sample(5)]),
                Answer(0x0066_b0d0, &[Sample(6)]),
                Answer(0x0045_cec0, &[Sample(7)]),
                Answer(0x009f_8b10, &[Sample(8)]),
                Answer(0x0067_08b0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}
