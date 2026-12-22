use super::DestroyDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::ai::{destroy, AI};

#[test]
fn destroy_from_0063fa90() {
    Diff::new(entry!(0x0063_fa90, destroy::lip_task_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family_with_doubles(&AI)
        .with_destroy(0x0090_5c30)
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(
        entry!(0x008c_8370, destroy::aitaskmanager_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x008c_83a0)
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_8400, destroy::detection_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x008c_8430).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x008c_8860, destroy::animation_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x008c_8890).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x008c_89d0, destroy::actor_update_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x008c_8a00).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x008c_8b20, destroy::package_update_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x008c_8b50).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x008c_9050, destroy::actors_script_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x008c_9080).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x008c_91a0, destroy::movement_task_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x008c_91d0).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(
        entry!(0x008c_9ec0, destroy::thread_context_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x008c_9ef0)
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_a410, destroy::ai_task_message_pool_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x008c_a350).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(
        entry!(0x008c_a540, destroy::message_queue_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x008c_a500)
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_a710, destroy::common_message_queue_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x008c_a480).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x008d_1620, destroy::bs_player_distance_check_controller_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x008d_1650).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x008d_44d0, destroy::creature_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .with_destroy(0x008d_45f0)
        .goes_by_address(&[0x00a6_d290])
        .run()
        .assert_same();
    Diff::new(
        entry!(0x008d_9890, destroy::high_process_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x008d_98e0)
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x008d_9f70, destroy::muzzle_flash_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x009b_adc0)
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x008d_f980, destroy::highprocess_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x008d_f9b0)
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x008f_25e0, destroy::highprocess_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x009e_b660)
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0090_5690, destroy::highprocess_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x0090_5650)
    .goes_by_address(&[0x00a6_d290])
    .run()
    .assert_same();
    Diff::new(entry!(0x0090_5930, destroy::bst_common_ll_message_queue_actor_pathing_message_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x0090_55c0).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x0090_5960, destroy::bs_simple_array_tes_idle_form_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x0090_5910).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x0091_45e0, destroy::middle_high_process_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family_with_doubles(&AI).with_destroy(0x0091_4610).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x0091_4ab0, destroy::middlehighprocess_scalar_deleting_destructor_1(Ptr, u32) -> Ptr)).with_destroy(0x0091_4ae0).goes_by_address(&[0x00a6_d290]).run().assert_same();
    Diff::new(entry!(0x0091_5790, destroy::middlehighprocess_scalar_deleting_destructor_2(Ptr, u32) -> Ptr)).family_with_doubles(&AI).with_destroy(0x0091_57c0).goes_by_address(&[0x00a6_d290]).run().assert_same();
}

#[test]
fn destroy_from_00937130() {
    Diff::new(
        entry!(0x0093_7130, destroy::modifierlist_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x0093_7f40)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0093_98a0, destroy::player_character_vector_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family_with_doubles(&AI)
    .with_destroy(0x0093_98d0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0096_a700, destroy::scalar_deleting_destructor_71(Ptr, u32) -> Ptr))
        .family_with_doubles(&AI)
        .with_destroy(0x0096_a730)
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_a780, destroy::scalar_deleting_destructor_72(Ptr, u32) -> Ptr))
        .with_destroy(0x0096_a750)
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_af60, destroy::scalar_deleting_destructor_73(Ptr, u32) -> Ptr))
        .with_destroy(0x0096_ad00)
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_af90, destroy::scalar_deleting_destructor_74(Ptr, u32) -> Ptr))
        .family_with_doubles(&AI)
        .with_destroy(0x0096_a930)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0097_8f40, destroy::beam_projectile_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x0097_8f70)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0097_ab00, destroy::combataction_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family_with_doubles(&AI)
    .with_destroy(0x0097_9c80)
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_d740, destroy::combatcontroller_scalar_deleting_destructor_1(Ptr, u32) -> Ptr)).with_destroy(0x0097_d770).run().assert_same();
    Diff::new(entry!(0x0097_d960, destroy::combatcontroller_scalar_deleting_destructor_2(Ptr, u32) -> Ptr)).with_destroy(0x0099_7aa0).run().assert_same();
    Diff::new(
        entry!(0x0097_e460, destroy::combat_planner_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x0097_e3e0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0097_fc40, destroy::combatcontroller_scalar_deleting_destructor_3(Ptr, u32) -> Ptr)).with_destroy(0x0099_3f70).run().assert_same();
    Diff::new(entry!(0x0098_25b0, destroy::bs_simple_array_combat_procedure_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x0098_2460).run().assert_same();
    Diff::new(entry!(0x0098_25e0, destroy::a_star_search_combat_plan_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x0098_2530).run().assert_same();
    Diff::new(
        entry!(0x0098_3100, destroy::combat_cover_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x0098_3130)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0098_3250, destroy::combatcovermap_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x0098_2d10)
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_36a0, destroy::ni_t_map_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .with_destroy(0x0098_3820)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0098_38b0, destroy::bs_simple_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x0098_3700)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0098_38e0, destroy::ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x0098_3880)
    .run()
    .assert_same();
    Diff::new(entry!(0x0098_4af0, destroy::scalar_deleting_destructor_75(Ptr, u32) -> Ptr))
        .family_with_doubles(&AI)
        .with_destroy(0x0098_4290)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_1050, destroy::scalar_deleting_destructor_76(Ptr, u32) -> Ptr))
        .with_destroy(0x0099_1150)
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_14d0, destroy::scalar_deleting_destructor_77(Ptr, u32) -> Ptr))
        .family_with_doubles(&AI)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::draw_f::DRAW_F)
        .inputs(&[engine_core::typed::diff::Input::Of(&[
            0,
            1,
            2,
            3,
            0xffff_fffe,
            u32::MAX,
        ])])
        .setup(|e, c| {
            super::allocator(e);
            e.register_double(0x0098_78b0, |e, a| {
                e.mem.set_u32(a[0], super::BODY_MARK);
                engine_core::Ret::default()
            });
            vec![e.mem.alloc(0x15c), c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0099_3850, destroy::ni_t_map_actor_int64_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x0099_3b60).run().assert_same();
    Diff::new(
        entry!(0x0099_3c40, destroy::combatmanager_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x0099_3880)
    .run()
    .assert_same();
}

#[test]
fn destroy_from_00993c70() {
    Diff::new(
        entry!(0x0099_3c70, destroy::combatmanager_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
    )
    .family_with_doubles(&AI)
    .with_destroy(0x0099_1130)
    .run()
    .assert_same();
    Diff::new(entry!(0x0099_3ca0, destroy::ni_t_map_base_actor_int64_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x0099_3bc0).run().assert_same();
    Diff::new(
        entry!(0x009a_3ec0, destroy::combat_target_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family_with_doubles(&AI)
    .with_destroy(0x009a_3ef0)
    .run()
    .assert_same();
    Diff::new(entry!(0x009a_3fb0, destroy::combat_target_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009a_3db0).run().assert_same();
    Diff::new(entry!(0x009a_42c0, destroy::ni_tmap_actor_combat_target_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009a_4420).run().assert_same();
    Diff::new(entry!(0x009a_44b0, destroy::ni_tmap_base_actor_combat_target_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009a_4480).run().assert_same();
    Diff::new(
        entry!(0x009a_c1d0, destroy::explosion_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
    )
    .family_with_doubles(&AI)
    .with_destroy(0x009a_c5a0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x009a_c910, destroy::explosion_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x009a_c940)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x009a_e250, destroy::explosion_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
    )
    .family_with_doubles(&AI)
    .with_destroy(0x00cb_c920)
    .run()
    .assert_same();
    Diff::new(entry!(0x009b_79f0, destroy::bs_simple_array_body_part_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009b_7970).run().assert_same();
    Diff::new(entry!(0x009b_a520, destroy::bhk_hinge_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family_with_doubles(&AI).with_destroy(0x00cb_d970).run().assert_same();
    Diff::new(entry!(0x009c_a710, destroy::combat_procedure_activate_object_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009c_a740).run().assert_same();
    Diff::new(entry!(0x009c_aeb0, destroy::combat_procedure_attack_grenade_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009c_afa0).run().assert_same();
    Diff::new(entry!(0x009d_5b10, destroy::scalar_deleting_destructor_78(Ptr, u32) -> Ptr))
        .with_destroy(0x009d_5b40)
        .run()
        .assert_same();
    Diff::new(entry!(0x009d_8c10, destroy::combat_procedure_search_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009d_8c40).run().assert_same();
    Diff::new(entry!(0x009d_a770, destroy::combat_procedure_switch_weapon_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009d_a7a0).run().assert_same();
    Diff::new(entry!(0x009d_aa60, destroy::combat_procedure_use_combat_item_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009d_aa90).run().assert_same();
    Diff::new(entry!(0x009d_fe10, destroy::actor_path_handler_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009d_fed0).run().assert_same();
    Diff::new(entry!(0x009e_0160, destroy::detailed_actor_path_handler_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family_with_doubles(&AI)
        .family(&super::DRAW_F)
        .family(&super::CRT)
        .goes_by_address(&[0x0066_b0d0, 0x0047_0470, 0x0046_ffb0, 0x0045_cec0])
        .inputs(&[super::Input::Of(&[0, 1, 2, 3, 0xffff_fffe, u32::MAX])])
        .setup(|e, c| {
            use engine_typed::ai::detailed_paths::DetailedActorPathHandler as H;
            const BASE_VTABLE: u32 = 0x0109_231c;
            super::allocator(e);
            for address in [super::MANAGER_FREE, super::NI_FREE] {
                e.register_double(address, |e, a| {
                    let this: Ptr<H> = Ptr::new(a[1]);
                    assert_eq!(e.mem.u32(this.addr()), BASE_VTABLE);
                    assert_eq!(e.get(this, H::spPath).addr(), 0);
                    assert_eq!(e.get(this, H::spRequest).addr(), 0);
                    e.mem.set_u32(this.addr(), 0);
                    super::Ret::default()
                });
            }
            e.register_double(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                super::Ret { eax: a[0], ..super::Ret::default() }
            });
            e.register_double(0x0047_0470, |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + super::WORD, 0);
                super::Ret::default()
            });
            e.register_double(0x0046_ffb0, |e, a| {
                assert_eq!(e.mem.u32(a[0]), 0);
                assert_eq!(e.mem.u32(a[0] + super::WORD), 0);
                super::Ret::default()
            });
            e.register_double(0x0045_cec0, |e, a| {
                assert_eq!(e.mem.u32(a[0]), 0);
                super::Ret::default()
            });
            let this: Ptr<H> = e.new_object();
            let path = e.mem.alloc(super::WORD);
            let request = e.mem.alloc(super::WORD);
            e.set(this, H::spPath, Ptr::new(path));
            e.set(this, H::spRequest, Ptr::new(request));
            let list = this.addr() + H::ActorAvoidList.off;
            e.mem.set_u32(list, path);
            let node = e.mem.alloc(2 * super::WORD);
            e.mem.set_u32(node, request);
            e.mem.set_u32(list + super::WORD, node);
            vec![this.addr(), c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_9be0, destroy::scalar_deleting_destructor_79(Ptr, u32) -> Ptr))
        .family_with_doubles(&AI)
        .with_destroy(0x009e_9c10)
        .run()
        .assert_same();
    Diff::new(entry!(0x009e_9c60, destroy::scalar_deleting_destructor_80(Ptr, u32) -> Ptr))
        .with_destroy(0x009e_9c30)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009e_9e00, destroy::player_mover_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x009e_9e30)
    .run()
    .assert_same();
    Diff::new(entry!(0x009e_a740, destroy::virtual_actor_path_handler_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009e_a7c0).run().assert_same();
    Diff::new(
        entry!(0x009e_c640, destroy::alarmpackage_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x009e_c700)
    .run()
    .assert_same();
}

#[test]
fn destroy_from_009ed0a0() {
    Diff::new(
        entry!(0x009e_d0a0, destroy::back_up_package_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x009e_d330)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x009e_dd50, destroy::dialogue_package_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x009e_df40)
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_0980, destroy::escort_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009f_09b0).run().assert_same();
    Diff::new(
        entry!(0x009f_1090, destroy::flee_package_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x009f_10c0)
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_2800, destroy::guard_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009f_2830).run().assert_same();
    Diff::new(entry!(0x009f_2a40, destroy::patrol_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009f_2a70).run().assert_same();
    Diff::new(entry!(0x009f_3a40, destroy::sand_box_actor_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009f_3a70).run().assert_same();
    Diff::new(entry!(0x009f_6430, destroy::bs_simple_array_sand_box_choice_list_item_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009f_61e0).run().assert_same();
    Diff::new(entry!(0x009f_6680, destroy::scalar_deleting_destructor_81(Ptr, u32) -> Ptr))
        .with_destroy(0x009f_67b0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x009f_73e0, destroy::spectatorpackage_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x009f_7410)
    .run()
    .assert_same();
    Diff::new(entry!(0x009f_8db0, destroy::bs_simple_array_spectator_threat_info_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009f_8b10).run().assert_same();
    Diff::new(entry!(0x009f_9180, destroy::spectator_threat_info_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_destroy(0x009f_6c90).run().assert_same();
    Diff::new(
        entry!(0x009f_9220, destroy::trespass_package_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_destroy(0x009f_9450)
    .run()
    .assert_same();
}
