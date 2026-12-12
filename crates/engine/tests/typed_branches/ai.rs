use super::*;
use engine_typed::ai::{methods, AI};

#[test]
fn queries_from_006286d0() {
    Diff::new(entry!(0x0062_86d0, methods::low_process_get_number_of_items_activated(Ptr) -> i32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x5c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x006c_fc20, methods::bs_scrap_array_combat_plan_node_reallocate(Ptr, u32, u32) -> u32)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x14), Set32(Global(0x010a_2720),Sample(3)), Answer(0x00aa_54a0, &[Sample(5)]), Answer(0x0040_1460, &[Sample(7)]), Answer(0x00aa_5610, &[Sample(8)])]], false).run().assert_same();
    Diff::new(
        entry!(0x006f_2870, methods::bs_scrap_array_combat_plan_node_allocate(Ptr, u32) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x14),
            Set32(Global(0x010a_2720), Sample(2)),
            Answer(0x00aa_54a0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_d670, methods::query_step(Ptr) -> u32))
        .with_paths(
            &[&[Arguments(&[Sample(0)]), Answer(0x0087_f9f0, &[Sample(1)])]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d6d0, methods::get_step(Ptr) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d790, methods::get_step_2(Ptr) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d7b0, methods::get_step_3(Ptr) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d880, methods::object_get(Ptr) -> f32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[Sample(0)])]], true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_48d0,
        methods::creature_invoke_in_order(Ptr, u32, f32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x008d_4a80, &[Sample(3)]),
            Answer(0x0088_0700, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_4930, methods::creature_query_owner_call(Ptr, u32, f32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Answer(0x008d_4a80, &[Sample(4)]),
                Answer(0x0088_0ad0, &[Sample(5)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_4990,
        methods::creature_invoke_in_order_2(Ptr, u32, f32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x008d_4a80, &[Sample(4)]),
            Answer(0x0088_0e00, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_49f0,
        methods::creature_invoke_in_order_3(Ptr, u32, f32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x008d_4a80, &[Sample(4)]),
            Answer(0x0088_1130, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_4a50,
        methods::creature_invoke_in_order_4(Ptr, u32, f32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x008d_4a80, &[Sample(3)]),
            Answer(0x0088_1360, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_51f0, methods::character_progression_q_ready_to_level_up(Ptr) -> u8))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 1),
                Set32(Member(0, 0), At(1)),
                Set8(Member(1, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_5510, methods::invoke_save_data(u32, u32)))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Set32(Global(0x011d_ea3c), Sample(2)),
                Answer(0x0048_4ce0, &[Sample(4), Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_5550,
        methods::tes_form_load_game_data_old(u32, u32, u32)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 4),
            Set32(Global(0x011d_ea3c), Sample(3)),
            Answer(0x0048_4d00, &[Sample(5), Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_008d6f10() {
    Diff::new(entry!(0x008d_6f10, methods::invoke_mask(Ptr, u32)))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0043_b370, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_7de0,
        methods::low_process_set_current_action_complete(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Zero]),
            Answer(0x008d_7e00, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_7ea0,
        methods::low_process_set_follower(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Zero]),
            Answer(0x008d_7e00, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_7fe0,
        methods::low_process_set_target_activated(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Zero]),
            Answer(0x008d_7e00, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8020,
        methods::low_process_set_package_done_once(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Zero]),
            Answer(0x008d_7e00, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8080,
        methods::low_process_set_locked_location(Ptr, u8)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Zero]),
            Answer(0x008d_7e00, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_80c0, methods::low_process_set_alert(Ptr, u8)))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Zero]),
                Answer(0x008d_7e00, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_8240, methods::middle_high_process_is_current_weapon_grenade_or_mine(Ptr) -> u8)).family(&AI).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x127), Set8(Member(0,0x124),Zero), Set8(Member(0,0x125),Zero), Set8(Member(0,0x126),Zero)]], false).run().assert_same();
    Diff::new(entry!(0x008d_8460, methods::middle_high_process_get_run_once_package_instance_data(Ptr) -> Ptr)).family(&AI).family(&LEAVES).with_paths(&[&[Arguments(&[At(0)]), Region(0,0xec)]], false).run().assert_same();
    Diff::new(
        entry!(0x008d_87c0, methods::middle_high_process_get_3d_update_flag(Ptr, u32) -> bool),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x18d),
            Set8(Member(0, 0x18c), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x008d_8a60, methods::middle_high_process_get_weapon_condition_stage(Ptr) -> i32),
    )
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x248)]], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x008d_8c00, methods::middle_high_process_get_lighting_shader_property(Ptr) -> Ptr),
    )
    .family(&AI)
    .family(&LEAVES)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x224)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_8e60, methods::high_process_get_sound_handle(Ptr, Ptr, u32) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x0041_8900, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_95d0, methods::high_process_get_current_process_anim_idle(Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x358)]], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x008d_95f0, methods::high_process_get_current_process_anim_idle_kf(Ptr) -> Ptr),
    )
    .family(&AI)
    .family(&LEAVES)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x360)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x008e_5700, methods::highprocess_get_shape_phantom(Ptr) -> bool))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x438)]], false)
        .run()
        .assert_same();
}

#[test]
fn queries_from_00903600() {
    Diff::new(entry!(0x0090_3600, methods::highprocess_query_offset(Ptr, u32) -> u32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Region(2, 4),
                Answer(0x006d_ad90, &[At(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_3bb0, methods::highprocess_get_package_on_begin(Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x58)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_3bd0, methods::highprocess_get_package_on_begin_2(Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x54)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_3cd0, methods::highprocess_get_package_on_change(Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x78)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_3cf0, methods::highprocess_get_package_on_change_2(Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x74)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_3de0, methods::highprocess_get_package_on_end(Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x60)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_3e00, methods::highprocess_get_package_on_end_2(Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x68)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_3e20, methods::highprocess_get_package_on_end_3(Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x64)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_52c0, methods::highprocess_get_offset(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 8)]], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0090_63b0, methods::lock_free_map_query_lock(u32, u32, u32, u32, u32) -> u8),
    )
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Answer(0x0040_fbf0, &[Sample(5)]),
            Answer(0x0044_9f80, &[Sample(6)]),
            Answer(0x0044_d070, &[Sample(7)]),
            Answer(0x0040_fba0, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0092_9390, methods::middlehighprocess_get(u32, u32) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0092_b440, methods::middlehighprocess_get_offset(u32) -> u32))
        .family(&AI)
        .with_paths(
            &[&[Arguments(&[At(0)]), Region(0, 6), Set8(Member(0, 5), Zero)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0092_b550, methods::middlehighprocess_get_offset_2(u32) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x10)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_e840,
        methods::playercharacter_invoke_global(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0)]),
            Set32(Global(0x011a_c3a8), Sample(1)),
            Answer(0x00aa_4db0, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0094_4480, methods::playercharacter_unsigned_int(Ptr, i32, i32) -> i32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2)]),
                Answer(0x00aa_5230, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_c490, methods::actor_value_owner_query_get_modifier(Ptr, u32) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0094_c3d0, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_0094c4c0() {
    Diff::new(
        entry!(0x0094_c4c0, methods::actor_value_owner_query_get_modifier_2(Ptr, u32) -> f32),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0094_c3d0, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_8ef0, methods::address_of_offset(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x124)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_b940, methods::combatactions_get(Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_be60, methods::combatactions_get_offset(Ptr, u32) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x20)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_e310, methods::combatcontroller_get_step(Ptr) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_ef30, methods::get_offset_3(Ptr) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_f7f0,
        methods::combatcontroller_invoke_p_combat_state(Ptr, u32, f32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0xa0),
            Answer(0x0099_a6b0, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_18b0, methods::combatcontroller_test_p_combat_state(Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xa0),
                Answer(0x0097_ee90, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_2b90, methods::get_offset_4(Ptr) -> u32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set8(Member(0, 2), Zero),
                Set8(Member(0, 3), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_4210, methods::combatdialoguemanager_get_stride(Ptr, u32) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_0890, methods::bs_simple_array_get_offset(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x24)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_0a60, methods::combatgroupstrategy_melee_members(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x34)]], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0099_0c10, methods::combat_group_strategy_fall_back_update(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Answer(0x0098_a410, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0099_0d30, methods::combat_group_strategy_ambush_update(Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0098_a410, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_0ec0, methods::combat_group_strategy_advance_update(Ptr, Ptr) -> bool))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0098_a410, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_28c0, methods::combatmanager_get_step(Ptr, u32) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0xac)]], false)
        .run()
        .assert_same();
}

#[test]
fn queries_from_009931a0() {
    Diff::new(entry!(0x0099_31a0, methods::combatmanager_get_step_2(Ptr) -> u32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x155),
                Set8(Member(0, 0x154), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_4250, methods::get_offset_5(Ptr, u32) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x2c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_4bb0, methods::get_stride(u32, u32) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_57c0, methods::combatplanner_query_offset(Ptr, Ptr) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 8),
                Answer(0x009a_a3b0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_5800, methods::combat_planner_is_goal_node(Ptr, Ptr) -> bool))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0xc),
                Region(2, 0xe0),
                Set32(Member(1, 8), At(2)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_62f0, methods::combatplanner_test_find_index(Ptr, u32) -> bool))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0071_9b20, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_b580, methods::combatstate_get(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x10)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_3830, methods::combatstate_get_2(Ptr, Ptr) -> bool))
        .family(&AI)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 4), Region(1, 4)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_ad60, methods::combatworldstate_get_stride(Ptr, u32) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_fc70, methods::explosion_query_offset(Ptr, u32) -> u32))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x0045_8b50, &[Sample(2)]),
                Answer(0x0062_2570, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_2c90, methods::explosion_get_offset_2(Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[Arguments(&[At(0)]), Region(0, 6), Set8(Member(0, 5), Zero)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_2dd0, methods::explosion_query_offset_2(Ptr, Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x0062_2570, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_2e60, methods::explosion_query_stride(u32, u32) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00c8_5750, &[Sample(2)]),
                Answer(0x005e_0ad0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_7040, methods::hitdata_get_step(Ptr) -> f32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x16c)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_8640, methods::vats_get_step(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x64)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_8660, methods::vats_get_step_2(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x68)]], false)
        .run()
        .assert_same();
}

#[test]
fn queries_from_009c8680() {
    Diff::new(entry!(0x009c_8680, methods::vats_get_step_3(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x74)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_f400, methods::combatprocedureattackmelee_get_offset(u32) -> i8))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xae),
                Set8(Member(0, 0xad), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_1b10, methods::combatprocedureattackranged_get_step(u32) -> f32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x15c)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_1b30, methods::combatprocedureattackranged_get_step_2(u32) -> f32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x54)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_1b50, methods::combatprocedureattackranged_get_step_3(Ptr) -> f32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x58)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_dd30, methods::get_compared_word(Ptr, u32) -> bool))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0xb4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_8ac0, methods::spectatorpackage_get_array_buffer(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 8)]], false)
        .run()
        .assert_same();
}

#[test]
fn slots_from_006bf8f0() {
    Diff::new(entry!(
        0x006b_f8f0,
        methods::bs_simple_array_item_change_remove(Ptr, u32, bool)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1)]),
                Region(0, 0xc),
                Answer(0x006f_3170, &[Sample(3)]),
                Answer(0x0072_ba80, &[Sample(13)]),
                Answer(0x0042_fb60, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0xc),
                Answer(0x0072_ba80, &[Sample(13)]),
                Answer(0x0042_fb60, &[Sample(14)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x40)]),
                Region(0, 0x10),
                Answer(0x006f_3170, &[Bits(1)]),
                Answer(0x0086_9600, &[Sample(4)]),
                Slot(0, 4, &[Sample(5)]),
                Answer(0x0042_fb60, &[Sample(7), Sample(10)]),
                Answer(0x0072_ba80, &[Sample(8)]),
                Answer(0x006a_8500, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_9d70, methods::ai_task_thread_on_startup(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(1, 4),
                Region(8, 4),
                Region(0, 0x78),
                Set32(Global(0x011c_3f2c), Sample(12)),
                Answer(0x00cb_bfc0, &[At(1)]),
                Slot(1, 0xc, &[Sample(2)]),
                Answer(0x00cb_b930, &[Sample(3)]),
                Answer(0x0044_edb0, &[Sample(4), Sample(6), At(8)]),
                Answer(0x0041_fd00, &[Sample(5)]),
                Answer(0x0098_4f60, &[Sample(7)]),
                Slot(8, 4, &[Sample(9)]),
                Answer(0x008c_70c0, &[Sample(11)]),
                Answer(0x0046_2ee0, &[Sample(13)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_9e40,
        methods::ai_task_thread_on_shutdown(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x78),
            Region(1, 4),
            Region(5, 4),
            Answer(0x0044_edb0, &[At(1)]),
            Slot(1, 8, &[Sample(3)]),
            Answer(0x00cb_b990, &[Sample(4)]),
            Answer(0x00cb_bfc0, &[At(5)]),
            Slot(5, 0x10, &[Sample(6)]),
            Answer(0x008c_70c0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_a9f0,
        methods::high_process_end_move_message(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Slot(0, 0x120, &[Sample(2)]),
                Answer(0x008b_3ab0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Slot(0, 0x120, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_ae00,
        methods::high_process_finish_setup_special_idle(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 4),
                Slot(1, 0x1e4, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x354),
                Set32(Member(0, 0x350), Bits(1)),
                Slot(1, 0x1e4, &[Bits(0x8000_0000)]),
                Answer(0x0049_8f80, &[Bits(1)]),
                Slot(0, 0x614, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x434),
                Set32(Member(0, 0x350), Bits(1)),
                Set8(Member(0, 0xe0), Zero),
                Slot(1, 0x1e4, &[Bits(0x8000_0000)]),
                Answer(0x0049_8f80, &[Zero]),
                Answer(0x005f_f160, &[Sample(7)]),
                Answer(0x0049_7f20, &[Sample(8)]),
                Slot(0, 0x454, &[Bits(1)]),
                Slot(0, 0x388, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x434),
                Set32(Member(0, 0x350), Bits(1)),
                Set8(Member(0, 0xe0), Zero),
                Slot(1, 0x1e4, &[Bits(0x8000_0000)]),
                Answer(0x0049_8f80, &[Zero]),
                Answer(0x005f_f160, &[Sample(7)]),
                Answer(0x0049_7f20, &[Sample(8)]),
                Slot(0, 0x454, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x434),
                Set32(Member(0, 0x350), Bits(1)),
                Set8(Member(0, 0xe0), Zero),
                Slot(1, 0x1e4, &[Bits(0x8000_0000)]),
                Answer(0x0049_8f80, &[Zero]),
                Answer(0x005f_f160, &[Sample(7)]),
                Answer(0x0049_7f20, &[Sample(8)]),
                Slot(0, 0x454, &[Bits(0x80)]),
                Slot(0, 0x388, &[Bits(1)]),
                Answer(0x0089_f580, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_d8a0,
        methods::middle_high_process_process_notify(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x8c, &[Sample(3)]),
                Slot(0, 0x288, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Bits(1)),
                Slot(0, 0x288, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_d8e0,
        methods::high_process_process_alert_behavior(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Slot(0, 0x27c, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(1, 4),
                Set32(Member(0, 0x40), Bits(1)),
                Slot(0, 0x27c, &[Bits(0x8000_0000)]),
                Answer(0x008a_5e40, &[Sample(3)]),
                Slot(1, 0x1e4, &[Sample(6)]),
                Slot(0, 0x288, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(1, 4),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x27c, &[Bits(0x8000_0000)]),
                Answer(0x008a_5e40, &[Sample(3)]),
                Slot(0, 0x8c, &[Sample(5)]),
                Slot(1, 0x1e4, &[Sample(6)]),
                Slot(0, 0x288, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(1, 4),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x27c, &[Bits(0x8000_0000)]),
                Answer(0x008a_5e40, &[Sample(3)]),
                Slot(0, 0x8c, &[Sample(5)]),
                Slot(1, 0x1e4, &[Bits(1)]),
                Answer(0x0049_85f0, &[Sample(7)]),
                Slot(0, 0x288, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x44),
                Region(1, 4),
                Set32(Member(0, 0x40), Zero),
                Slot(0, 0x27c, &[Bits(0x8000_0000)]),
                Answer(0x008a_5e40, &[Sample(3)]),
                Slot(0, 0x8c, &[Sample(5)]),
                Slot(1, 0x1e4, &[Bits(1)]),
                Answer(0x0049_85f0, &[Bits(1)]),
                Answer(0x008f_f0b0, &[Sample(8)]),
                Slot(0, 0x288, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008e_56b0,
        methods::highprocess_invoke_ni_pointer_set(Ptr)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x438),
                Region(1, 4),
                Set32(Member(0, 0x434), At(1)),
                Slot(1, 0xa0, &[Sample(2)]),
                Answer(0x0066_b0d0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x438),
                Set32(Member(0, 0x434), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008e_bb50,
        methods::high_process_process_steal(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x005c_e9d0, &[Sample(2)]),
                Answer(0x0049_97b0, &[Zero]),
                Answer(0x0088_4f80, &[Sample(4)]),
                Answer(0x008b_39f0, &[Sample(5)]),
                Slot(0, 0x7c8, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x005c_e9d0, &[Sample(2)]),
                Answer(0x0049_97b0, &[Bits(1)]),
                Answer(0x008b_39f0, &[Sample(5)]),
                Slot(0, 0x7c8, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x005c_e9d0, &[Sample(2), Sample(9)]),
                Answer(0x0049_97b0, &[Sample(3), Sample(7)]),
                Answer(0x0088_4f80, &[Sample(4)]),
                Answer(0x008b_39f0, &[Sample(5)]),
                Slot(0, 0x7c8, &[Bits(1)]),
                Answer(0x008b_3a80, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x005c_e9d0, &[Sample(2), Sample(9)]),
                Answer(0x0049_97b0, &[Sample(3), Bits(1)]),
                Answer(0x0088_4f80, &[Sample(4), Sample(8)]),
                Answer(0x008b_39f0, &[Sample(5)]),
                Slot(0, 0x7c8, &[Bits(1)]),
                Answer(0x008b_3a80, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008e_bbe0,
        methods::highprocess_set_process_target(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Region(2, 4),
                Set32(Member(0, 0x40), At(2)),
                Slot(2, 0x22c, &[Sample(3)]),
                Slot(0, 0x33c, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Set32(Member(0, 0x40), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Region(2, 4),
                Set32(Member(0, 0x40), At(2)),
                Slot(2, 0x22c, &[Bits(1)]),
                Slot(0, 0x7c8, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_1710,
        methods::high_process_set_detection_modifier(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x3c0),
            Slot(0, 0x4a8, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_1740,
        methods::highprocess_invoke_package_type(Ptr, u32)
    ))
    .family(&AI)
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x6c),
                Region(5, 4),
                Set32(Global(0x011d_ea3c), Sample(3)),
                Set32(Member(1, 0x68), At(5)),
                Answer(0x0061_a2d0, &[Bits(1)]),
                Answer(0x0057_bd60, &[Sample(4)]),
                Slot(5, 0x2a4, &[Sample(6)]),
                Slot(1, 0x214, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Set32(Global(0x011d_ea3c), Sample(3)),
                Answer(0x0061_a2d0, &[Zero]),
                Answer(0x0057_bd60, &[Sample(4)]),
                Slot(1, 0x214, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 4),
                Set32(Global(0x011d_ea3c), Sample(3)),
                Answer(0x0061_a2d0, &[Zero]),
                Answer(0x0057_bd60, &[Sample(4)]),
                Slot(1, 0x214, &[Zero]),
                Answer(0x0093_44a0, &[Bits(1)]),
                Answer(0x0041_ca90, &[Bits(6)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x6c),
                Region(5, 4),
                Set32(Global(0x011d_ea3c), Sample(3)),
                Set32(Member(1, 0x68), At(5)),
                Answer(0x0061_a2d0, &[Zero]),
                Answer(0x0057_bd60, &[Sample(4)]),
                Slot(1, 0x214, &[Zero]),
                Answer(0x0093_44a0, &[Zero]),
                Slot(5, 0x1dc, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_1990, methods::high_process_compute_can_respond_to_dialogue_from_npc(Ptr, u32, u32) -> bool)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Slot(0,0x52c, &[Bits(1)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Slot(0,0x52c, &[Zero]), Slot(0,0x30c, &[Sample(4)]), Answer(0x008a_78f0, &[Sample(5)]), Slot(0,0x22c, &[Sample(6)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Slot(0,0x52c, &[Zero]), Slot(0,0x30c, &[Zero]), Answer(0x008a_78f0, &[Zero]), Slot(0,0x22c, &[Bits(1), Sample(7)]), Answer(0x0067_8610, &[Sample(8)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Slot(0,0x52c, &[Zero]), Slot(0,0x30c, &[Zero]), Answer(0x008a_78f0, &[Zero]), Slot(0,0x22c, &[Bits(1), Sample(7)]), Answer(0x0067_8610, &[Bits(1)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0090_5280,
        methods::high_process_set_animation(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Bits(1)]),
                Answer(0x0060_2150, &[Bits(1)]),
                Answer(0x0091_fe80, &[Sample(4)]),
            ],
            &[
                Arguments(&[Zero, Bits(1)]),
                Answer(0x0060_2150, &[Zero]),
                Answer(0x0091_fe80, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Answer(0x0060_2150, &[Bits(0x8000_0000)]),
                Slot(0, 0x3ec, &[Sample(3)]),
                Answer(0x0091_fe80, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_5a10, methods::highprocess_update_array_is_full(Ptr) -> u32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x0043_8b90, &[Bits(1)]),
                    Answer(0x009a_3910, &[Sample(5)]),
                    Answer(0x006e_3d30, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Answer(0x0043_8b90, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                    Answer(0x0043_8b90, &[Bits(0x80)]),
                    Slot(0, 4, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0091_4be0,
        methods::middle_high_process_handle_deleted_reference(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(3, 4),
                Region(0, 4),
                Answer(0x008c_5ec0, &[Sample(2), Sample(5)]),
                Answer(0x008d_0430, &[At(3)]),
                Slot(3, 4, &[Sample(4)]),
                Slot(0, 0x270, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x008c_5ec0, &[Sample(2), Sample(5)]),
                Answer(0x008d_0430, &[Zero]),
                Slot(0, 0x270, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(6, 4),
                Answer(0x008c_5ec0, &[Sample(2), Sample(5)]),
                Answer(0x008d_0430, &[Zero]),
                Slot(0, 0x270, &[At(6)]),
                Slot(6, 4, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_0091ebb0() {
    Diff::new(entry!(
        0x0091_ebb0,
        methods::middle_high_process_set_run_once_package(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 4),
                Slot(0, 0x214, &[Sample(3)]),
                Slot(0, 0x12c, &[Sample(4)]),
                Slot(0, 0x4a0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 4),
                Answer(0x0067_59e0, &[Sample(5)]),
                Answer(0x008c_6080, &[Sample(6)]),
                Slot(0, 0x4a0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0091_ec70, methods::middle_high_process_get_instance_data_that_is_running(Ptr) -> u32)).with_paths(&[&[Arguments(&[At(0)]), Region(0,4), Slot(0,0x20c, &[Bits(1)]), Slot(0,0x270, &[Sample(2)])], &[Arguments(&[At(0)]), Region(0,4), Slot(0,0x20c, &[Zero]), Answer(0x008d_0430, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(0x0091_ecb0, methods::middle_high_process_get_actor_package_that_is_running(Ptr) -> u32)).family(&AI).with_paths(&[&[Arguments(&[At(0)]), Region(0,4), Slot(0,0x20c, &[Bits(1)])], &[Arguments(&[At(0)]), Region(0,4), Slot(0,0x20c, &[Zero])]], false).run().assert_same();
    Diff::new(entry!(
        0x0091_ee70,
        methods::middle_high_process_clear_run_once_package(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0x20c, &[Bits(1)]),
                Answer(0x008c_5ef0, &[Sample(2)]),
                Slot(0, 0x244, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Slot(0, 0x20c, &[Zero]),
                Answer(0x008c_5ef0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_ef10,
        methods::middle_high_process_set_procedure_index_running(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Sample(2)]),
                Slot(0, 0x20c, &[Bits(1)]),
                Slot(0, 0x218, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Sample(2)]),
                Slot(0, 0x20c, &[Zero]),
                Slot(0, 0x238, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Bits(1)]),
                Slot(0, 0x20c, &[Sample(3)]),
                Slot(0, 0x238, &[Sample(5)]),
                Answer(0x0096_11e0, &[Sample(6)]),
                Answer(0x0096_a820, &[Sample(7)]),
                Slot(0, 0x280, &[Sample(8)]),
                Slot(0, 0x284, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0x27c, &[Bits(1)]),
                Slot(0, 0x20c, &[Sample(3)]),
                Slot(0, 0x238, &[Sample(5)]),
                Answer(0x0096_11e0, &[Sample(6)]),
                Answer(0x0096_a820, &[Bits(1)]),
                Slot(0, 0x280, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0092_4080, methods::middlehighprocess_get_slot(Ptr, u32, u8) -> u32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 4),
                    Slot(0, 0x22c, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0x48),
                    Slot(0, 0x22c, &[Bits(1)]),
                    Slot(0, 0x814, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(4)]),
                    Region(0, 0x4c),
                    Slot(0, 0x22c, &[Bits(1)]),
                    Slot(0, 0x814, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0092_9280, methods::middle_high_process_get_face_animation_data(Ptr, u32) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x17c),
                Set32(Member(0, 0x178), Bits(1)),
                Slot(1, 0x1d0, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x17c),
                Set32(Member(0, 0x178), Bits(1)),
                Slot(1, 0x1d0, &[Bits(0x8000_0000)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 0x17c),
                Set32(Member(0, 0x178), Zero),
                Slot(1, 0x1d0, &[Bits(0x8000_0000)]),
                Answer(0x0057_6420, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0092_adb0, methods::middle_high_process_process_patrol_init(Ptr, u32, u32) -> bool)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Slot(0,0x22c, &[Sample(3)]), Answer(0x009f_2ba0, &[Zero]), Slot(0,0x284, &[Sample(5)])], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,4), Slot(0,0x22c, &[Sample(3)]), Answer(0x009f_2ba0, &[Bits(1)]), Slot(0,0x858, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(
        0x0093_ab30,
        methods::playercharacter_invoke_record(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x0052_5430, &[Sample(2)]),
            Answer(0x0066_dca0, &[Sample(3)]),
            Slot(0, 0x33c, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_dd20,
        methods::playercharacter_invoke_mask(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x194),
            Region(2, 4),
            Set32(Member(0, 0x190), At(2)),
            Answer(0x0088_46e0, &[Sample(1)]),
            Slot(2, 0xc, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0094_eaf0,
        methods::playercharacter_update_slot(Ptr, Ptr, bool)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Bits(1)]),
                Region(1, 4),
                Set32(Global(0x011e_07d4), Sample(6)),
                Answer(0x0045_0f90, &[Sample(3)]),
                Answer(0x0094_eb30, &[Sample(4)]),
                Slot(1, 0x9c, &[Sample(5)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Zero]),
                Region(1, 4),
                Set32(Global(0x011e_07d4), Sample(6)),
                Answer(0x0094_eb30, &[Sample(4)]),
                Slot(1, 0x9c, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0095_08f0,
        methods::playercharacter_invoke_slot(Ptr, u32, f32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 4),
            Answer(0x0089_8650, &[Sample(3)]),
            Slot(0, 0x22c, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0095_2f90,
        methods::player_character_remove_player_map_marker(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6f8),
                Region(1, 4),
                Set32(Member(0, 0x6f4), At(1)),
                Slot(1, 0x10, &[Sample(2)]),
                Answer(0x006f_4990, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6f8),
                Set32(Member(0, 0x6f4), Zero),
                Answer(0x006f_4990, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0095_f590,
        methods::player_character_set_controls_disabled(Ptr, u8)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x10)]),
                Region(0, 0x698),
                Set8(Member(0, 0x680), Zero),
                Set8(Member(0, 0x64c), Zero),
                Set32(Member(0, 0x694), Bits(1)),
                Answer(0x0077_1700, &[Sample(4)]),
                Answer(0x0094_ae40, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xff)]),
                Region(0, 0x698),
                Region(11, 4),
                Set8(Member(0, 0x680), Zero),
                Set8(Member(0, 0x64c), Zero),
                Set32(Member(0, 0x694), Bits(1)),
                Set32(Member(0, 0x190), At(11)),
                Answer(0x0077_1700, &[Sample(3)]),
                Answer(0x008a_6840, &[Sample(5)]),
                Answer(0x0094_ae40, &[Sample(8)]),
                Answer(0x0088_46e0, &[Sample(10)]),
                Slot(11, 0xc, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xef)]),
                Region(0, 0x681),
                Region(11, 4),
                Set8(Member(0, 0x680), Zero),
                Set32(Member(0, 0x190), At(11)),
                Answer(0x0077_1700, &[Sample(3)]),
                Answer(0x008a_6840, &[Sample(5)]),
                Answer(0x0088_46e0, &[Sample(10)]),
                Slot(11, 0xc, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0), Bits(0xff)]),
                Region(0, 0x698),
                Region(11, 4),
                Set8(Member(0, 0x680), Zero),
                Set8(Member(0, 0x64c), Zero),
                Set32(Member(0, 0x694), Zero),
                Set32(Global(0x011e_0768), Sample(9)),
                Set32(Member(0, 0x190), At(11)),
                Answer(0x0077_1700, &[Sample(3)]),
                Answer(0x008a_6840, &[Sample(5)]),
                Answer(0x0088_46e0, &[Sample(10)]),
                Slot(11, 0xc, &[Sample(12)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0096_1280, methods::playercharacter_release(Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x644),
                    Region(1, 4),
                    Set32(Member(0, 0x634), At(1)),
                    Set32(Member(0, 0x638), Zero),
                    Answer(0x008d_6f30, &[Bits(1)]),
                    Answer(0x0045_43c0, &[Bits(1)]),
                    Slot(1, 0xa0, &[Sample(4)]),
                    Answer(0x0055_33c0, &[Sample(5), Sample(8)]),
                    Answer(0x0082_aee0, &[Bits(1)]),
                    Answer(0x00c9_c1d0, &[Sample(7)]),
                    Answer(0x0096_3e00, &[Sample(9)]),
                    Answer(0x0066_b0d0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x644),
                    Set32(Member(0, 0x634), Zero),
                    Set32(Member(0, 0x638), Zero),
                    Answer(0x0096_3e00, &[Sample(9)]),
                    Answer(0x0066_b0d0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x644),
                    Region(1, 4),
                    Set32(Member(0, 0x634), At(1)),
                    Set32(Member(0, 0x638), Zero),
                    Answer(0x008d_6f30, &[Zero]),
                    Slot(1, 0xa0, &[Sample(4)]),
                    Answer(0x0082_aee0, &[Bits(1)]),
                    Answer(0x00c9_c1d0, &[Sample(7)]),
                    Answer(0x0096_3e00, &[Sample(9)]),
                    Answer(0x0066_b0d0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x644),
                    Region(1, 4),
                    Set32(Member(0, 0x634), At(1)),
                    Set32(Member(0, 0x638), Zero),
                    Answer(0x008d_6f30, &[Zero]),
                    Slot(1, 0xa0, &[Sample(4)]),
                    Answer(0x0082_aee0, &[Zero]),
                    Answer(0x0096_3e00, &[Sample(9)]),
                    Answer(0x0066_b0d0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x644),
                    Region(1, 4),
                    Region(13, 4),
                    Set32(Member(0, 0x634), At(1)),
                    Set32(Member(0, 0x638), At(13)),
                    Answer(0x008d_6f30, &[Zero]),
                    Slot(1, 0xa0, &[Sample(4)]),
                    Answer(0x0082_aee0, &[Zero]),
                    Answer(0x0096_3e00, &[Sample(9)]),
                    Answer(0x0066_b0d0, &[Sample(10)]),
                    Slot(13, 0xf0, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x644),
                    Region(1, 4),
                    Region(13, 4),
                    Set32(Member(0, 0x634), At(1)),
                    Set32(Member(0, 0x638), At(13)),
                    Answer(0x008d_6f30, &[Zero]),
                    Slot(1, 0xa0, &[Sample(4)]),
                    Answer(0x0082_aee0, &[Zero]),
                    Answer(0x0096_3e00, &[Sample(9)]),
                    Answer(0x0066_b0d0, &[Sample(10)]),
                    Slot(13, 0xf0, &[Bits(1)]),
                    Answer(0x005d_43c0, &[Sample(15)]),
                    Answer(0x005a_c750, &[Sample(16)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0096_2590,
        methods::playercharacter_invoke_function_3(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Zero]),
                Answer(0x0057_0f60, &[Bits(0x8000_0002)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(2, 4),
                Set32(Member(0, 0x68), At(2)),
                Answer(0x0057_0f60, &[Bits(2)]),
                Slot(2, 0x14c, &[Zero]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Set32(Member(0, 0x68), Zero),
                Answer(0x0057_0f60, &[Bits(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(2, 4),
                Region(4, 0xc),
                Set32(Member(0, 0x68), At(2)),
                Answer(0x0057_0f60, &[Bits(2)]),
                Slot(2, 0x14c, &[Bits(0x8000_0000), At(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6c),
                Region(2, 4),
                Region(4, 0xc),
                Set32(Member(0, 0x68), At(2)),
                Set32(Member(4, 8), Bits(1)),
                Answer(0x0057_0f60, &[Bits(2)]),
                Slot(2, 0x14c, &[Bits(0x8000_0000), At(4)]),
                Answer(0x008c_e180, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_0097f930() {
    Diff::new(entry!(
        0x0097_f930,
        methods::combat_controller_add_target(Ptr, Ptr, u32, u32, f32, f32)
    ))
    .with_paths(
        &[
            &[Arguments(&[
                Zero,
                Zero,
                Sample(2),
                Sample(3),
                Sample(4),
                Sample(5),
            ])],
            &[
                Arguments(&[
                    At(0),
                    Bits(0x2000_0000),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                ]),
                Region(0, 0x84),
                Set32(Global(0x011d_ea3c), Bits(1)),
                Set32(Member(0, 0x80), Bits(1)),
                Answer(0x0098_6410, &[Sample(13)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Bits(0x3436_0000),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                ]),
                Region(0, 0xc0),
                Region(6, 4),
                Set32(Global(0x011d_ea3c), At(6)),
                Set32(Member(0, 0x80), Bits(1)),
                Answer(0x0096_7220, &[Sample(8)]),
                Slot(6, 0x3f8, &[Zero]),
                Answer(0x0098_6410, &[Sample(13)]),
            ],
            &[
                Arguments(&[
                    At(0),
                    Bits(0x3436_0000),
                    Sample(2),
                    Sample(3),
                    Sample(4),
                    Sample(5),
                ]),
                Region(0, 0xc0),
                Region(6, 4),
                Set32(Global(0x011d_ea3c), At(6)),
                Set32(Member(0, 0x80), Zero),
                Set32(Global(0x011f_1958), Sample(11)),
                Answer(0x0096_7220, &[Sample(8)]),
                Slot(6, 0x3f8, &[Zero]),
                Answer(0x0099_1f80, &[Sample(12)]),
                Answer(0x0098_6410, &[Sample(13)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_07f0, methods::combatcontroller_get_p_action_procedure(Ptr, u32, u32) -> bool)).family(&AI).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x88), Set32(Member(0,0x84),Zero)], &[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x88), Region(3,4), Set32(Member(0,0x84),At(3)), Slot(3,0x18, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(
        0x009a_3d00,
        methods::update_construct_items(Ptr, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Bits(2)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x006a_8a30, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x6000_0000), Bits(0x4000_0001)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x006a_8a30, &[Sample(7)]),
            ],
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009a_3db0,
        methods::combat_target_data_destruct(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Answer(0x0096_11e0, &[Bits(1)]),
                Answer(0x008c_7aa0, &[Bits(1)]),
                Answer(0x0045_37b0, &[Sample(6)]),
                Answer(0x0087_ac60, &[Sample(7)]),
                Answer(0x0045_cec0, &[Sample(8)]),
                Answer(0x008c_1cb0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x0045_cec0, &[Sample(8)]),
                Answer(0x008c_1cb0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x0096_11e0, &[Zero]),
                Answer(0x0045_cec0, &[Sample(8)]),
                Answer(0x008c_1cb0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(4, 4),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x0096_11e0, &[Bits(0x8000_0000), At(4)]),
                Answer(0x008c_7aa0, &[Zero]),
                Slot(4, 0xe8, &[Sample(5)]),
                Answer(0x0045_cec0, &[Sample(8)]),
                Answer(0x008c_1cb0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_6080, methods::query_called_around(u32) -> u32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Slot(0, 0x94, &[Bits(1)]),
                    Answer(0x0062_19c0, &[Sample(2), Sample(5)]),
                    Answer(0x0046_0140, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Slot(0, 0x94, &[Zero]),
                    Answer(0x0062_19c0, &[Sample(2), Sample(5)]),
                    Answer(0x0045_8b20, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_cd00, methods::explosion_attach_distant(Ptr)))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x1d0, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(5, 4),
                    Set32(Global(0x011d_ea10), Sample(2)),
                    Slot(0, 0x1d0, &[Bits(8)]),
                    Answer(0x004f_d3e0, &[Sample(3)]),
                    Answer(0x0058_6170, &[Sample(4)]),
                    Answer(0x0055_85e0, &[At(5)]),
                    Slot(5, 0xdc, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Global(0x011d_ea10), Sample(2)),
                    Slot(0, 0x1d0, &[Bits(8)]),
                    Answer(0x004f_d3e0, &[Sample(3)]),
                    Answer(0x0058_6170, &[Sample(4)]),
                    Answer(0x0055_85e0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_fbe0, methods::explosion_invoke_slot(Ptr)))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1)]),
                    Region(2, 4),
                    Answer(0x00c8_5750, &[Sample(1)]),
                    Answer(0x0044_edb0, &[At(2)]),
                    Slot(2, 8, &[Sample(3)]),
                ],
                &[Arguments(&[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009b_0d30,
        methods::explosion_invoke_slot_2(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1)]),
            Region(3, 4),
            Answer(0x00c9_c1d0, &[Sample(2)]),
            Answer(0x009d_9f40, &[At(3)]),
            Slot(3, 0x54, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009b_1260, methods::explosion_attach_light(Ptr)))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x1d0, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Slot(0, 0x1d0, &[Bits(1)]),
                    Answer(0x0041_81e0, &[Sample(2)]),
                    Answer(0x004f_b070, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Slot(0, 0x1d0, &[Bits(1), Sample(4)]),
                    Answer(0x0041_81e0, &[Sample(2), Sample(5)]),
                    Answer(0x004f_b070, &[Bits(1), Sample(6)]),
                    Answer(0x0050_d810, &[Sample(7)]),
                    Answer(0x0066_b0d0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009c_9a50,
        methods::vats_set_vats_light(Ptr, u32, u8)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Zero, Bits(1)]),
                Answer(0x0052_aa80, &[Sample(3)]),
            ],
            &[Arguments(&[Sample(0), Zero, Zero])],
            &[
                Arguments(&[Sample(0), Zero, Bits(0x80)]),
                Answer(0x0052_aa80, &[Bits(1)]),
                Answer(0x0066_b0d0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x8000_0000), Bits(0x80)]),
                Region(8, 4),
                Answer(0x0052_aa80, &[Sample(3)]),
                Answer(0x0045_0b80, &[Sample(5), At(8)]),
                Answer(0x00b5_c940, &[Sample(6)]),
                Answer(0x0066_b0d0, &[Sample(7)]),
                Slot(8, 0xdc, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_89a0, methods::load_game(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0099_6ef0, &[Sample(2)]),
                    Answer(
                        0x0086_4980,
                        &[
                            Sample(3),
                            Sample(6),
                            Sample(8),
                            Sample(9),
                            Sample(15),
                            Sample(16),
                        ],
                    ),
                    Answer(0x0052_7ba0, &[Sample(4), Sample(5)]),
                    Answer(0x0086_48e0, &[Sample(7)]),
                    Answer(
                        0x009a_5f20,
                        &[Sample(10), Sample(11), Sample(12), Sample(14)],
                    ),
                    Slot(1, 0, &[Bits(0x10), Sample(17)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0099_6ef0, &[Sample(2)]),
                    Answer(
                        0x0086_4980,
                        &[
                            Sample(3),
                            Sample(6),
                            Sample(8),
                            Sample(9),
                            Sample(15),
                            Sample(16),
                        ],
                    ),
                    Answer(0x0052_7ba0, &[Sample(4), Sample(5)]),
                    Answer(0x0086_48e0, &[Sample(7)]),
                    Answer(0x009a_5f20, &[Sample(10), Sample(11), Sample(12)]),
                    Slot(1, 0, &[Zero, Sample(17)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x0099_6ef0, &[Sample(2)]),
                    Answer(
                        0x0086_4980,
                        &[
                            Sample(3),
                            Sample(6),
                            Sample(8),
                            Sample(9),
                            Sample(15),
                            Sample(16),
                            Sample(18),
                        ],
                    ),
                    Answer(0x0052_7ba0, &[Sample(4), Sample(5)]),
                    Answer(0x0086_48e0, &[Sample(7)]),
                    Answer(0x009a_5f20, &[Sample(10), Sample(11), Sample(12)]),
                    Slot(1, 0, &[Zero, Bits(0x10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009d_aab0,
        methods::combat_procedure_use_combat_item_update(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x15),
                Region(1, 0x6c),
                Region(4, 0x2c),
                Set32(Member(1, 0x68), At(4)),
                Set32(Member(4, 0x28), Zero),
                Set8(Member(0, 0x14), Zero),
                Answer(0x0099_6de0, &[At(1)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Slot(1, 0x1e4, &[Sample(6)]),
                Answer(0x008f_f0b0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 0x6c),
                Region(4, 0x2c),
                Set32(Member(1, 0x68), At(4)),
                Set32(Member(4, 0x28), Bits(1)),
                Answer(0x0099_6de0, &[At(1)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Answer(0x0099_a840, &[Sample(12)]),
                Answer(0x0040_1170, &[Sample(13)]),
                Answer(0x0044_0e30, &[Sample(16)]),
                Answer(0x005b_5e40, &[Sample(17)]),
                Answer(0x009c_aae0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 0x6c),
                Region(4, 0x2c),
                Set32(Member(1, 0x68), At(4)),
                Set32(Member(4, 0x28), Zero),
                Answer(0x0099_6de0, &[At(1)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Slot(1, 0x1e4, &[Bits(1)]),
                Answer(0x0049_85f0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x15),
                Region(1, 0x6c),
                Region(4, 0x2c),
                Set32(Member(1, 0x68), At(4)),
                Set32(Member(4, 0x28), Zero),
                Set8(Member(0, 0x14), Zero),
                Answer(0x0099_6de0, &[At(1)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Slot(1, 0x1e4, &[Bits(1)]),
                Answer(0x0049_85f0, &[Bits(1)]),
                Answer(0x0049_8d30, &[Sample(8)]),
                Answer(0x008f_f0b0, &[Sample(11)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Region(1, 0x6c),
                Region(4, 0x2c),
                Set32(Member(1, 0x68), At(4)),
                Set32(Member(4, 0x28), Zero),
                Answer(0x0099_6de0, &[At(1)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Slot(1, 0x1e4, &[Bits(1)]),
                Answer(0x0049_85f0, &[Bits(1)]),
                Answer(0x0049_8d30, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x15),
                Region(1, 0x6c),
                Region(4, 0x2c),
                Set32(Member(1, 0x68), At(4)),
                Set32(Member(4, 0x28), Zero),
                Set8(Member(0, 0x14), Bits(0x20)),
                Answer(0x0099_6de0, &[At(1)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Slot(1, 0x1e4, &[Bits(1)]),
                Answer(0x0049_85f0, &[Bits(1)]),
                Answer(0x0049_8d30, &[Zero]),
                Answer(0x0099_a840, &[Sample(12)]),
                Answer(0x0040_1170, &[Sample(13)]),
                Answer(0x0044_0e30, &[Sample(16)]),
                Answer(0x005b_5e40, &[Sample(17)]),
                Answer(0x009c_aae0, &[Sample(18)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x15),
                Region(1, 0x6c),
                Region(4, 0x2c),
                Set32(Member(1, 0x68), At(4)),
                Set32(Member(4, 0x28), Zero),
                Set8(Member(0, 0x14), Bits(0x20)),
                Answer(0x0099_6de0, &[At(1)]),
                Answer(0x0058_6150, &[Sample(3)]),
                Slot(1, 0x1e4, &[Bits(1)]),
                Answer(0x0049_85f0, &[Bits(1)]),
                Answer(0x0049_8d30, &[Zero]),
                Answer(0x0099_a840, &[Sample(12)]),
                Answer(0x0040_1170, &[Bits(0x2f)]),
                Answer(0x008c_1f80, &[Sample(14)]),
                Answer(0x0097_f450, &[Sample(15)]),
                Answer(0x009c_aae0, &[Sample(18)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009e_9b20,
        methods::detailedactorpathhandler_update_avoid_data_construct_range(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x8000_0000), Bits(2)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x009e_9a50, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero, Bits(1)]),
                Region(0, 0x10),
                Slot(0, 4, &[Sample(6)]),
                Answer(0x009e_9a50, &[Sample(7)]),
            ],
            &[Arguments(&[At(0), Zero, Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009e_ad60, methods::virtual_actor_path_handler_update_while_player_waits(Ptr, f32) -> u32)).family(&AI).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,4), Slot(0,0xc, &[Sample(2)])]], true).run().assert_same();
    Diff::new(entry!(
        0x009f_6c20,
        methods::spectatorpackage_update_set_targeted(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x2e),
                Region(1, 4),
                Set8(Member(0, 0x2c), Zero),
                Set8(Member(0, 0x2d), Zero),
                Slot(1, 0x42c, &[Bits(1)]),
                Answer(0x0056_4db0, &[Sample(7), Sample(8)]),
                Answer(0x009f_6d50, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x2e),
                Region(1, 4),
                Set8(Member(0, 0x2c), Zero),
                Set8(Member(0, 0x2d), Zero),
                Slot(1, 0x42c, &[Zero]),
                Answer(0x0056_4db0, &[Sample(7)]),
                Answer(0x009f_6d50, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_6c90, methods::destruct(Ptr)))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Set32(Member(0, 0x30), Bits(1)),
                    Answer(0x0096_11e0, &[Zero]),
                    Answer(0x0066_b0d0, &[Sample(5)]),
                    Answer(0x0045_cec0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Set32(Member(0, 0x30), Zero),
                    Answer(0x0045_cec0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x34),
                    Region(3, 4),
                    Set32(Member(0, 0x30), Bits(0x8000_0000)),
                    Answer(0x0096_11e0, &[Bits(0x8000_0000), At(3)]),
                    Slot(3, 0xe8, &[Sample(4)]),
                    Answer(0x0066_b0d0, &[Sample(5)]),
                    Answer(0x0045_cec0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_009f9040() {
    Diff::new(entry!(
        0x009f_9040,
        methods::spectatorpackage_update_threats_move(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Zero),
                Slot(0, 4, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Slot(0, 0xc, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1), Bits(1)]),
                Region(0, 0x10),
                Set32(Member(0, 4), Bits(1)),
                Set32(Member(0, 0xc), Zero),
                Slot(0, 4, &[Sample(7)]),
                Answer(0x009f_8fa0, &[Sample(8)]),
                Answer(0x006a_8500, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_0087d6f0() {
    Diff::new(entry!(0x0087_d6f0, methods::get_offset(Ptr) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[Bits(1)])], &[Arguments(&[Zero])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d720, methods::get_offset_2(Ptr) -> u32))
        .family(&AI)
        .with_paths(&[&[Arguments(&[Bits(1)])], &[Arguments(&[Zero])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d830, methods::actor_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0087_dcb0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0087_dcb0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_82e0, methods::invoke_non_player_step(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Bits(1)]),
                    Set32(Global(0x011d_ea3c), Zero),
                    Answer(0x0087_f800, &[Sample(2)]),
                ],
                &[Arguments(&[Zero]), Set32(Global(0x011d_ea3c), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_a3e0, methods::ai_task_message_pool_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x008c_a3c0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x008c_a3c0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x008c_a570, methods::mobile_message_queue_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x008c_a520, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x008c_a520, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x008c_a9e0, methods::message_construct_copy(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_3710, &[Sample(2)]),
                    Answer(0x006e_6da0, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_3710, &[Sample(2)]),
                    Answer(0x006e_6da0, &[Bits(1)]),
                    Answer(0x008c_aa70, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_1920,
        methods::camerashake_initialize_globals()
    ))
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[]), Set32(Global(0x011d_fecc), Zero)],
            &[
                Arguments(&[]),
                Set32(Global(0x011d_fecc), Bits(1)),
                Set32(Global(0x011c_3b3c), Sample(3)),
                Answer(0x0041_3f40, &[Sample(1)]),
                Answer(0x0043_b1b0, &[Sample(2)]),
                Answer(0x0045_a5e0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_5020, methods::construct(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0040_1000, &[Bits(1)]),
                    Answer(0x008d_5590, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Answer(0x0040_1000, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_50a0, methods::update_free(u32)))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0040_1030, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_50e0, methods::invoke_held_run(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x008d_55b0, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_5210,
        methods::character_progression_begin_level_up(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 1),
                Set32(Member(0, 0), At(1)),
                Set8(Member(1, 0), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(1, 1),
                Set32(Member(0, 0), At(1)),
                Set8(Member(1, 0), Bits(0x40)),
                Set32(Global(0x011d_ea3c), Sample(5)),
                Answer(0x0045_3a70, &[Sample(3)]),
                Answer(0x00ad_7fa0, &[Sample(4)]),
                Answer(0x0087_f9f0, &[Sample(6)]),
                Answer(0x0041_81e0, &[Sample(7)]),
                Answer(0x0047_dfe0, &[Sample(8)]),
                Answer(0x0070_6270, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_5270,
        methods::falloutcharacterprogression_update_player_level(Ptr)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Set32(Member(0, 0), Zero),
                Answer(0x0087_f9f0, &[Sample(2)]),
                Answer(0x008d_55e0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(3, 1),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Set32(Member(0, 0), At(3)),
                Set8(Member(3, 0), Zero),
                Set32(Global(0x011c_3f2c), Sample(6)),
                Answer(0x0087_f9f0, &[Sample(2)]),
                Answer(0x008d_55e0, &[Zero]),
                Answer(0x0046_14e0, &[Sample(7)]),
                Answer(0x0097_5ea0, &[Sample(8)]),
                Answer(0x00a2_5920, &[Sample(9)]),
                Answer(0x0045_4af0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(3, 1),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Set32(Member(0, 0), At(3)),
                Set8(Member(3, 0), Zero),
                Set32(Global(0x011c_3f2c), Sample(6)),
                Answer(0x0087_f9f0, &[Sample(2)]),
                Answer(0x008d_55e0, &[Zero]),
                Answer(0x0046_14e0, &[Sample(7)]),
                Answer(0x0097_5ea0, &[Sample(8)]),
                Answer(0x00a2_5920, &[Bits(1), Sample(10)]),
                Answer(0x007d_0bb0, &[Sample(11)]),
                Answer(0x0045_4af0, &[Sample(12)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(3, 1),
                Set32(Global(0x011d_ea3c), Sample(1)),
                Set32(Member(0, 0), At(3)),
                Set8(Member(3, 0), Zero),
                Set32(Global(0x011c_3f2c), Sample(6)),
                Answer(0x0087_f9f0, &[Sample(2)]),
                Answer(0x008d_55e0, &[Zero]),
                Answer(0x0046_14e0, &[Sample(7)]),
                Answer(0x0097_5ea0, &[Sample(8)]),
                Answer(0x00a2_5920, &[Zero]),
                Answer(0x0045_4af0, &[Bits(1)]),
                Answer(0x0094_ed40, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_6f50, methods::invoke_member_test(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0082_2510, &[Bits(1)]),
                    Answer(0x008d_6bb0, &[Sample(3)]),
                    Answer(0x0096_bbc0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0082_2510, &[Zero]),
                    Answer(0x0041_fd00, &[Sample(4)]),
                    Answer(0x0045_bbe0, &[Sample(5)]),
                    Answer(0x00a6_94a0, &[Sample(6)]),
                    Answer(0x0096_bbc0, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_a3d0, methods::ni_pointer_query_offset(Ptr) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x128),
                    Set32(Member(0, 0x124), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x128),
                    Set32(Member(0, 0x124), Bits(1)),
                    Answer(0x0055_b980, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_bdc0,
        methods::high_process_clear_greeting_info_data(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x458),
                Set32(Member(0, 0x368), Bits(1)),
                Answer(0x005c_90d0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x458),
                Set32(Member(0, 0x368), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_008e5670() {
    Diff::new(
        entry!(0x008e_5670, methods::highprocess_query_actor_character_controller(Ptr) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Answer(0x004a_e750, &[Bits(1)]),
                Answer(0x0089_1170, &[Sample(2)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Answer(0x004a_e750, &[Zero]),
                Answer(0x0045_8b20, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008f_f030,
        methods::high_process_skip_fade_in(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x3f0),
                Set32(Member(0, 0x3e8), Bits(1)),
                Answer(0x008c_4640, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x3ec),
                Set32(Member(0, 0x3e8), Zero),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_0ec0,
        methods::high_process_set_default_head_track_target(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x411),
                Set8(Member(0, 0x410), Zero),
                Answer(0x0090_14d0, &[Sample(4)]),
                Answer(0x0056_4db0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x411),
                Set8(Member(0, 0x410), Zero),
                Answer(0x0090_14d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_0f00,
        methods::high_process_set_action_head_track_target(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x412),
                Set8(Member(0, 0x411), Zero),
                Answer(0x0090_14d0, &[Sample(4)]),
                Answer(0x0056_4db0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x412),
                Set8(Member(0, 0x411), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_1360,
        methods::high_process_clear_path_look_target(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x2b0),
                Set32(Member(0, 0x2ac), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x2b0),
                Set32(Member(0, 0x2ac), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_2190,
        methods::high_process_create_muzzle_flash(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x3d8),
                Set32(Member(0, 0x3d4), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x3d8),
                Set32(Member(0, 0x3d4), Zero),
                Answer(0x0040_1000, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x3d8),
                Set32(Member(0, 0x3d4), Zero),
                Answer(0x0040_1000, &[Bits(1)]),
                Answer(0x009b_acb0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_2230,
        methods::high_process_clear_muzzle_flash(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3d8),
                Set32(Member(0, 0x3d4), Bits(1)),
                Answer(0x008d_9f70, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x3d8),
                Set32(Member(0, 0x3d4), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_52e0, methods::highprocess_initialize(Ptr, Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Set32(Member(1, 0), Zero),
                    Answer(0x0044_b050, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Bits(1)),
                    Answer(0x0044_b010, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_56c0, methods::bst_message_queue_actor_pathing_message_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0090_5670, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0090_5670, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0090_57d0, methods::highprocess_initialize_2(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x0040_1970, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0040_f6e0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_5aa0, methods::highprocess_test_free_list_take(Ptr, Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Zero, Sample(2)]),
                    Answer(0x006e_cd60, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0), At(1), Sample(2)]),
                    Region(1, 4),
                    Answer(0x006e_cd60, &[Bits(0x80)]),
                    Answer(0x0090_5b00, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_5b00, methods::construct_2(Ptr, u32)))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_3710, &[Sample(2)]),
                    Answer(0x006e_6da0, &[Bits(1)]),
                    Answer(0x006e_9c30, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1)]),
                    Answer(0x0048_3710, &[Sample(2)]),
                    Answer(0x006e_6da0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0090_6130, methods::lip_task_map_iterator_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x0090_6110, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x0090_6110, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x0090_67f0, methods::lock_free_map_destruct(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x0090_64e0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x0090_64e0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0091_efc0,
        methods::middle_high_process_end_move_message(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x008b_3ab0, &[Sample(2)]),
            ],
            &[Arguments(&[Sample(0), Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0092_1e30, methods::middlehighprocess_query_animation_call(u32) -> u32))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x128),
                    Set32(Member(0, 0x124), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x128),
                    Set32(Member(0, 0x124), Bits(1)),
                    Answer(0x0049_0e40, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_0092c890() {
    Diff::new(entry!(
        0x0092_c890,
        methods::middlehighprocess_invoke_cell_release(u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x004b_0ef0, &[Sample(2)]),
            ],
            &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0092_c8b0, methods::middlehighprocess_update_cell_release(u32, u32) -> u32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x004b_0ef0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                    Answer(0x0092_c870, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0092_c900, methods::middlehighprocess_update_cell_release_2(u32, u32) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Member(0, 0), Bits(1)),
                Set32(Member(1, 0), Zero),
                Answer(0x004b_0ef0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Member(0, 0), Zero),
                Set32(Member(1, 0), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 4),
                Set32(Member(0, 0), Zero),
                Set32(Member(1, 0), Bits(1)),
                Answer(0x0092_c870, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0093_a5a0, methods::camera_caster_vector_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x0062_08d0, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x0062_08d0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_a660,
        methods::player_character_remove_actor_from_playercombat_list(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xd68),
                Set32(Member(0, 0xd64), Bits(1)),
                Answer(0x0098_6500, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xd68),
                Set32(Member(0, 0xd64), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_a690,
        methods::player_character_add_actor_to_player_combat_list(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xd68),
                Set32(Member(0, 0xd64), Zero),
                Set32(Global(0x011f_1958), Sample(3)),
                Answer(0x0099_1e80, &[Sample(4)]),
                Answer(0x0098_67d0, &[Sample(5)]),
                Answer(0x0098_6410, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xd68),
                Set32(Member(0, 0xd64), Bits(1)),
                Answer(0x0098_6410, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0094_4270, methods::playercharacter_read_global() -> u8))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_8a80), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x4ce),
                    Set32(Global(0x011d_8a80), At(0)),
                    Set8(Member(0, 0x4cd), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_43c0, methods::playercharacter_get_bool(Ptr) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[Sample(0)]), Set8(Global(0x011d_ea2b), Bits(1))],
                &[
                    Arguments(&[Sample(0)]),
                    Set8(Global(0x011d_ea2b), Zero),
                    Set8(Global(0x011d_ea29), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_44a0, methods::playercharacter_read_global_2() -> u8))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011d_96c0), Zero)],
                &[
                    Arguments(&[]),
                    Region(0, 0x205),
                    Set32(Global(0x011d_96c0), At(0)),
                    Set8(Member(0, 0x204), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0094_8000, methods::playercharacter_construct(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Answer(0x0056_9080, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0094_c8e0,
        methods::player_character_set_selected_spell(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x6f0),
                Set32(Member(0, 0x6ec), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x6f0),
                Set32(Member(0, 0x6ec), Bits(1)),
                Answer(0x0040_b800, &[Sample(3)]),
                Answer(0x0096_1f90, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x6f0),
                Set32(Member(0, 0x6ec), Zero),
                Answer(0x0040_a420, &[Sample(4)]),
                Answer(0x0096_1f90, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0095_0a10, methods::playercharacter_query_p_inventory_animation(Ptr) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6a4),
                Set32(Member(0, 0x6a0), Bits(1)),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6a4),
                Set32(Member(0, 0x6a0), Zero),
                Set8(Member(0, 0x64a), Zero),
                Answer(0x008b_70d0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6a4),
                Set32(Member(0, 0x6a0), Zero),
                Set8(Member(0, 0x64a), Bits(4)),
                Answer(0x008b_70d0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x6a4),
                Set32(Member(0, 0x6a0), Zero),
                Set32(Member(0, 0x690), Bits(1)),
                Set8(Member(0, 0x64a), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0095_0a90, methods::playercharacter_query_p1st_person_biped_anim(Ptr) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x690),
                Set8(Member(0, 0x64a), Zero),
                Answer(0x005d_9f90, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x690),
                Set8(Member(0, 0x64a), Bits(0x40)),
                Answer(0x005d_9f90, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x690),
                Set32(Member(0, 0x68c), Bits(1)),
                Set8(Member(0, 0x64a), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0095_0b00, methods::player_character_get_biped(Ptr, u8) -> u32))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x690)],
                &[
                    Arguments(&[Bits(0x3430_0000), Zero]),
                    Answer(0x005d_9f90, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_0b30, methods::player_character_is_1st_person_biped(Ptr, u32) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x690),
                    Set32(Member(0, 0x68c), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x690),
                    Set32(Member(0, 0x68c), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_26b0, methods::player_character_is_god_mode() -> u8))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(1)),
                    Answer(0x0040_8d60, &[At(0)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 1),
                    Set8(Member(0, 0), Zero),
                    Set8(Global(0x011e_07ba), Zero),
                    Answer(0x0040_8d60, &[At(0)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_009526f0() {
    Diff::new(entry!(0x0095_26f0, methods::player_character_is_demigod_mode() -> u8))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 1),
                    Set8(Member(0, 0), Bits(1)),
                    Answer(0x0040_8d60, &[At(0)]),
                ],
                &[
                    Arguments(&[]),
                    Region(0, 1),
                    Set8(Member(0, 0), Zero),
                    Set8(Global(0x011e_07bb), Zero),
                    Answer(0x0040_8d60, &[At(0)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0095_29d0,
        methods::player_character_set_active_quest(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x6bc),
                Set32(Member(0, 0x6b8), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x6bc),
                Set32(Member(0, 0x6b8), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x6bc),
                Set32(Member(0, 0x6b8), Bits(1)),
                Answer(0x0047_0470, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0095_2ba0, methods::player_character_get_current_target_list(Ptr) -> u32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x6bc),
                    Set32(Member(0, 0x6b8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x6bc),
                    Set32(Member(0, 0x6b8), Bits(1)),
                    Set8(Member(0, 0x206), Zero),
                    Answer(0x0060_efd0, &[Sample(3)]),
                    Answer(0x0060_f110, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x6bc),
                    Set32(Member(0, 0x6b8), Bits(1)),
                    Set8(Member(0, 0x206), Bits(4)),
                    Answer(0x0060_f110, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x6bc),
                    Set32(Member(0, 0x6b8), Bits(1)),
                    Set8(Member(0, 0x206), Zero),
                    Answer(0x0060_efd0, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0095_3c20, methods::player_character_get_number_actors_in_combat(Ptr) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd68),
                Set32(Member(0, 0xd64), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd68),
                Set32(Member(0, 0xd64), Bits(1)),
                Answer(0x005a_4320, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0095_3c80, methods::process_lists_test_process_lists(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x0097_1c30, &[Bits(1)]),
                    Answer(0x0047_02f0, &[Sample(2)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x0097_1c30, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0095_4960, methods::playercharacter_query_is_god_mode(Ptr, u8, u32) -> f32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Zero, Sample(2)]),
                    Answer(0x0095_26b0, &[Bits(1)]),
                    Answer(0x008c_4610, &[Sample(4)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero, Sample(2)]),
                    Answer(0x0095_26b0, &[Zero]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0095_e670,
        methods::playercharacter_invoke_function(Ptr, Ptr, u32)
    ))
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 0x10),
                Answer(0x008c_1d20, &[Sample(3)]),
                Answer(0x0057_6260, &[Bits(1)]),
                Answer(0x0044_59e0, &[Sample(6)]),
                Answer(0x0094_c950, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 0x10),
                Answer(0x008c_1d20, &[Sample(3)]),
                Answer(0x0057_6260, &[Zero]),
                Answer(0x0094_c950, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0095_edf0,
        methods::player_character_setup_3rd_person_camera_caster(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x220),
                Set32(Member(0, 0x21c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x220),
                Set32(Member(0, 0x21c), Bits(1)),
                Answer(0x008d_6f30, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x220),
                Set32(Member(0, 0x21c), Bits(1)),
                Answer(0x008d_6f30, &[Bits(1), Sample(4)]),
                Answer(0x0062_1440, &[Sample(3)]),
                Answer(0x0045_43c0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x220),
                Set32(Member(0, 0x21c), Bits(1)),
                Answer(0x008d_6f30, &[Bits(1), Sample(4), Sample(6)]),
                Answer(0x0062_1440, &[Bits(1)]),
                Answer(0x0045_43c0, &[Zero, Sample(7)]),
                Answer(0x0062_1370, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_1200,
        methods::playercharacter_invoke_body_lookup(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Bits(1)]),
                Answer(0x004a_3f10, &[Sample(3)]),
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
        0x0096_1230,
        methods::playercharacter_invoke_body_lookup_2(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Bits(1)]),
                Answer(0x004a_3f10, &[Sample(3)]),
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
        0x0096_1d90,
        methods::playercharacter_update_player_stop_vanity_mode(Ptr, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x6e8),
                Set32(Global(0x011e_0d60), Sample(4)),
                Answer(0x0095_00a0, &[Sample(2)]),
                Answer(0x0093_3890, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x6e8),
                Set32(Global(0x011e_0d60), Sample(4)),
                Answer(0x0095_00a0, &[Sample(2)]),
                Answer(0x0093_3890, &[Sample(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_1de0,
        methods::playercharacter_invoke_function_2(Ptr, f32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x008c_4790, &[Sample(2)]),
                Answer(0x0095_0bb0, &[Bits(1)]),
                Answer(0x00b6_bb30, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x008c_4790, &[Sample(2)]),
                Answer(0x0095_0bb0, &[Zero]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_2450,
        methods::playercharacter_invoke_get_char_controller(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x220),
                Answer(0x0093_06d0, &[Bits(1)]),
                Answer(0x0081_9250, &[Sample(2)]),
                Answer(0x0062_0ba0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Bits(0x3430_0000)]),
                Answer(0x0093_06d0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0096_27a0,
        methods::playercharacter_update_setting_string(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x86d),
                Set8(Member(0, 0x86c), Zero),
                Set32(Global(0x0101_62c0), Sample(3)),
                Answer(0x0040_3df0, &[Sample(2)]),
                Answer(0x0070_52f0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x86d),
                Set8(Member(0, 0x86c), Bits(0x40)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0096_afe0, methods::construct_3(Ptr, u32, u32) -> Ptr))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(0, 0xa), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Answer(0x0096_afc0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(0, 0xa), Zero),
                    Set16(Member(0, 0xc), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0097_f3f0,
        methods::combatcontroller_update_after_target_change(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf8),
                Set32(Member(0, 0xf4), Bits(1)),
                Answer(0x008a_7f80, &[Sample(3)]),
                Answer(0x0097_f450, &[Sample(5)]),
                Answer(0x0097_f200, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf8),
                Set32(Member(0, 0xf4), Zero),
                Answer(0x008a_7f80, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_0097f470() {
    Diff::new(entry!(
        0x0097_f470,
        methods::combat_controller_check_current_weapon(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf4),
                Set32(Member(0, 0xf0), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf4),
                Set32(Member(0, 0xf0), Bits(1)),
                Answer(0x0052_2c80, &[Sample(2)]),
                Answer(0x0097_c150, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xf4),
                Set32(Member(0, 0xf0), Bits(1)),
                Answer(0x0052_2c80, &[Sample(2)]),
                Answer(0x0097_c150, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0097_f9c0,
        methods::combat_controller_remove_target(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc0),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x80), Bits(1)),
                Answer(0x0096_7220, &[Sample(4)]),
                Answer(0x0098_6500, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0040_0000)]),
                Region(0, 0x84),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x80), Bits(1)),
                Answer(0x0098_6500, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x0040_0000)]),
                Region(0, 0x84),
                Set32(Global(0x011d_ea3c), Zero),
                Set32(Member(0, 0x80), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0097_fa10, methods::combat_controller_is_actora_combat_target(Ptr, Ptr) -> bool),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x84),
                Set32(Member(0, 0x80), Bits(1)),
                Answer(0x0098_65b0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_04d0, methods::combatcontroller_test_p_action_procedure(Ptr) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x8c),
                    Set32(Member(0, 0x84), Bits(1)),
                    Answer(0x0066_6f00, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x8c),
                    Set32(Member(0, 0x84), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x88),
                    Set32(Member(0, 0x84), Bits(1)),
                    Answer(0x0066_6f00, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x8c),
                    Set32(Member(0, 0x84), Zero),
                    Set32(Member(0, 0x88), Bits(1)),
                    Answer(0x0066_6f00, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x8c),
                    Set32(Member(0, 0x84), Zero),
                    Set32(Member(0, 0x88), Bits(1)),
                    Answer(0x0066_6f00, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_1420, methods::combatcontroller_test_p_combat_group(Ptr) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x84),
                    Set32(Member(0, 0x80), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x84),
                    Set32(Member(0, 0x80), Bits(1)),
                    Answer(0x0097_ef30, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0098_1690, methods::combat_controller_get_look_at_target_index(Ptr, Ptr) -> u32),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x88),
                Set32(Member(0, 0x84), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x8c),
                Set32(Member(0, 0x84), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x8c),
                Set32(Member(0, 0x84), Bits(1)),
                Set32(Member(0, 0x88), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_1990, methods::combat_controller_is_fleeing(Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero]), Answer(0x0098_1940, &[Bits(1)])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x148),
                    Answer(0x0098_1940, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_2b20, methods::object_get_2(u32, u32) -> u8))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[Arguments(&[Bits(0x80), Bits(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_2be0, methods::test_offset(Ptr) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4f),
                    Set8(Member(0, 0x4e), Bits(1)),
                    Answer(0x006e_4820, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4f),
                    Set8(Member(0, 0x4e), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_3910, methods::initialize_globals()))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x011f_1708), Bits(1))],
                &[
                    Arguments(&[]),
                    Set32(Global(0x011f_1708), Zero),
                    Answer(0x0040_1000, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_a2e0, methods::combatgroup_address_of_i_non_fleeing_member_count(Ptr) -> bool)).family(&AI).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x154), Set32(Member(0,0x150),Zero)], &[Arguments(&[At(0)]), Region(0,0x154), Set32(Member(0,0x150),Bits(1))]], false).run().assert_same();
    Diff::new(entry!(0x0098_ad70, methods::combatgroup_get_offset(Ptr) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x10), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_04c0, methods::combat_group_data_get_members_targets_intersecting(Ptr) -> bool)).with_paths(&[&[Arguments(&[At(0)]), Region(0,0xc), Set32(Member(0,8),Bits(u32::MAX)), Answer(0x0098_99a0, &[Sample(3)])], &[Arguments(&[At(0)]), Region(0,0xc), Set32(Member(0,8),Zero)]], false).run().assert_same();
    Diff::new(entry!(0x0099_3cf0, methods::combatmanager_construct_2(Ptr, u16, u16) -> Ptr))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Zero]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(0, 0xa), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Answer(0x0096_afc0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Zero, Zero]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(0, 0xa), Zero),
                    Set16(Member(0, 0xc), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0099_6800,
        methods::combatplanner_update_fill_bytes(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1fe0),
                Set32(Member(0, 0x1fdc), Bits(1)),
                Answer(0x0040_3d30, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1fe0),
                Set32(Member(0, 0x1fdc), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0099_a3e0, methods::combatstate_get_step(u32) -> bool))
        .family(&AI)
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
                    Set32(Member(0, 0x10), Bits(3)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_0099a9a0() {
    Diff::new(entry!(
        0x0099_a9a0,
        methods::combatstate_invoke_clear_cover_location(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xec),
                Set32(Member(0, 0xe4), Bits(1)),
                Answer(0x005d_c960, &[Sample(2)]),
                Answer(0x009a_03d0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xec),
                Set32(Member(0, 0xe4), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xec),
                Set32(Member(0, 0xe8), Bits(1)),
                Answer(0x005d_c960, &[Sample(5)]),
                Answer(0x009a_0470, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0099_b540,
        methods::combatstate_clear_i_flags(Ptr, u32, u8)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[At(0), Sample(1), Bits(1)]), Region(0, 0x20)],
            &[Arguments(&[At(0), Sample(1), Zero]), Region(0, 0x20)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_0600, methods::combat_state_is_cover_location_valid(Ptr, u32) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), Bits(0x4000_0000)]),
                    Region(0, 0xec),
                    Set32(Member(0, 0xe4), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), Bits(0x4000_0001)]),
                    Region(0, 0xe8),
                    Set32(Member(0, 0xe4), Bits(0x4000_0001)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_a280, methods::get_offset_6(Ptr, u32) -> bool))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009a_c190, methods::explosion_get_offset(Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe0),
                    Set32(Member(0, 0xdc), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe0),
                    Set32(Member(0, 0xdc), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009a_d630, methods::tes_image_space_modifier_get_explosion_in_face() -> Ptr),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[]),
                Set32(Global(0x011c_9708), Zero),
                Answer(0x0048_39c0, &[Sample(1)]),
                Answer(0x00ec_43fb, &[Sample(2)]),
            ],
            &[Arguments(&[]), Set32(Global(0x011c_9708), Bits(1))],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_fbb0, methods::explosion_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x009a_fc10, &[Sample(2)]),
                    Answer(0x009a_fbe0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x009a_fc10, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009b_0c50,
        methods::explosion_invoke_in_order(Ptr, Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x004a_e750, &[Bits(1)]),
                Answer(0x00a2_9680, &[Sample(3), Sample(5)]),
                Answer(0x0081_82d0, &[Sample(4)]),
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
    Diff::new(entry!(0x009b_12d0, methods::explosion_invoke_offset(Ptr)))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc8),
                    Set32(Member(0, 0xc4), Bits(1)),
                    Answer(0x0045_0b80, &[Sample(2)]),
                    Answer(0x00b5_eed0, &[Sample(3)]),
                    Answer(0x0066_b0d0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc8),
                    Set32(Member(0, 0xc4), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009b_65d0, methods::hitdata_get(u16, i32) -> i32))
        .family(&AI)
        .with_paths(
            &[
                &[Arguments(&[Bits(1), Zero])],
                &[Arguments(&[Bits(1), Bits(0x4000_0000)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009b_a4e0, methods::bhk_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00c8_9640, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00c8_9640, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009c_8870, methods::vats_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x009c_a4c0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x009c_a4c0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009c_a6e0, methods::combat_procedure_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Bits(1)]),
                    Answer(0x009c_a6c0, &[Sample(2)]),
                    Answer(0x0040_1030, &[Sample(3)]),
                ],
                &[
                    Arguments(&[Sample(0), Zero]),
                    Answer(0x009c_a6c0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_0530, methods::combatprocedureattackmelee_clear_s_restricted_moves(Ptr, u16, bool) -> u16)).family(&AI).with_paths(&[&[Arguments(&[At(0), Zero, Bits(1)]), Region(0,0xa), Set16(Member(0,8),Zero)], &[Arguments(&[At(0), Zero, Zero]), Region(0,0xa), Set16(Member(0,8),Zero)]], false).run().assert_same();
    Diff::new(
        entry!(0x009d_3390, methods::combatprocedurebeincover_test_cover_test_2_be0(u32) -> bool),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero]), Answer(0x0098_2be0, &[Bits(1)])],
            &[
                Arguments(&[Zero]),
                Answer(0x0098_2be0, &[Zero]),
                Answer(0x006e_4820, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x75),
                Set8(Member(0, 0x74), Zero),
                Answer(0x0098_2be0, &[Zero]),
                Answer(0x006e_4820, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_8440, methods::combatproceduremove_get_i_location(Ptr) -> f32))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Set32(Member(0, 0x3c), Bits(0x4000_0000)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Set32(Member(0, 0x3c), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Set32(Member(0, 0x3c), Bits(6)),
                    Set32(Global(0x0101_62c0), Sample(2)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x40),
                    Set32(Member(0, 0x3c), Bits(8)),
                    Set32(Global(0x0101_6248), Sample(3)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_009d8480() {
    Diff::new(entry!(
        0x009d_8480,
        methods::clear_reference_pointers(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x3c),
                Set32(Member(0, 0x38), Zero),
                Answer(0x009c_aac0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x3c),
                Set32(Member(0, 0x38), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_8c60,
        methods::combat_procedure_search_shutdown(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x0099_6de0, &[Sample(1)]),
                Answer(0x004f_b070, &[Bits(1)]),
                Answer(0x009d_8d20, &[Sample(4)]),
                Answer(0x009d_8d00, &[Sample(5)]),
                Answer(0x008b_3ab0, &[Sample(6)]),
                Answer(0x0099_6e40, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Answer(0x0099_6de0, &[Sample(1)]),
                Answer(0x004f_b070, &[Zero]),
                Answer(0x008b_3ab0, &[Sample(6)]),
                Answer(0x0099_6e40, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(5)),
                Answer(0x0099_6de0, &[Sample(1)]),
                Answer(0x004f_b070, &[Sample(3)]),
                Answer(0x008b_3ab0, &[Sample(6)]),
                Answer(0x0099_6e40, &[Sample(7)]),
                Answer(0x008b_cd20, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(2)),
                Answer(0x0099_6de0, &[Sample(1)]),
                Answer(0x004f_b070, &[Sample(3)]),
                Answer(0x008b_3ab0, &[Sample(6)]),
                Answer(0x0099_6e40, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x10), Bits(2)),
                Answer(0x0099_6de0, &[Sample(1)]),
                Answer(0x004f_b070, &[Bits(1)]),
                Answer(0x009d_8d20, &[Sample(4)]),
                Answer(0x009d_8d00, &[Sample(5)]),
                Answer(0x008b_3ab0, &[Sample(6)]),
                Answer(0x0099_6e40, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x40),
                Set32(Member(0, 0x10), Bits(2)),
                Set32(Member(0, 0x3c), Bits(1)),
                Answer(0x0099_6de0, &[Sample(1)]),
                Answer(0x004f_b070, &[Bits(1)]),
                Answer(0x009d_8d20, &[Sample(4)]),
                Answer(0x009d_8d00, &[Sample(5)]),
                Answer(0x008b_3ab0, &[Sample(6)]),
                Answer(0x0099_6e40, &[Sample(7)]),
                Answer(0x0098_c780, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_9fa0,
        methods::combat_procedure_search_activated_reference(Ptr, u32, u32, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x40),
                Set32(Member(0, 0x3c), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009e_9c90, methods::ni_t_array_actor_constructor(Ptr, u16, u16) -> Ptr))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Zero]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(0, 0xa), Zero),
                    Set16(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0), Bits(0x8000), Zero]),
                    Region(0, 0x10),
                    Set16(Member(0, 8), Zero),
                    Set16(Member(0, 0xe), Zero),
                    Set16(Member(0, 0xa), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Answer(0x0096_afc0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009e_a360,
        methods::playermover_clear_move_mode(Ptr, u32, bool)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[Arguments(&[At(0), Sample(1), Bits(1)]), Region(0, 0x98)],
            &[Arguments(&[At(0), Sample(1), Zero]), Region(0, 0x98)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009e_bab0, methods::alarmpackage_query_list_count(Ptr) -> u32))
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                    Set32(Member(0, 0x1c), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(2)),
                    Set32(Member(0, 0x1c), Bits(1)),
                    Answer(0x005a_e380, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_df40, methods::dialogue_package_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa8),
                    Region(2, 0x20c),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(2, 0x208), Bits(0x3430_0000)),
                    Answer(0x009e_e020, &[Sample(4)]),
                    Answer(0x0048_3710, &[Sample(8)]),
                    Answer(0x0067_08b0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa8),
                    Region(2, 0x20c),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(2, 0x208), Zero),
                    Answer(0x009e_e020, &[Sample(4)]),
                    Answer(0x0048_3710, &[Sample(8)]),
                    Answer(0x0067_08b0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa8),
                    Region(2, 0x20c),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Answer(0x009e_e020, &[Bits(0x3430_0000)]),
                    Answer(0x005c_8a30, &[Sample(5)]),
                    Answer(0x0048_3710, &[Sample(8)]),
                    Answer(0x0067_08b0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xa8),
                    Region(2, 0x20c),
                    Set32(Global(0x011d_ea3c), At(2)),
                    Set32(Member(0, 0xa4), Bits(1)),
                    Answer(0x009e_e020, &[Sample(4)]),
                    Answer(0x0079_8450, &[Sample(7)]),
                    Answer(0x0048_3710, &[Sample(8)]),
                    Answer(0x0067_08b0, &[Sample(9)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009f_3800, methods::sand_box_choice_list_item_construct(Ptr, Ptr, u32, u32) -> Ptr)).family(&AI).with_paths(&[&[Arguments(&[At(0), Bits(1), Sample(2), Sample(3)]), Region(0,0x10), Answer(0x0056_4db0, &[Sample(8)])], &[Arguments(&[At(0), Zero, Sample(2), Sample(3)]), Region(0,0x10)]], false).run().assert_same();
    Diff::new(entry!(
        0x009f_4060,
        methods::sandboxpackage_update_data_handler_test(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x41),
                Set32(Global(0x011c_3f2c), Bits(1)),
                Set8(Member(0, 0x40), Zero),
                Answer(0x0042_26e0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x41),
                Set32(Global(0x011c_3f2c), Zero),
                Set8(Member(0, 0x40), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x41),
                Set32(Global(0x011c_3f2c), Bits(1)),
                Set8(Member(0, 0x40), Zero),
                Answer(0x0042_26e0, &[Bits(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x41),
                Set32(Global(0x011c_3f2c), Zero),
                Set32(Member(0, 0x3c), Bits(1)),
                Set8(Member(0, 0x40), Zero),
                Answer(0x0056_8150, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_7fe0, methods::spectatorpackage_get_threat_info_list(Ptr) -> bool))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xac),
                    Set32(Member(0, 0xa8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xac),
                    Set32(Member(0, 0xa8), Bits(1)),
                    Set8(Member(0, 0x90), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009f_9250, methods::trespass_package_construct(Ptr, Ptr, Ptr, Ptr, i32) -> Ptr),
    )
    .family(&LEAVES)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x9c),
                Answer(0x0067_07c0, &[Sample(5)]),
                Answer(0x0067_0fc0, &[Sample(11)]),
                Answer(0x0082_6b40, &[Sample(12)]),
                Answer(0x0082_6b90, &[Sample(13)]),
                Answer(0x0040_1000, &[Zero, Sample(19)]),
                Answer(0x0067_f3c0, &[Sample(16)]),
                Answer(0x0067_1d30, &[Sample(17)]),
                Answer(0x0067_2fc0, &[Sample(21)]),
                Answer(0x0098_4f60, &[Sample(23)]),
                Answer(0x0068_00b0, &[Sample(25)]),
                Answer(0x0068_0110, &[Sample(26)]),
                Answer(0x0040_3550, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x9c),
                Answer(0x0067_07c0, &[Sample(5)]),
                Answer(0x0067_0fc0, &[Sample(11)]),
                Answer(0x0082_6b40, &[Sample(12)]),
                Answer(0x0082_6b90, &[Sample(13)]),
                Answer(0x0040_1000, &[Bits(1), Sample(19)]),
                Answer(0x0067_f030, &[Sample(15)]),
                Answer(0x0067_f3c0, &[Sample(16)]),
                Answer(0x0067_1d30, &[Sample(17)]),
                Answer(0x0067_2fc0, &[Sample(21)]),
                Answer(0x0098_4f60, &[Sample(23)]),
                Answer(0x0068_00b0, &[Sample(25)]),
                Answer(0x0068_0110, &[Sample(26)]),
                Answer(0x0040_3550, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x9c),
                Answer(0x0067_07c0, &[Sample(5)]),
                Answer(0x0067_0fc0, &[Sample(11)]),
                Answer(0x0082_6b40, &[Sample(12)]),
                Answer(0x0082_6b90, &[Sample(13)]),
                Answer(0x0040_1000, &[Bits(1), Sample(19)]),
                Answer(0x0067_f030, &[Bits(1)]),
                Answer(0x0067_f3c0, &[Sample(16)]),
                Answer(0x0067_1d30, &[Sample(17)]),
                Answer(0x0067_0b30, &[Sample(18)]),
                Answer(0x0067_2fc0, &[Sample(21)]),
                Answer(0x0098_4f60, &[Sample(23)]),
                Answer(0x0068_00b0, &[Sample(25)]),
                Answer(0x0068_0110, &[Sample(26)]),
                Answer(0x0040_3550, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x9c),
                Answer(0x0067_07c0, &[Sample(5)]),
                Answer(0x0067_0fc0, &[Sample(11)]),
                Answer(0x0082_6b40, &[Sample(12)]),
                Answer(0x0082_6b90, &[Sample(13)]),
                Answer(0x0040_1000, &[Bits(1), Bits(1)]),
                Answer(0x0067_f030, &[Bits(1)]),
                Answer(0x0067_f3c0, &[Sample(16)]),
                Answer(0x0067_1d30, &[Sample(17)]),
                Answer(0x0067_0b30, &[Sample(18)]),
                Answer(0x0067_ff70, &[Sample(20)]),
                Answer(0x0067_2fc0, &[Sample(21)]),
                Answer(0x0098_4f60, &[Sample(23)]),
                Answer(0x0068_00b0, &[Sample(25)]),
                Answer(0x0068_0110, &[Sample(26)]),
                Answer(0x0040_3550, &[Sample(27)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x9c),
                Answer(0x0067_07c0, &[Sample(5)]),
                Answer(0x0067_0fc0, &[Sample(11)]),
                Answer(0x0082_6b40, &[Sample(12)]),
                Answer(0x0082_6b90, &[Sample(13)]),
                Answer(0x0040_1000, &[Bits(1), Bits(1)]),
                Answer(0x0067_f030, &[Bits(1)]),
                Answer(0x0067_f3c0, &[Sample(16)]),
                Answer(0x0067_1d30, &[Sample(17)]),
                Answer(0x0067_0b30, &[Sample(18)]),
                Answer(0x0067_ff70, &[Bits(1)]),
                Answer(0x0067_2fc0, &[Sample(21)]),
                Answer(0x007b_3fa0, &[Sample(22)]),
                Answer(0x0098_4f60, &[Sample(23)]),
                Answer(0x0068_00b0, &[Sample(25)]),
                Answer(0x0068_0110, &[Sample(26)]),
                Answer(0x0040_3550, &[Sample(27)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_9450, methods::trespass_package_destruct(Ptr)))
        .family(&AI)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Global(0x011d_ea3c), Bits(1)),
                    Answer(0x005d_43c0, &[Sample(3)]),
                    Answer(0x0041_ce10, &[Sample(4)]),
                    Answer(0x0067_08b0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Global(0x011d_ea3c), Zero),
                    Answer(0x0067_08b0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_9720,
        methods::trespasspackage_update_tes_package_form_init_load(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x90),
                Set32(Member(0, 0x88), Bits(1)),
                Answer(0x0067_96c0, &[Sample(1)]),
                Answer(0x0048_39c0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x90),
                Set32(Member(0, 0x88), Zero),
                Answer(0x0067_96c0, &[Sample(1)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x90),
                Set32(Member(0, 0x8c), Bits(1)),
                Answer(0x0067_96c0, &[Sample(1)]),
                Answer(0x0048_39c0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_008d4500() {
    Diff::new(entry!(0x008d_4500, methods::creature_constructor_ov2(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c0),
                Set8(Member(0, 0x1b4), Zero),
                Set32(Global(0x0101_2054), Sample(11)),
                Answer(0x0087_d4a0, &[Sample(2)]),
                Answer(0x004f_15a0, &[Sample(9)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_6000,
        methods::followerbarks_update_tick_count(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x10),
            Answer(0x0045_7fe0, &[Sample(5), Sample(8)]),
            Answer(0x008d_5830, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_7f40,
        methods::highprocess_update_clock(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 8),
            Answer(0x0043_5dd0, &[Sample(2)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8740,
        methods::middle_high_process_set_3d_update_flag(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x18d),
            Set8(Member(0, 0x18c), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8770,
        methods::middle_high_process_clear_3d_update_flag(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x18d),
            Set8(Member(0, 0x18c), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8ca0,
        methods::high_process_mod_number_guards_arresting(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x3a0)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_9570,
        methods::high_process_set_detection_modifier_timer(Ptr)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(1, 4),
            Region(0, 0x3c4),
            Answer(0x0040_3e20, &[At(1)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_96d0,
        methods::high_process_remove_post_animation_action(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x428)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_a8b0,
        methods::high_process_setup_new_package(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x3e1),
            Set8(Member(0, 0x375), Zero),
            Set16(Member(0, 0x2c0), Zero),
            Set16(Member(0, 0x2c2), Zero),
            Set16(Member(0, 0x2c4), Zero),
            Set8(Member(0, 0x3a0), Zero),
            Set8(Member(0, 0x349), Zero),
            Set8(Member(0, 0x3e0), Zero),
            Answer(0x0091_5400, &[Sample(1)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008e_7c20,
        methods::pathing_request_initialize_offset(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x9a),
            Set8(Member(0, 0x99), Zero),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0092_8d20,
        methods::middle_high_process_set_should_refresh_magic_shaders_effects(Ptr, u8, u8, u8)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Zero, Zero, Zero]),
            Region(0, 0x180),
            Set8(Member(0, 0x17c), Zero),
            Set8(Member(0, 0x17d), Zero),
            Set8(Member(0, 0x17e), Zero),
            Set8(Member(0, 0x17f), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_e750,
        methods::playercharacter_initialize_globals()
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x011a_c3a4), Sample(0)),
            Set32(Global(0x011a_c3a8), Sample(1)),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0094_42e0,
        methods::playercharacter_set_f_time_since_last_ammo_regen_tick(Ptr, f32)
    ))
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x1f8)]], true)
    .run()
    .assert_same();
    Diff::new(entry!(0x0094_dbb0, methods::playercharacter_construct_2(Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x0126_8280), Sample(3)),
                Answer(0x0056_e690, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_95c0, methods::set_offset(Ptr, f32)))
        .family(&AI)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0xd8)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_ee20, methods::bgs_world_location_initialize(Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Answer(0x0097_ede0, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_0097f220() {
    Diff::new(entry!(0x0097_f220, methods::set_float_minus_one(Ptr)))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Global(0x0101_2054), Sample(1)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0098_3720,
        methods::combatcovermap_update_offset(Ptr, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0xc),
            Answer(0x0042_f5a0, &[Sample(4)]),
            Answer(0x0072_ba80, &[Sample(6)]),
            Answer(0x0069_2480, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_37b0, methods::combatcovermap_construct(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x0040_3d30, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0098_6950, methods::combatgroup_construct(Ptr, Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Global(0x0101_2054), Sample(4)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_3990, methods::combatmanager_construct(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x0040_3d30, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009a_4320,
        methods::bs_simple_array_body_part_move_items(Ptr, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0xc),
            Answer(0x0042_f5a0, &[Sample(4)]),
            Answer(0x0072_ba80, &[Sample(6)]),
            Answer(0x0042_fb60, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_43b0, methods::combattargetmap_construct(Ptr, u32) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Answer(0x00aa_1070, &[Sample(5)]),
                Answer(0x0040_3d30, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009c_c490,
        methods::combatprocedureattackmelee_set_offset(u32, u32)
    ))
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 8)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_6030, methods::construct_4(Ptr, u32, f32, u8, u8) -> Ptr))
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Zero, Zero]),
                Region(0, 0x3e),
                Set8(Member(0, 0x3c), Zero),
                Set8(Member(0, 0x3d), Zero),
                Answer(0x009c_a680, &[Sample(5)]),
                Answer(0x0090_6f60, &[Sample(9)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_5ab0, methods::detailedactorpathhandler_initialize_offset(Ptr, u32, f32) -> Ptr)).family(&AI).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,8)]], true).run().assert_same();
    Diff::new(entry!(0x009e_99f0, methods::detailedactorpathhandler_actor_avoidance_data(Ptr, Ptr) -> Ptr)).family(&AI).with_paths(&[&[Arguments(&[At(0), At(1)]), Region(1,8), Region(0,8)]], true).run().assert_same();
    Diff::new(entry!(0x009e_9af0, methods::construct_5(Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Global(0x0101_5f5c), Sample(2)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009e_a3b0,
        methods::playermover_clear_move_mode_2(Ptr, u32)
    ))
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x98)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x009e_d030, methods::back_up_package_construct(Ptr) -> Ptr))
        .family(&AI)
        .family(&LEAVES)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Answer(0x0067_07c0, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_dbc0, methods::dialogue_package_construct(Ptr) -> Ptr))
        .family(&AI)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xcd),
                Set8(Member(0, 0x98), Zero),
                Set8(Member(0, 0xbd), Zero),
                Set8(Member(0, 0xbe), Zero),
                Set8(Member(0, 0xbf), Zero),
                Set8(Member(0, 0xc0), Zero),
                Set8(Member(0, 0xbc), Zero),
                Set8(Member(0, 0xc1), Zero),
                Set8(Member(0, 0xa0), Zero),
                Set8(Member(0, 0xc2), Zero),
                Set8(Member(0, 0xcc), Zero),
                Answer(0x0067_07c0, &[Sample(1)]),
                Answer(0x0041_a250, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x009f_63a0,
        methods::sandboxpackage_update_move_count(Ptr, u32, u32)
    ))
    .family(&AI)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0xc),
            Answer(0x0042_f5a0, &[Sample(4)]),
            Answer(0x0072_ba80, &[Sample(6)]),
            Answer(0x006c_8bd0, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_009f94d0() {
    Diff::new(entry!(
        0x009f_94d0,
        methods::trespasspackage_set_iwarning(Ptr, i32)
    ))
    .family(&AI)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x88)]], false)
    .run()
    .assert_same();
}
