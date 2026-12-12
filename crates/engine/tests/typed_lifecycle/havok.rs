use super::*;
use engine_typed::havok::{lifecycle, HAVOK};

#[test]
fn fields_from_00c66300() {
    Diff::new(entry!(
        0x00c6_6300,
        lifecycle::bhk_world_increment_batch_add(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x1c)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c6_6310,
        lifecycle::bhk_world_increment_batch_remove(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x20)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_5f60,
        lifecycle::bhkragdollcontroller_initialize_field_4(u32, Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Word, Object(0xc), Word, Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c7_fb20, lifecycle::bhkutilfunctions_install_table(Ptr) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(0x14)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_8430, lifecycle::weaponobject_install_table(u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(0x14)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_e3f0, lifecycle::hkp_shape_calc_size_for_spu(u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Word, Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_0da0, lifecycle::hk_monitor_stream_reset(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(8)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_8b10,
        lifecycle::hkp_limited_hinge_constraint_data_get_runtime_info(Ptr, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Word, Word, Object(8)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cd_06c0,
        lifecycle::hkfreelistmemorysystem_initialize_field_4(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x1c), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cd_4260, lifecycle::construct_character_state_1(u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(0xa)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_44c0, lifecycle::construct_character_state_5(u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(0xa)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_47e0, lifecycle::construct_character_state_0(u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_7060, lifecycle::install_table(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(0x10c)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_a860, lifecycle::destruct_4(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(0x18)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_21e0,
        lifecycle::get_multithread_config(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0xb8), Object(4)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_21f0,
        lifecycle::set_multithread_config(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0xb8), Object(4), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_6f70, lifecycle::hk_base_object_destruct(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_81d0, lifecycle::hkp_linked_collidable_get_collision_entries_deterministic_unchecked(Ptr) -> Ptr)).family(&HAVOK).with_method(&[Object(0x54)], &[], &[], false).run().assert_same();
    Diff::new(entry!(0x00d0_81e0, lifecycle::hkp_linked_collidable_get_collision_entries_deterministic_unchecked_ov2(Ptr) -> Ptr)).family(&HAVOK).with_method(&[Object(0x54)], &[], &[], false).run().assert_same();
    Diff::new(entry!(
        0x00d0_8560,
        lifecycle::hkpaabbtreeworldmanager_initialize_field_48(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x6d)], &[], &[], false)
    .run()
    .assert_same();
}

#[test]
fn fields_from_00d21ce0() {
    Diff::new(entry!(
        0x00d2_1ce0,
        lifecycle::hkp_bridge_constraint_atom_init(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0xc), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_b5b0,
        lifecycle::hk_default_error_section_end(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x1c)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_bd00, lifecycle::hk_stdio_stream_reader_is_ok(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(0x14), Object(1)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_6bb0, lifecycle::hkplistagent_initialize(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(0x15)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d3_6c30,
        lifecycle::hkplistagent_initialize_2(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x15)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d3_fce0, lifecycle::initialize(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(0x10)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_00f0, lifecycle::initialize_2(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(0x34)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_08e0, lifecycle::initialize_3(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(0x15)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_1ec0, lifecycle::initialize_4(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(0x34)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_c220,
        lifecycle::hkpphysicsdata_construct(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x18)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_f8a0,
        lifecycle::prismatic_get_runtime_info(Ptr, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Word, Word, Object(8)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_03a0,
        lifecycle::get_runtime_info(Ptr, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x24), Word, Object(8)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_2f30,
        lifecycle::hkp_hinge_limits_data_get_runtime_info(Ptr, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Word, Word, Object(8)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_0b90,
        lifecycle::hkp_world_viewer_base_get_consumable_commands(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Word, Object(4), Object(4)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_0bf0,
        lifecycle::hkserverprocesshandler_install_table(u32, u32, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Word, Object(4), Object(4)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_6bd0,
        lifecycle::hkp_mouse_picking_viewer_install_table(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Word, Object(4), Object(4)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d7_2090,
        lifecycle::hk_simple_contact_constraint_data_add_a_little_surface_viscosity(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x20)], &[], &[], true)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d9_21c0, lifecycle::hkpsolver_get(u32, u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(1), Object(1)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d9_be20,
        lifecycle::hkaabbtree_initialize_field_4(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x14)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_cc70,
        lifecycle::hkpgskfagent_initialize_create_agent_function(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x15)], &[], &[], false)
    .run()
    .assert_same();
}

#[test]
fn fields_from_00dc5d30() {
    Diff::new(entry!(0x00dc_5d30, lifecycle::tagfile_reader_construct(u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(0xa)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dd_51d0,
        lifecycle::hk_base_object_install_table(u32)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0xc)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_51f0, lifecycle::hkp_mopp_shape_mediator_get_primitive_properties(Ptr, Ptr, Ptr) -> u32)).family(&HAVOK).with_method(&[Word, Object(8), Object(4)], &[], &[], false).run().assert_same();
    Diff::new(entry!(0x00dd_55d0, lifecycle::hkp_mopp_cached_shape_mediator_get_primitive_properties(Ptr, u32, Ptr) -> u32)).family(&HAVOK).with_method(&[Word, Word, Object(4)], &[], &[], false).run().assert_same();
    Diff::new(entry!(
        0x00dd_b2f0,
        lifecycle::install_table_2(u32, u32, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Word, Object(4), Object(4)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00de_8f10, lifecycle::initialize_field_2c(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(0x40)], &[], &[], true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00de_e720,
        lifecycle::point_to_path_get_runtime_info(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Word, Word, Object(8)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00de_e7f0,
        lifecycle::point_to_path_get_constraint_info(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x10), Object(0x18)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_59d0, lifecycle::hk_memory_stream_reader_set_mark(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(0x18), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_47a0, lifecycle::hkgpmesh_get_field_4(u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(0x14)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_8a80, lifecycle::install_table_3(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(0x18)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e4_8de0,
        lifecycle::hkp_convex_vertices_connectivity_clear(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x1c)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_ad00, lifecycle::install_table_4(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(4), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_ae80, lifecycle::install_table_5(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(4), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_5e70, lifecycle::initialize_field_34(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(0xc0)], &[], &[], false)
        .run()
        .assert_same();
}

#[test]
fn construction_from_00c66540() {
    Diff::new(entry!(0x00c6_6540, lifecycle::bhk_memory_allocator_delete(Ptr, u32) -> Ptr))
        .with_method(&[Object(4), Word], &[], &[0x00cb_f1a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_7fc0, lifecycle::bhkworld_construct(Ptr) -> Ptr))
        .with_method(&[Object(8)], &[], &[0x00c8_5770], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_7fe0, lifecycle::bhkworld_destruct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x2dc)], &[], &[0x00fd_f054, 0x00ec_782f], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_0830, lifecycle::destruct_2(Ptr) -> Ptr))
        .with_method(&[Object(0x1c)], &[], &[0x00cf_6da0, 0x00cf_6d30], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_9a80, lifecycle::bhkmalleableconstraint_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x14)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_af20, lifecycle::bhkragdolltemplate_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x1c)], &[], &[0x00a7_b2e0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_bfa0, lifecycle::hk_memory_system_frame_info_frame_info(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(8)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_f400, lifecycle::bhk_multithreaded_system_bhk_multithreaded_system(Ptr) -> Ptr)).family(&HAVOK).with_method(&[Object(0x1c)], &[], &[0x0045_cfe0], false).run().assert_same();
    Diff::new(entry!(0x00cb_fba0, lifecycle::construct_2(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x24)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_06a0, lifecycle::hk_thread_memory_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_method(&[Object(4), Word], &[], &[0x00d2_c7a0, 0x00cb_f1a0], false).run().assert_same();
    Diff::new(entry!(0x00ce_4a20, lifecycle::hkaskeletonmapper_copy_construct(Ptr, Ptr) -> Ptr))
        .with_method(
            &[Object(0x14), Word],
            &[],
            &[0x00ce_5310, 0x00ce_4ae0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_3f40, lifecycle::construct_empty_instance(Ptr, u8) -> Ptr))
        .with_method(&[Object(0x38), Word], &[], &[0x00cb_0a60], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cf_d450, lifecycle::hkpsimpleconstraintcontactmgr_construct(Ptr, u32) -> Ptr),
    )
    .family(&HAVOK)
    .with_method(&[Object(0xc), Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d0_1a60, lifecycle::hkp_collidable_bounding_volume_data_constructor(Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_method(&[Object(0x2c)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_4350, lifecycle::hk_semaphore_hk_semaphore(Ptr, u32, u32) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(4), Word, Word], &[], &[0x00fd_f0b4], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_65e0, lifecycle::physics_system_construct(Ptr) -> Ptr))
        .with_method(&[Object(0x44)], &[], &[0x00cb_0b80], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_6f50, lifecycle::hk_statistics_collector_constructor(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x14), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a2d0, lifecycle::construct_7(Ptr, u32, u8) -> Ptr))
        .with_method(
            &[Object(0x25), Word, Word],
            &[],
            &[0x00c9_3820, 0x00c9_3860],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_b180, lifecycle::construct_8(Ptr) -> Ptr))
        .with_method(&[Object(0x18)], &[], &[0x00d9_e860], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_07b0, lifecycle::hk_referenced_object_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
}

#[test]
fn construction_from_00d107d0() {
    Diff::new(entry!(0x00d1_07d0, lifecycle::hk_referenced_object_construct_2(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x10), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d1_e160, lifecycle::hkp_fixed_rigid_motion_construct(Ptr, Ptr, Ptr) -> Ptr),
    )
    .with_method(&[Object(0xc), Word, Word], &[], &[0x00d1_dfa0], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d1_f730, lifecycle::hkp_shape_phantom_construct(Ptr, u32, u32, u32) -> Ptr),
    )
    .with_method(
        &[Object(0x170), Word, Word, Word],
        &[],
        &[0x00c9_ea40],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d2_1410, lifecycle::hkp_shape_collection_constructor(Ptr, u32, u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_method(&[Object(0x19), Word, Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_1930, lifecycle::hkp_thin_box_motion_construct(Ptr, u32, u32) -> Ptr))
        .with_method(&[Object(0xc), Word, Word], &[], &[0x00d1_e690], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_6b50, lifecycle::hkptrisampledheightfieldbvtreeshape_construct(Ptr, Ptr, u8) -> Ptr)).with_method(&[Object(0x24), Word, Word], &[], &[0x00c9_0510], false).run().assert_same();
    Diff::new(entry!(0x00d2_cda0, lifecycle::hkcpujobthreadpool_initialize(Ptr) -> Ptr))
        .with_method(&[Object(0x30)], &[], &[0x00d8_7910, 0x00d0_4350], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_d380, lifecycle::hk_cpu_job_thread_pool_cinfo_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x20)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_f220, lifecycle::hkpmoppagent_construct(Ptr, u32) -> Ptr))
        .with_method(&[Object(4), Word], &[], &[0x00d2_f980], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d3_6b20, lifecycle::hkplistagent_construct(Ptr, u32, u32, Ptr, u32) -> Ptr),
    )
    .with_method(
        &[Object(0x1c), Word, Word, Object(4), Word],
        &[],
        &[0x00da_4430],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_66e0, lifecycle::construct_array_stream_writer(Ptr, u32, u32) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x14), Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_ff60, lifecycle::hkpprismaticconstraintdata_initialize(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0xb8)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_44f0, lifecycle::hkpmoppbvtreeshape_construct(Ptr, Ptr, Ptr) -> Ptr))
        .with_method(
            &[Object(0x38), Word, Word],
            &[],
            &[0x00d5_4490, 0x00c9_0510],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_0830, lifecycle::hk_oarchive_constructor(Ptr, Ptr, u8) -> Ptr))
        .with_method(&[Object(0x10), Word, Word], &[], &[0x00c9_0510], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_2ef0, lifecycle::hkp_world_viewer_base_construct(Ptr, Ptr, u8) -> Ptr))
        .with_method(&[Object(0x2c), Word, Word], &[], &[0x00dd_ccb0], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d6_3280, lifecycle::hkp_world_memory_viewer_construct(Ptr, u32, Ptr) -> Ptr),
    )
    .with_method(
        &[Object(0x2c), Word, Word],
        &[],
        &[0x00dd_ccb0, 0x00dd_f170],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_3c50, lifecycle::hkp_world_viewer_base_construct_2(Ptr, u32) -> Ptr))
        .with_method(&[Object(0x3c), Word], &[], &[0x00dd_ccb0], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d6_4260, lifecycle::hkpswepttransformdisplayviewer_construct(Ptr, u32) -> Ptr),
    )
    .with_method(&[Object(0x3c), Word], &[], &[0x00dd_ccb0], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d6_6430, lifecycle::hkp_phantom_display_viewer_construct(Ptr, Ptr) -> Ptr),
    )
    .with_method(&[Object(0x3c), Word], &[], &[0x00dd_ccb0], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d6_71f0, lifecycle::hkp_rigid_body_inertia_viewer_construct(Ptr, Ptr) -> Ptr),
    )
    .with_method(&[Object(0x48), Word], &[], &[0x00dd_ccb0], false)
    .run()
    .assert_same();
}

#[test]
fn construction_from_00d682d0() {
    Diff::new(
        entry!(0x00d6_82d0, lifecycle::hkp_toi_contact_point_viewer_construct(Ptr, u32) -> Ptr),
    )
    .with_method(&[Object(0x2c), Word], &[], &[0x00dd_ccb0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_8770, lifecycle::hkp_inactive_contact_point_viewer_construct(Ptr, Ptr) -> Ptr)).with_method(&[Object(0x2c), Word], &[], &[0x00de_29b0], false).run().assert_same();
    Diff::new(
        entry!(0x00d6_8840, lifecycle::hkp_active_contact_point_viewer_construct(Ptr, Ptr) -> Ptr),
    )
    .with_method(&[Object(0x2c), Word], &[], &[0x00de_29b0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d7_33e0, lifecycle::construct_9(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_73b0, lifecycle::hkclassmemberaccessor_initialize_field_4(Ptr, u32, u32) -> Ptr)).family(&HAVOK).with_method(&[Object(8), Word, Word], &[], &[], false).run().assert_same();
    Diff::new(entry!(0x00d8_73d0, lifecycle::hk_class_accessor_construct(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(8), Object(8)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_27d0, lifecycle::hkp_simple_contact_constraint_data_get_runtime_info(Ptr, u32, Ptr) -> Ptr)).family(&HAVOK).with_method(&[Word, Word, Object(8)], &[], &[], false).run().assert_same();
    Diff::new(entry!(0x00d9_3310, lifecycle::hkpcpuagentsectorjob_initialize(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_7010, lifecycle::hkp3_axis_sweep_construct(Ptr) -> Ptr))
        .with_method(&[Object(0x14)], &[], &[0x00cf_6d20], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_fb90, lifecycle::hkpdefaulttoiresourcemgr_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x10)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_2b90, lifecycle::hk_stack_tracer_constructor(Ptr) -> Ptr))
        .with_method(&[Object(0xc)], &[], &[0x00da_2840], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_cbd0, lifecycle::hkp_gskf_agent_construct(Ptr, u32, u32, u32) -> Ptr))
        .with_method(
            &[Object(0x34), Word, Word, Word],
            &[],
            &[0x00da_bf10],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00db_7ab0, lifecycle::hk_referenced_object_construct_3(Ptr, u32, u32, u32) -> Ptr),
    )
    .family(&HAVOK)
    .with_method(&[Object(0x18), Word, Word, Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00dc_1040, lifecycle::hkversionutil_construct(Ptr, u32, u32) -> Ptr))
        .with_method(&[Object(4), Word, Word], &[], &[0x00e0_3120], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_1680, lifecycle::hk_structure_layout_hk_structure_layout_ov2(Ptr, Ptr) -> Ptr)).family(&HAVOK).with_method(&[Object(4), Object(4)], &[], &[], false).run().assert_same();
    Diff::new(entry!(0x00dd_51a0, lifecycle::hkpmoppcompiler_construct(Ptr, Ptr) -> Ptr))
        .with_method(
            &[Object(0xc), Word],
            &[],
            &[0x00dd_5150, 0x00dd_5170],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_fb70, lifecycle::hkp_shape_display_builder_environment_constructor(Ptr) -> Ptr)).family(&HAVOK).with_method(&[Object(8)], &[], &[], false).run().assert_same();
    Diff::new(
        entry!(0x00dd_fb80, lifecycle::hkp_shape_display_builder_constructor(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_method(&[Object(0x14), Object(8)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00de_29b0, lifecycle::hkp_contact_point_viewer_construct(Ptr, u32, u32) -> Ptr),
    )
    .with_method(&[Object(0x34), Word, Word], &[], &[0x00dd_ccb0], true)
    .run()
    .assert_same();
    Diff::new(entry!(0x00de_3060, lifecycle::hkp_convex_radius_builder_construct(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x10), Object(4)], &[], &[], false)
        .run()
        .assert_same();
}

#[test]
fn construction_from_00df8910() {
    Diff::new(entry!(0x00df_8910, lifecycle::initialize_field_14(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x18), Object(1)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c850, lifecycle::hk_array_construct(Ptr, u32) -> Ptr))
        .with_method(&[Object(0x16c), Word], &[], &[0x00cd_2c50], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_f8d0, lifecycle::construct_10(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x34), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_fa90, lifecycle::construct_11(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x34), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_03d0, lifecycle::hk_array_construct_2(Ptr, u32) -> Ptr))
        .with_method(&[Object(0x16c), Word], &[], &[0x00cd_2c50], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_04f0, lifecycle::hk_array_construct_3(Ptr, u32) -> Ptr))
        .with_method(&[Object(0xdc), Word], &[], &[0x00cd_2c50], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1140, lifecycle::hkp_compressed_sampled_height_field_shape_get_triangle_flip_impl(Ptr, Ptr) -> Ptr)).family(&HAVOK).with_method(&[Object(0x70), Object(1)], &[], &[], false).run().assert_same();
    Diff::new(entry!(0x00e0_2ef0, lifecycle::hk_offset_only_stream_writer_constructor(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x10)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_f6e0, lifecycle::hkmonitorstreamanalyzer_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_2c80, lifecycle::hkgpmesh_initialize_field_4(Ptr, u32, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0xc), Word, Object(8)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_e9e0, lifecycle::hk_memory_resource_handle_constructor(Ptr) -> Ptr))
        .with_method(&[Object(0x1c)], &[], &[0x00cb_0a60], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_ea20, lifecycle::hkresourcehandle_construct(Ptr, u32) -> Ptr))
        .with_method(&[Object(0x10), Word], &[], &[0x00cb_0a70], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e2_eb70, lifecycle::hk_memory_resource_container_constructor(Ptr, u32) -> Ptr),
    )
    .with_method(&[Object(0x28), Word], &[], &[0x00cb_0b80], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e3_47c0, lifecycle::hk_string_ptr_construct(Ptr) -> Ptr))
        .with_method(&[Object(0x2c)], &[], &[0x00cb_0a60], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_4800, lifecycle::hk_string_ptr_construct_2(Ptr, u32) -> Ptr))
        .with_method(&[Object(0x10), Word], &[], &[0x00cb_0a70], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_f8e0, lifecycle::hkx_attribute_hkx_attribute(Ptr) -> Ptr))
        .with_method(&[Object(8)], &[], &[0x00cb_0a60], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_2550, lifecycle::hkpvehicleraycastwheelcollide_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_method(&[Object(0x20)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_5010, lifecycle::hkpprojectilegun_construct(Ptr, u32) -> Ptr))
        .with_method(&[Object(0x38), Word], &[], &[0x00e4_66a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_6660, lifecycle::hkp_first_person_gun_constructor(Ptr) -> Ptr))
        .with_method(&[Object(0x20)], &[], &[0x00cb_0b80], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e4_7400, lifecycle::hkp_linear_parametric_curve_is_closed_loop(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_method(&[Object(0x10), Object(1)], &[], &[], false)
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_00c66560() {
    Diff::new(entry!(0x00c6_6560, lifecycle::hk_memory_allocator_delete(Ptr, u32) -> Ptr))
        .with_method(&[Word, Word], &[], &[0x00cb_f1a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_8150, lifecycle::bhkworld_destruct_2(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(0x1c)], &[], &[0x00ec_5fce, 0x00fd_f058], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c6_a620,
        lifecycle::bhkworld_update_reference_owner_notify(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x28), Word], &[], &[0x0055_33f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_6010,
        lifecycle::bhkragdollcontroller_update_memory_deallocate(u32, Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Word, Object(0xc)], &[], &[0x00aa_4060], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c8_1550, lifecycle::destruct(Ptr)))
        .with_method(&[Object(4)], &[0x0126_7e60], &[0x00c6_c290], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_4c50, lifecycle::bhk_shape_destructor(Ptr)))
        .with_method(
            &[Object(4)],
            &[0x0126_80f8],
            &[0x00c8_76a0, 0x00c8_77b0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_5730, lifecycle::hk_memory_router_replace_instance(u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Word], &[0x0126_8108], &[0x00fd_f04c], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c8_6cb0,
        lifecycle::bhk_mouse_spring_action_destruct(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_8124],
        &[0x00c8_76a0, 0x00c8_6720],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c8_7c30, lifecycle::construct(Ptr) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(0xc)], &[], &[0x00a5_d3a0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_adf0, lifecycle::bhk_list_shape_destruct(Ptr)))
        .with_method(
            &[Object(4)],
            &[0x0126_81a0],
            &[0x00c8_76a0, 0x00cd_2de0],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c9_eb30,
        lifecycle::bhk_shape_phantom_destructor(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_8208],
        &[0x00c8_76a0, 0x00c9_f3b0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c9_eec0,
        lifecycle::bhk_simple_shape_phantom_destructor(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_822c],
        &[0x00c8_76a0, 0x00c9_eb30],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ca_0540,
        lifecycle::bhk_sphere_rep_shape_destructor(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_8274],
        &[0x00c8_76a0, 0x00c8_4c50],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ca_0660,
        lifecycle::bhk_sphere_shape_destructor(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_8280],
        &[0x00c8_76a0, 0x00c9_fb00],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ca_4490,
        lifecycle::hknitristripsshape_destruct(u32)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x9c)], &[], &[0x00aa_10f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ca_5290,
        lifecycle::bhk_packed_ni_tri_strips_shape_destructor(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_82d8],
        &[0x00c8_76a0, 0x00cd_2de0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ca_6590,
        lifecycle::bhk_ni_tri_strips_shape_destructor(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_82e4],
        &[0x00c8_76a0, 0x00cd_2de0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ca_9860,
        lifecycle::bhk_malleable_constraint_destruct(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_830c],
        &[0x00c8_76a0, 0x00c8_9640],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ca_a140,
        lifecycle::bhk_limited_hinge_constraint_destruct(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_8318],
        &[0x00c8_76a0, 0x00c8_9640],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_2d70, lifecycle::hk_rotation_is_ok(Ptr, u32) -> u32))
        .with_method(&[Word, Word], &[], &[0x00cd_4af0], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_00cb3c80() {
    Diff::new(entry!(
        0x00cb_3c80,
        lifecycle::hkp_world_operation_util_add_constraint_to_critical_locked_island(Ptr, Ptr)
    ))
    .with_method(&[Word, Word], &[], &[0x00d2_7ac0, 0x00d0_0960], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_78b0,
        lifecycle::bhk_multi_sphere_shape_destruct(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_83dc],
        &[0x00c8_76a0, 0x00ca_0540],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_83f0,
        lifecycle::bhk_orient_hinged_body_action_destructor(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_83e8],
        &[0x00c8_76a0, 0x00c8_6720],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_9900, lifecycle::destruct_3(u32)))
        .family(&HAVOK)
        .with_method(&[Object(4)], &[], &[0x0062_d4b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_b1c0,
        lifecycle::hkp_mouse_spring_action_entity_removed_callback(Ptr, u32)
    ))
    .with_method(&[Object(0x1c), Word], &[], &[0x00d2_b1f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_b930, lifecycle::hk_base_system_init_thread(u32) -> u32))
        .with_method(&[Word], &[], &[0x00c8_5730, 0x00cb_0db0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_c450, lifecycle::hk_memory_system_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_method(&[Word, Word], &[], &[0x00cb_bfe0], false).run().assert_same();
    Diff::new(entry!(
        0x00cb_c720,
        lifecycle::bhkliquidaction_destruct(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0xc)], &[], &[0x00b6_01a0, 0x00aa_10f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_c740,
        lifecycle::bhkliquidaction_destruct_2(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0xc)], &[], &[0x00b6_01a0, 0x00aa_10f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_d500,
        lifecycle::ni_t_map_delete_item(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Word, Object(0xc)], &[], &[0x00aa_4060], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cc_1970,
        lifecycle::bhk_extra_data_load_binary(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Word, Word], &[], &[0x00a7_b4a0, 0x00a6_4670], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cc_2ac0,
        lifecycle::bhk_spring_action_destruct(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_85ac],
        &[0x00c8_76a0, 0x00c8_a720],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cc_3270,
        lifecycle::bhk_motor_action_destruct(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_85b8],
        &[0x00c8_76a0, 0x00c8_6720],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cc_58c0,
        lifecycle::bhk_stiff_spring_constraint_destruct(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_85f4],
        &[0x00c8_76a0, 0x00c8_9640],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cc_7450,
        lifecycle::bhk_prismatic_constraint_destructor(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_8618],
        &[0x00c8_76a0, 0x00c8_9640],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cc_9c60,
        lifecycle::bhk_mopp_bv_tree_shape_destruct(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_8654],
        &[0x00c8_76a0, 0x00ca_4da0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cd_0c50, lifecycle::hk_leak_detect_allocator_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_method(&[Object(0x1c), Word], &[], &[0x00fd_f058, 0x00cb_f1a0], false).run().assert_same();
    Diff::new(entry!(
        0x00cd_2de0,
        lifecycle::bhk_shape_collection_destructor(Ptr)
    ))
    .with_method(
        &[Object(4)],
        &[0x0126_86d0],
        &[0x00c8_76a0, 0x00c8_4c50],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cd_a4b0, lifecycle::hka_pose_access_synced_pose_model_space(Ptr) -> u32))
        .with_method(&[Word], &[], &[0x00cd_a340, 0x00cd_9fe0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_a8d0, lifecycle::hka_pose_get_synced_pose_model_space(Ptr) -> u32))
        .with_method(&[Object(0x14)], &[], &[0x00cd_a340], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_00cdb0a0() {
    Diff::new(entry!(0x00cd_b0a0, lifecycle::hkapose_query_sync_local_space(Ptr) -> u32))
        .with_method(&[Word], &[], &[0x00cd_a690, 0x00cd_9fb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_b290, lifecycle::hka_pose_get_synced_pose_local_space(Ptr) -> u32))
        .with_method(&[Object(8)], &[], &[0x00cd_a690], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cd_b3e0,
        lifecycle::hka_ragdoll_rigid_body_controller_reinitialize(Ptr)
    ))
    .with_method(&[Object(0x30)], &[], &[0x00d6_b4b0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cd_f7a0,
        lifecycle::hkpmalleableconstraintdata_destruct(Ptr)
    ))
    .with_method(&[Object(0x10)], &[], &[0x00c9_05b0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ce_29e0,
        lifecycle::hkaskeletonmapper_destruct(Ptr)
    ))
    .with_method(&[Object(0x14)], &[], &[0x00ce_5370], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_45d0, lifecycle::construct_6(u32) -> u32))
        .with_method(&[Object(4)], &[], &[0x00d8_6220], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cf_6da0, lifecycle::hk_critical_section_hk_critical_section(Ptr, u32) -> Ptr),
    )
    .family(&HAVOK)
    .with_method(&[Word, Word], &[], &[0x00fd_f130], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_4370, lifecycle::hk_semaphore_destructor(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(4)], &[], &[0x00fd_f07c], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_4380, lifecycle::hk_semaphore_acquire(Ptr)))
        .family(&HAVOK)
        .with_method(&[Object(4)], &[], &[0x00fd_f1c8], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_4390,
        lifecycle::hk_semaphore_release(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_method(&[Object(4), Word], &[], &[0x00fd_f1b4], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_4400, lifecycle::hk_job_queue_lock_queue(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_method(&[Object(0x1c), Word], &[], &[0x00fd_f05c], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_8550, lifecycle::hkpaabbtreeworldmanager_clear(Ptr) -> u32))
        .with_method(&[Object(0x6d)], &[], &[0x00cb_1a60], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a270, lifecycle::invoke_field_10(Ptr, u32)))
        .with_method(&[Object(0x14), Object(0x14)], &[], &[0x00d9_7710], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_13e0,
        lifecycle::hkp_shape_collection_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .with_method(&[Word, Word, Word], &[], &[0x00c9_0360], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_b330, lifecycle::query_argument_2(u32, Ptr) -> u32))
        .with_method(&[Word, Object(4)], &[], &[0x00d6_1c10, 0x00d6_1840], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bd50, lifecycle::hk_stdio_stream_reader_tell(Ptr) -> i32))
        .family(&HAVOK)
        .with_method(&[Object(0x10)], &[], &[0x00ec_b562], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bf20, lifecycle::hk_stdio_stream_writer_tell(Ptr) -> i32))
        .family(&HAVOK)
        .with_method(&[Object(0xc)], &[], &[0x00ec_b562], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d2_cd80, lifecycle::hkcpujobthreadpool_query_semaphore_construct(Ptr) -> Ptr),
    )
    .with_method(&[Object(8)], &[], &[0x00d0_4350], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_3850,
        lifecycle::hkpconvexlistagent_update_machine_clear_and_destroy(Ptr, u32)
    ))
    .with_method(&[Object(0x88), Word], &[], &[0x00da_42b0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d3_67b0, lifecycle::update(Ptr)))
        .with_method(&[Object(0x30)], &[], &[0x00da_6fd0], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_00d368a0() {
    Diff::new(entry!(
        0x00d3_68a0,
        lifecycle::hkp_list_agent_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .with_method(
        &[Object(0x14), Object(0xc), Word],
        &[],
        &[0x00d9_7250],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_6920,
        lifecycle::hkp_shape_collection_agent_static_get_closest_points(u32, u32, u32, u32)
    ))
    .with_method(&[Word, Word, Word, Word], &[], &[0x00d3_47d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_6990,
        lifecycle::hkp_shape_collection_agent_static_get_penetrations(u32, u32, u32, u32)
    ))
    .with_method(&[Word, Word, Word, Word], &[], &[0x00d3_4790], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_78e0,
        lifecycle::hk_type_info_registry_register_type_info(Ptr, u32)
    ))
    .with_method(&[Object(0xc), Object(4)], &[], &[0x00d8_74d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_7c40, lifecycle::hk_vtable_class_registry_get_class_from_virtual_instance(Ptr, u32) -> u32)).with_method(&[Object(0xc), Object(4)], &[], &[0x00cb_1930], false).run().assert_same();
    Diff::new(entry!(0x00d4_8300, lifecycle::hk_string_ptr_query_field_4(Ptr, u32) -> Ptr))
        .with_method(&[Object(8), Word], &[], &[0x00cb_0a70], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d5_e940,
        lifecycle::hksolverallocator_destruct(Ptr)
    ))
    .with_method(&[Object(0x128)], &[], &[0x00fd_f058, 0x00cb_f1a0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_ed80,
        lifecycle::invoke(Ptr, u32, u32, u32, u32)
    ))
    .with_method(&[Word, Word, Word, Word, Word], &[], &[0x00d5_ecc0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_fb70,
        lifecycle::hk_free_list_allocator_set_memory_soft_limit(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_method(
        &[Object(0xa98), Word],
        &[],
        &[0x00fd_f05c, 0x00fd_f100],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_0590, lifecycle::hk_oarchive_destructor(Ptr)))
        .with_method(&[Object(0xc)], &[], &[0x00c9_05b0], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d6_0d10, lifecycle::hk_process_handler_query_oarchive_write_32(u32, u32) -> u32),
    )
    .with_method(
        &[Object(0x14), Word],
        &[],
        &[0x00d6_0940, 0x00d6_05d0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_2fe0, lifecycle::hkp_world_viewer_base_destruct(Ptr) -> u32))
        .with_method(&[Object(0x24)], &[], &[0x00dd_cc60], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_3340,
        lifecycle::hkpworldmemoryviewer_destruct(Ptr)
    ))
    .with_method(&[Object(0x2c)], &[], &[0x00dd_f240, 0x00dd_cc60], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_9a20, lifecycle::construct_one_geometry_drawer(Ptr) -> Ptr))
        .with_method(&[Object(0xd4)], &[], &[0x00de_4470, 0x00de_4a80], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_73f0, lifecycle::hk_class_member_query_member_get_struct_class(u32, u32) -> u32)).with_method(&[Object(8), Word], &[], &[0x00d8_6910, 0x00d8_73b0], false).run().assert_same();
    Diff::new(entry!(
        0x00d8_7bf0,
        lifecycle::hkpconstraintcollisionfilter_destruct(Ptr)
    ))
    .with_method(&[Object(0x44)], &[], &[0x00de_f160], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d9_7050,
        lifecycle::hkp_broad_phase_lock_implementation(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x14)], &[], &[0x00fd_f05c], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d9_7060,
        lifecycle::hkp_broad_phase_unlock_implementation(Ptr)
    ))
    .family(&HAVOK)
    .with_method(&[Object(0x14)], &[], &[0x00fd_f100], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_3400,
        lifecycle::hk_cpu_mopp_aabb_query_job_update_job_type_register(u32)
    ))
    .with_method(
        &[Word],
        &[
            0x0126_9af0,
            0x0126_9af4,
            0x0126_9af8,
            0x0126_9afc,
            0x0126_9b00,
            0x0126_9b04,
            0x0126_9b08,
        ],
        &[0x00d0_44c0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_3480,
        lifecycle::hk_cpu_shape_ray_cast_job_update_job_type_register(u32)
    ))
    .with_method(
        &[Word],
        &[
            0x0126_9ad0,
            0x0126_9ad4,
            0x0126_9ad8,
            0x0126_9adc,
            0x0126_9ae0,
            0x0126_9ae4,
            0x0126_9ae8,
            0x0126_9aec,
        ],
        &[0x00d0_44c0],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_00db7c90() {
    Diff::new(entry!(0x00db_7c90, lifecycle::hkversionpatchmanager_query_uid_version(Ptr, u32, u32) -> u32)).with_method(&[Object(0xc), Word, Word], &[], &[0x00db_7c70], false).run().assert_same();
    Diff::new(entry!(0x00db_7d40, lifecycle::hkversionpatchmanager_query_uid_class_name(Ptr, u32, u32) -> u32)).with_method(&[Object(0xc), Word, Word], &[], &[0x00db_7cf0], false).run().assert_same();
    Diff::new(entry!(
        0x00db_c6e0,
        lifecycle::destroy_binary_packfile_writer(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x00db_df60], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00dc_c130, lifecycle::hk_istream_construct(u32, u32) -> u32))
        .with_method(&[Object(0xc), Word], &[], &[0x00c9_0510], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_9130, lifecycle::hk_i_archive_construct(u32, u32, u32) -> u32))
        .with_method(&[Object(0x10), Word, Word], &[], &[0x00c9_0510], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dd_cb50,
        lifecycle::hk_debug_display_process_dtor(Ptr)
    ))
    .with_method(&[Object(0x24)], &[0x0126_81e0], &[0x00c9_9590], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dd_f050,
        lifecycle::hkstreamstatisticscollector_clear(Ptr)
    ))
    .with_method(&[Object(0x24)], &[], &[0x00cb_1a60], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b490,
        lifecycle::hk_memory_resource_handle_external_link_cleanup_loaded_object(Ptr)
    ))
    .with_method(&[Object(8)], &[], &[0x00cb_0c00], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_dab0, lifecycle::query_field_4(Ptr) -> u32))
        .with_method(&[Object(8)], &[], &[0x00cb_0c00], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_4ea0, lifecycle::hk_object_resource_get_contents_type_name(Ptr) -> u32),
    )
    .with_method(&[Object(0x10)], &[], &[0x00d4_6d40], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_bf20, lifecycle::hk_monitor_stream_string_map_string_map(Ptr) -> Ptr))
        .with_method(&[Object(0xc)], &[], &[0x00cb_0a60], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_bf30, lifecycle::hkmonitorstreamanalyzer_query_field_8(Ptr, u32) -> Ptr),
    )
    .with_method(&[Object(0xc), Word], &[], &[0x00cb_0a70], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e3_f900, lifecycle::query(u32, u32) -> u32))
        .with_method(&[Word, Word], &[], &[0x00cb_0a70], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e4_1ef0,
        lifecycle::hkp_vehicle_ray_cast_wheel_collide_add_to_world(Ptr, u32)
    ))
    .with_method(&[Object(0x14), Word], &[], &[0x00c9_36a0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_68b0, lifecycle::hk_array_construct_4(Ptr) -> u32))
        .with_method(&[Object(0x40)], &[], &[0x00cb_fba0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_90d0, lifecycle::destruct_5(Ptr)))
        .with_method(&[Object(0x20)], &[], &[0x00c9_05b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_a540, lifecycle::query_find_path(Ptr, u32, u32) -> u32))
        .with_method(&[Object(0x18), Word, Word], &[], &[0x00e3_ed00], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_af60, lifecycle::construct_12(Ptr) -> u32))
        .with_method(&[Object(0x18)], &[], &[0x00cb_0a60], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_af80, lifecycle::construct_13(Ptr, u32) -> u32))
        .with_method(&[Object(0x18), Word], &[], &[0x00cb_0a70], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_e400, lifecycle::hk_array_construct_5(Ptr) -> u32))
        .with_method(&[Object(0x10)], &[], &[0x00cb_0a60], false)
        .run()
        .assert_same();
}

#[test]
fn globals_from_00c85760() {
    Diff::new(entry!(0x00c8_5760, lifecycle::hk_memory_router_get_instance_ptr() -> u32))
        .family(&HAVOK)
        .with_method(&[], &[0x0126_8108], &[0x00fd_f044], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_1420, lifecycle::hk_process_register_util_register_all_common_processes() -> u32)).with_method(&[], &[], &[0x00dd_cbc0, 0x00dd_c1a0, 0x00dd_b750], false).run().assert_same();
    Diff::new(entry!(
        0x00d6_3400,
        lifecycle::hkp_world_memory_viewer_register_viewer()
    ))
    .with_method(&[], &[0x0126_8fc8, 0x0126_9cd0], &[0x00dd_9380], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_4630,
        lifecycle::hkp_swept_transform_display_viewer_register_viewer()
    ))
    .with_method(&[], &[0x0126_8fd0, 0x0126_9cd0], &[0x00dd_9380], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_6c90,
        lifecycle::hkp_mouse_picking_viewer_register_viewer()
    ))
    .with_method(&[], &[0x0126_8ff8, 0x0126_9cd0], &[0x00dd_9380], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_7e10,
        lifecycle::hkp_toi_count_viewer_register_viewer()
    ))
    .with_method(&[], &[0x0126_9000, 0x0126_9cd0], &[0x00dd_9380], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_86f0,
        lifecycle::hkp_toi_contact_point_viewer_register_viewer()
    ))
    .with_method(&[], &[0x0126_9004, 0x0126_9cd0], &[0x00dd_9380], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_88d0,
        lifecycle::hkp_active_contact_point_viewer_register_viewer()
    ))
    .with_method(&[], &[0x0126_900c, 0x0126_9cd0], &[0x00dd_9380], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dd_c1a0,
        lifecycle::hk_statistics_process_register_process()
    ))
    .with_method(&[], &[0x0126_9cd0, 0x0126_9cd8], &[0x00dd_9380], false)
    .run()
    .assert_same();
}
