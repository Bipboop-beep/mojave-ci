use super::*;
use engine_typed::havok::{methods, HAVOK};

#[test]
fn writes_from_0056e6f0() {
    Diff::new(entry!(0x0056_e6f0, methods::bhkrefobject_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Global(0x0126_80f8), Sample(4)),
                Answer(0x004b_5120, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c6_6210,
        methods::bhk_world_reset_step_accumulators()
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_77c8), Sample(0)),
            Set32(Global(0x0126_77c4), Sample(1)),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c6_6250,
        methods::bhkworld_set_m_u_flags(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xe),
            Set16(Member(0, 0xc), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_4df0,
        methods::bhk_shape_copy_members(Ptr, Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 0x14),
            Region(1, 0x14),
            Answer(0x00c8_7600, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_6480,
        methods::hkp_motion_set_mass_inv(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0xd0)]], true)
    .run()
    .assert_same();
    Diff::new(entry!(0x00c9_0410, methods::set_lock_mode(u32)))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0)]),
                Region(1, 0xc),
                Set32(Global(0x0126_81d4), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c9_95f0,
        methods::hkdebugdisplay_update_enter_critical_section(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x18),
            Answer(0x00fd_f05c, &[Sample(2)]),
            Answer(0x00fd_f100, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c9_cce0, methods::hkp_entity_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x218),
                Set32(Global(0x0101_6248), Sample(4)),
                Set32(Global(0x0102_31a8), Sample(6)),
                Set16(Member(0, 0xb0), Zero),
                Set16(Member(0, 0xb2), Zero),
                Set8(Member(0, 0xde), Zero),
                Set8(Member(0, 0xdf), Zero),
                Set16(Member(0, 0xdc), Zero),
                Set16(Member(0, 0x204), Zero),
                Set16(Member(0, 0x206), Zero),
                Set16(Member(0, 0x20c), Zero),
                Set16(Member(0, 0x20e), Zero),
                Set8(Member(0, 0xd1), Zero),
                Set16(Member(0, 0xa8), Zero),
                Answer(0x00cd_2ce0, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_ea90, methods::hkpshapephantom_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xa4),
                Set8(Member(0, 0x20), Zero),
                Answer(0x00cd_2ce0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_9aa0, methods::ahkp_malleable_constraint_data_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set16(Member(0, 6), Zero),
                Set16(Member(0, 0x10), Zero),
                Set32(Global(0x0101_3ea4), Sample(7)),
                Answer(0x00d2_1ce0, &[Sample(6)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_0a60, methods::hk_string_ptr_hk_string_ptr(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x0126_8358), Sample(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_2ff0,
        methods::bhk_rigid_body_t_destructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set32(Global(0x0126_83c0), Sample(3)),
            Answer(0x00c8_da40, &[Sample(2)]),
            Answer(0x00c8_e9c0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_b1b0,
        methods::hkp_mouse_spring_action_set_max_relative_force(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x4c)]], true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_d960,
        methods::initialize_globals_callback_word()
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[]), Set32(Global(0x0126_8430), Sample(0))]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cc_39b0,
        methods::bhk_dashpot_action_destructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set32(Global(0x0126_85c4), Sample(3)),
            Answer(0x00c8_76a0, &[Sample(2)]),
            Answer(0x00c8_a720, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cc_5e60,
        methods::bhk_ragdoll_limits_constraint_destructor(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set32(Global(0x0126_8600), Sample(3)),
            Answer(0x00c8_76a0, &[Sample(2)]),
            Answer(0x00c8_9640, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00cc66b0() {
    Diff::new(entry!(
        0x00cc_66b0,
        methods::bhk_ragdoll_constraint_destruct(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 4),
            Set32(Global(0x0126_860c), Sample(3)),
            Answer(0x00c8_76a0, &[Sample(2)]),
            Answer(0x00c8_9640, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00cd_2d80, methods::hkp_collidable_hkp_collidable(Ptr, u32, u32, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x50),
            Set8(Member(0, 0x10), Zero),
            Set8(Member(0, 0x1a), Zero),
            Set8(Member(0, 0x18), Zero),
            Set8(Member(0, 0x19), Zero),
            Set32(Global(0x0101_2054), Sample(15)),
            Set8(Member(0, 0x11), Zero),
            Set16(Member(0, 0x12), Zero),
            Answer(0x00d0_1a60, &[Sample(14)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cd_3f90, methods::construct(u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Global(0x0101_3970), Sample(1)),
                Set16(Member(0, 6), Zero),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_8160, methods::hkp_sphere_shape_construct(Ptr, f32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set16(Member(0, 6), Zero),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_8a10, methods::hka_foot_placement_ik_solver_input_input(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x85),
                Set32(Global(0x0101_df44), Sample(1)),
                Set8(Member(0, 0x60), Zero),
                Set8(Member(0, 0x84), Zero),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cf_0930,
        methods::bhk_stream_swap_hk_array(u32, i32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), At(2)]),
            Region(2, 0xc),
            Answer(0x00a6_2150, &[Sample(3), Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_1480,
        methods::hk_swept_transform_util_set_time_information(f32, f32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2, 0x60)]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_43b0, methods::construct_2(u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1d),
                Set32(Global(0x010c_b790), Sample(1)),
                Set16(Member(0, 6), Zero),
                Set32(Global(0x0108_cb00), Sample(4)),
                Set8(Member(0, 8), Zero),
                Set32(Global(0x0103_0ff0), Sample(8)),
                Set8(Member(0, 0x1c), Zero),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_6d20, methods::set_offset(Ptr)))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0)]), Region(0, 6), Set16(Member(0, 4), Zero)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_87c0, methods::hkp_simulation_construct(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x2c),
                Set16(Member(0, 6), Zero),
                Set32(Global(0x0101_2054), Sample(5)),
                Set32(Global(0x0101_41cc), Sample(7)),
                Set8(Member(0, 0x10), Zero),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d0_2220, methods::hkpmultithreadedsimulation_get_offset(u32, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), At(2)]),
            Region(1, 0x4c),
            Region(3, 4),
            Region(2, 0x4c),
            Region(5, 4),
            Region(4, 0xd8),
            Region(6, 0xd8),
            Region(0, 1),
            Set32(Member(1, 0x48), At(3)),
            Set32(Member(3, 0), At(4)),
            Set32(Member(2, 0x48), At(5)),
            Set32(Member(5, 0), At(6)),
            Set8(Member(0, 0), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_7100,
        methods::hkp_simulation_island_add_callback_request(Ptr, Ptr, u8)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), Zero]),
            Region(1, 0x34),
            Region(3, 0x13),
            Set32(Member(1, 0x30), At(3)),
            Set8(Member(3, 0x12), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_8390, methods::get_offset_2(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x3c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_83a0, methods::initialize_offset_2(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x3c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_ad90, methods::set_offset_3(Ptr, u8)))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Zero]),
                Region(0, 0x21),
                Set8(Member(0, 0x20), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_b230,
        methods::hkp_default_world_maintenance_mgr_init(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0xc),
            Region(1, 0xc),
            Region(3, 0x1c),
            Set32(Member(1, 8), At(3)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00d0b250() {
    Diff::new(entry!(0x00d0_b250, methods::hkpdefaultworldmaintenancemgr_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set32(Global(0x010c_d368), Sample(1)),
                Set16(Member(0, 6), Zero),
                Set32(Global(0x010c_d364), Sample(4)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_bc60, methods::hkpcontinuoussimulation_get_step(Ptr, Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), At(2)]),
                Region(1, 0xd8),
                Region(2, 0xd8),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d1_e810,
        methods::hkp_box_motion_set_inertia_inv_local(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x2c), Region(0, 0xd0)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_b3b0, methods::hk_default_error_is_enabled(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 1),
                Set8(Member(1, 0), Zero),
                Answer(0x00cb_1930, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_b640, methods::hkdefaulterror_construct(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x28),
                Region(8, 0x14),
                Set16(Member(0, 6), Zero),
                Answer(0x00c8_5750, &[At(8)]),
                Answer(0x00cb_1fe0, &[Sample(10)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d2_bb10, methods::hk_buffered_stream_reader_mark_supported(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x1c),
            Region(1, 1),
            Set8(Member(1, 0), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_bb20, methods::hk_buffered_stream_reader_set_mark(Ptr, u32) -> bool))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x24)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bbd0, methods::construct_buffer_00d2bbd0(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(2, 0x14),
                Region(0, 0x18),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c8_5620, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bd60, methods::hkstdiostreamreader_construct(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x11),
                Set16(Member(0, 6), Zero),
                Set8(Member(0, 0x10), Zero),
                Answer(0x00ec_9a47, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_be30, methods::hkstdiostreamwriter_initialize(Ptr, Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Answer(0x00ec_9a47, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bed0, methods::hk_stdio_stream_writer_is_ok(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 1),
                Set8(Member(1, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_2b70, methods::hkpconvexlistagent3_update_predicate_create(u32, u32, Ptr) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,0xc), Set8(Member(2,0xb),Zero), Answer(0x00d4_18d0, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_90a0, methods::update_fill_from_shape(u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), At(2)]),
                Region(0, 8),
                Region(3, 4),
                Region(1, 3),
                Region(2, 6),
                Set32(Member(0, 4), At(3)),
                Set8(Member(1, 2), Zero),
                Set16(Member(2, 2), Zero),
                Set16(Member(2, 0), Zero),
                Set16(Member(2, 4), Zero),
                Answer(0x00cd_72a0, &[Sample(9)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_6c80, methods::memory_track_stream_reader_skip(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x10)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_6ca0, methods::memory_track_stream_reader_is_ok(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(2, 0x10),
                Region(1, 1),
                Set32(Member(0, 8), At(2)),
                Set8(Member(1, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_d340, methods::hkp_spring_action_construct(Ptr, u32, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x5e),
                Set32(Global(0x0101_3974), Sample(7)),
                Set32(Global(0x0101_e2bc), Sample(9)),
                Set8(Member(0, 0x5c), Zero),
                Set8(Member(0, 0x5d), Zero),
                Answer(0x00cf_4d80, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00d4de80() {
    Diff::new(entry!(
        0x00d4_de80,
        methods::hkp_breakable_constraint_data_get_runtime_info(Ptr, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(0, 0x20),
            Region(2, 8),
            Set16(Member(0, 0x1e), Zero),
            Set16(Member(0, 0x1c), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_3d90, methods::hkp_ball_socket_chain_data_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Global(0x0101_8180), Sample(1)),
                Set16(Member(0, 6), Zero),
                Set16(Member(0, 0xc), Zero),
                Set32(Global(0x010d_0c80), Sample(11)),
                Set32(Global(0x0101_e2bc), Sample(13)),
                Answer(0x00d2_1ce0, &[Sample(15)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_9710, methods::hkpconvexverticesshape_construct(Ptr, f32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x64),
                Set16(Member(0, 6), Zero),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d5_e8c0,
        methods::hk_solver_allocator_get_memory_statistics(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(0, 0x18), Region(1, 0x10)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_e8f0,
        methods::hk_solver_allocator_reset_peak_memory_statistics(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x18)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_e960,
        methods::hk_solver_allocator_set_buffer(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x24),
            Answer(0x00fd_f05c, &[Sample(3)]),
            Answer(0x00fd_f100, &[Sample(10)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_23a0, methods::initialize(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 4),
                Answer(0x00d6_1c10, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_2e60,
        methods::hkp_welding_viewer_register_viewer()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_9cd0), Sample(0)),
            Set32(Global(0x0126_8fbc), Sample(2)),
            Answer(0x00dd_9380, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_3000,
        methods::hkp_world_snapshot_viewer_register_viewer()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_9cd0), Sample(0)),
            Set32(Global(0x0126_8fc4), Sample(2)),
            Set32(Global(0x0126_8fc0), Sample(4)),
            Answer(0x00dd_9380, &[Sample(1), Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_3da0,
        methods::hkp_vehicle_viewer_register_viewer()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_9cd0), Sample(0)),
            Set32(Global(0x0126_8fcc), Sample(2)),
            Answer(0x00dd_9380, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_51c0,
        methods::hkp_simulation_island_viewer_register_viewer()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_9cd0), Sample(0)),
            Set32(Global(0x0126_8fdc), Sample(2)),
            Answer(0x00dd_9380, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_5950, methods::hkpshapedisplayviewer_initialize_globals() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0126_9cd0), Sample(0)),
                Set32(Global(0x0126_8fe0), Sample(2)),
                Answer(0x00dd_9380, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_6af0,
        methods::hk_process_factory_initialize_globals()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_9cd0), Sample(0)),
            Set32(Global(0x0126_8ff0), Sample(2)),
            Answer(0x00dd_9380, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_6b90, methods::hkp_mouse_picking_viewer_construct(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x34),
                Set32(Global(0x0101_3974), Sample(3)),
                Answer(0x00dd_ccb0, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_7ce0, methods::hkp_toi_count_viewer_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x40),
                Region(12, 0x14),
                Answer(0x00dd_ccb0, &[Sample(2)]),
                Answer(0x00c8_5750, &[At(12)]),
                Answer(0x00cb_1fe0, &[Sample(14)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_8800,
        methods::hkp_inactive_contact_point_viewer_register_viewer()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_9cd0), Sample(0)),
            Set32(Global(0x0126_9008), Sample(2)),
            Answer(0x00dd_9380, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00d68b90() {
    Diff::new(entry!(0x00d6_8b90, methods::hkpconvexradiusviewer_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x44),
                Set32(Global(0x0126_9018), Sample(3)),
                Set32(Global(0x0126_9014), Sample(4)),
                Answer(0x00dd_ccb0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_8e40,
        methods::hkp_convex_radius_viewer_register_viewer()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_9cd0), Sample(0)),
            Set32(Global(0x0126_9010), Sample(2)),
            Answer(0x00dd_9380, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_9a00, methods::register_viewer()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Set32(Global(0x0126_9cd0), Sample(0)),
                Set32(Global(0x0126_901c), Sample(2)),
                Answer(0x00dd_9380, &[Sample(1)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_a850,
        methods::hkp_midphase_viewer_register_viewer()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_9cd0), Sample(0)),
            Set32(Global(0x0126_9024), Sample(2)),
            Answer(0x00dd_9380, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_ad40,
        methods::hkp_broadphase_viewer_register_viewer()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_9cd0), Sample(0)),
            Set32(Global(0x0126_9028), Sample(2)),
            Answer(0x00dd_9380, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d8_6220, methods::construct_6(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Global(0x010c_b790), Sample(1)),
                Set16(Member(0, 6), Zero),
                Set8(Member(0, 8), Zero),
                Set32(Global(0x0108_cb00), Sample(5)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d8_7130,
        methods::hkclassmemberaccessor_initialize_offset(Ptr, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(2, 0x14),
            Region(0, 8),
            Set16(Member(2, 0x12), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d8_71e0, methods::hk_class_member_accessor_is_ok(Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 4),
                Region(1, 1),
                Set8(Member(1, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_74b0, methods::hk_cached_hash_map_is_valid(Ptr, Ptr, i32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xc),
                Region(1, 1),
                Set8(Member(1, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d9_3330,
        methods::hkp_deferred_constraint_owner_add_constraint_to_critical_locked_island(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x20)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d9_3340,
        methods::hkp_deferred_constraint_owner_remove_constraint_from_critical_locked_island(
            Ptr, u32
        )
    ))
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x20)]], false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d9_79c0, methods::hkp_kd_tree_collidable_raycaster_has_hit(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x14),
            Region(2, 0x54),
            Region(1, 1),
            Set32(Member(0, 0x10), At(2)),
            Set8(Member(1, 0), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00da_2db0, methods::hk_bsd_socket_is_ok(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x24),
                Region(1, 1),
                Set8(Member(1, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_2eb0, methods::is_digit_00da2eb0(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 1),
                Set8(Member(1, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_7870, methods::hkcrc32streamwriter_construct(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set16(Member(0, 6), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_1670, methods::hk_structure_layout_hk_structure_layout(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x011b_7b88), Sample(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn writes_from_00dc9e70() {
    Diff::new(entry!(0x00dc_9e70, methods::clear(u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(7, 0x14),
                Answer(0x00c8_5750, &[At(7)]),
                Answer(0x00cb_1fe0, &[Sample(9)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_6ea0, methods::object_get_2(Ptr, Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1), At(2)]),
                Region(1, 4),
                Region(2, 4),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_70f0, methods::object_get_3(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_a690, methods::hk_o_archive_construct(u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00d6_0b40, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_abe0, methods::hk_i_archive_construct_3(u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00dd_9130, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dd_b750,
        methods::hk_inspect_process_register_process()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_9cd0), Sample(0)),
            Set32(Global(0x0126_9cd4), Sample(2)),
            Answer(0x00dd_9380, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00dd_cbc0,
        methods::hk_debug_display_process_register_process()
    ))
    .with_paths(
        &[&[
            Arguments(&[]),
            Set32(Global(0x0126_9cd0), Sample(0)),
            Set32(Global(0x0126_9cdc), Sample(2)),
            Answer(0x00dd_9380, &[Sample(1)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00de_3050, methods::hkp_convex_radius_builder_construct(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Set32(Global(0x0101_7d00), Sample(1)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_4470, methods::hkp_constraint_viewer_construct(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Global(0x0101_622c), Sample(2)),
                Set32(Global(0x0101_6264), Sample(5)),
                Set32(Global(0x0101_6248), Sample(9)),
                Answer(0x00e1_0a00, &[Sample(1)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_47d0, methods::set_scale(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x20)]], true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_25d0,
        methods::update_prepare_body(u32, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), Sample(2)]),
            Region(1, 0x34),
            Region(4, 0x13),
            Set32(Member(1, 0x30), At(4)),
            Set8(Member(4, 0x12), Zero),
            Answer(0x00cb_3c80, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_6a40, methods::initialize_step_2(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(2, 0x18),
                Region(1, 1),
                Set32(Member(0, 8), At(2)),
                Set8(Member(1, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_6b30, methods::initialize_2(Ptr, Ptr, Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 1),
                Set8(Member(1, 0), Zero),
                Answer(0x00df_6a60, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_7210, methods::initialize_offset_3(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 0x18),
                Region(1, 1),
                Set32(Member(0, 0x10), At(2)),
                Set8(Member(1, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_59a0, methods::hk_memory_stream_reader_is_ok(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(1, 1),
                Set8(Member(1, 0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_59c0, methods::hk_memory_stream_reader_mark_supported(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x14),
            Region(1, 1),
            Set8(Member(1, 0), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn writes_from_00e06490() {
    Diff::new(entry!(
        0x00e0_6490,
        methods::hkp_mopp_code_generator_resize(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x14),
            Region(2, 0x14),
            Region(8, 0x14),
            Answer(0x00c8_5750, &[At(2), At(8)]),
            Answer(0x00c8_5690, &[Sample(4)]),
            Answer(0x00cb_1280, &[Sample(5)]),
            Answer(0x00cb_1260, &[Sample(7)]),
            Answer(0x00c8_56c0, &[Sample(10)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_65f0, methods::hkp_mopp_code_generator_constructor(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Region(7, 0x14),
                Set16(Member(0, 6), Zero),
                Answer(0x00c8_5750, &[At(7)]),
                Answer(0x00c8_5690, &[Sample(9)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_c320, methods::hk_monitor_stream_frame_info_hk_monitor_stream_frame_info(Ptr) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x24)]], true).run().assert_same();
    Diff::new(entry!(0x00e3_6b20, methods::construct_21(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Set32(Global(0x0104_da4c), Sample(1)),
                Set16(Member(0, 6), Zero),
                Set16(Member(0, 0x22), Zero),
                Set8(Member(0, 8), Zero),
                Set8(Member(0, 9), Zero),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e3_b720,
        methods::powered_chain_get_constraint_info(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[Arguments(&[At(0), At(1)]), Region(1, 0x18), Region(0, 0x20)]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_b770,
        methods::powered_chain_get_runtime_info(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(0, 0x20),
            Region(2, 8),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e3_e380, methods::hkxvertexbuffer_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00e3_df50, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_28d0, methods::add_vehicle(Ptr, Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x20),
                Region(3, 0x21),
                Region(0, 0x16),
                Set32(Member(1, 0x1c), At(3)),
                Set8(Member(3, 0x20), Zero),
                Set16(Member(0, 0x14), Zero),
                Answer(0x00e4_26f0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_28f0, methods::remove_vehicle(Ptr, Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x20),
                Region(3, 0x21),
                Region(0, 0x16),
                Set32(Member(1, 0x1c), At(3)),
                Set8(Member(3, 0x20), Zero),
                Set16(Member(0, 0x14), Zero),
                Answer(0x00e4_26b0, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_4fc0, methods::hkpprojectilegun_construct(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x40),
                Set32(Global(0x0101_7870), Sample(4)),
                Answer(0x00e4_6660, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e4_50b0,
        methods::hkpprojectilegun_set_offset_2(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xd),
            Set8(Member(0, 0xc), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e4_5150, methods::hkp_mounted_ball_gun_hkp_mounted_ball_gun(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x70),
            Set8(Member(0, 8), Zero),
            Set32(Global(0x0101_1d78), Sample(6)),
            Set32(Global(0x0101_6410), Sample(7)),
            Answer(0x00e4_6f90, &[Sample(2)]),
            Answer(0x00cb_0c10, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e6_07c0, methods::construct_25(Ptr, f32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x18),
                Set16(Member(0, 6), Zero),
            ]],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00c66260() {
    Diff::new(entry!(
        0x00c6_6260,
        methods::bhkworld_initialize_step(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x10),
                Region(0, 0xe),
                Set32(Member(1, 0xc), Bits(1)),
                Set16(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x10),
                Region(0, 0xe),
                Set32(Member(1, 0xc), Zero),
                Set16(Member(0, 0xc), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c6_6420, methods::hkp_collidable_collidable_filter_delete(Ptr, u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Answer(0x00aa_4060, &[Sample(3)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 4)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c6_6450, methods::hkp_ray_collidable_filter_delete(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x00aa_4060, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_6480, methods::hkp_shape_collection_filter_delete(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x00aa_4060, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_64b0, methods::hkp_ray_shape_collection_filter_delete(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x00aa_4060, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_64e0, methods::hkp_broad_phase_cast_collector_delete(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x00aa_4060, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_6600, methods::bhk_on_startup_callback_delete(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x00aa_4060, &[Sample(3)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_6fb0, methods::bhk_pick_data_get_ni_av_object(Ptr) -> Ptr))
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
                    Answer(0x00c7_fa90, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c6_7130,
        methods::bhkworld_invoke_sp_world_object(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(1, 0x10),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5d20, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c6_7240,
        methods::bhkworld_invoke_sp_world_object_3(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(1, 0x10),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5ce0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c7_48b0, methods::initialize_offset(u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x198),
                    Set32(Member(0, 0x194), Zero),
                    Set8(Member(0, 0x181), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x198),
                    Set32(Member(0, 0x194), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c7_4e70, methods::hka_raycast_interface_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x00aa_4060, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(
        entry!(0x00c7_61f0, methods::bhkragdollcontroller_initialize_offset(Ptr, Ptr) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xe9),
                Region(1, 1),
                Set8(Member(0, 0xe8), Bits(5)),
                Set8(Member(1, 0), Zero),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xe9),
                Region(1, 1),
                Set8(Member(0, 0xe8), Bits(0x85)),
                Set8(Member(1, 0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c7_6320, methods::bhkragdollcontroller_get_offset(Ptr) -> u32))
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
                    Region(0, 0x4c),
                    Region(1, 0xc),
                    Region(2, 4),
                    Set32(Member(0, 0x48), At(1)),
                    Set32(Member(1, 8), At(2)),
                    Set32(Member(2, 0), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4c),
                    Region(1, 0xc),
                    Region(2, 4),
                    Region(3, 0xc),
                    Set32(Member(0, 0x48), At(1)),
                    Set32(Member(1, 8), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x4c),
                    Region(1, 0xc),
                    Region(2, 4),
                    Region(3, 0xc),
                    Region(4, 0x354),
                    Set32(Member(0, 0x48), At(1)),
                    Set32(Member(1, 8), At(2)),
                    Set32(Member(2, 0), At(3)),
                    Set32(Member(3, 8), At(4)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c7_a8b0, methods::bhk_ragdoll_share_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00c7_6240, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00c7_6240, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00c7_be90, methods::bhkragdollcontroller_allocate() -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Region(0, 0xc),
                    Answer(0x00aa_3e40, &[At(0)]),
                ],
                &[Arguments(&[]), Answer(0x00aa_3e40, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00c7f9e0() {
    Diff::new(entry!(0x00c7_f9e0, methods::bhkutilfunctions_construct(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8188), Sample(5)),
                    Set32(Global(0x0126_85f4), Sample(7)),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c8_9dd0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8188), Sample(5)),
                    Set32(Global(0x0126_85f4), Sample(7)),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c8_9dd0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c7_fa70, methods::bhk_stiff_spring_constraint_scalar_deleting_destructor(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cc_58c0, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cc_58c0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00c8_4dc0, methods::bhk_shape_is_equal(Ptr, Ptr) -> bool))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero]), Answer(0x00ba_87d0, &[Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x14),
                    Region(0, 0x14),
                    Answer(0x00ba_87d0, &[Bits(0x80)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_4e50, methods::bhk_shape_link(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Set32(Member(0, 8), At(2)),
                    Answer(0x00c8_7c90, &[Sample(4)]),
                ],
                &[Arguments(&[Zero, Zero]), Answer(0x00c8_7c90, &[Sample(4)])],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00c8_7c90, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x10)]),
                    Region(0, 0xc),
                    Region(2, 0xc),
                    Set32(Member(0, 8), At(2)),
                    Answer(0x00c8_7c90, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_4e80, methods::bhk_shape_calc_mass(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 8),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Answer(0x00cf_0690, &[Sample(4)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_55f0, methods::invoke_sort_range(Ptr)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(2)),
                    Answer(0x00c8_52c0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x8000_0002)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00c8_7dc0, methods::bhk_ref_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00c8_7d20, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00c8_7d20, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c8_8380, methods::weaponobject_construct(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8188), Sample(5)),
                    Set32(Global(0x0126_8318), Sample(7)),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c8_9dd0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x10),
                    Set32(Global(0x0126_8188), Sample(5)),
                    Set32(Global(0x0126_8318), Sample(7)),
                    Answer(0x00c8_7c30, &[Sample(2)]),
                    Answer(0x00c8_9dd0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_8410, methods::bhk_limited_hinge_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00ca_a140, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00ca_a140, &[Sample(2)])]], false).run().assert_same();
    Diff::new(
        entry!(0x00c8_8a20, methods::weapon_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00c8_8930, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00c8_8930, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c8_a7e0, methods::bhk_binary_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00c8_a720, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00c8_a720, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c8_ccc0, methods::bhk_rigid_body_is_equal(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero]), Answer(0x00c8_5800, &[Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x14),
                    Region(1, 0x14),
                    Answer(0x00c8_5800, &[Bits(0x80)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_cce0, methods::bhkrigidbody_get_limit(Ptr) -> bool))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(0x8000_0001)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(0x4000_0001)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_ae80, methods::bhkextradata_destruct(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Answer(0x00aa_10f0, &[Sample(4)]),
                    Answer(0x00aa_4060, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 8),
                    Answer(0x00aa_10f0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_d4c0, methods::bhk_entity_kill(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x214),
                    Set32(Member(0, 8), At(1)),
                    Set32(Member(1, 0x210), Zero),
                    Answer(0x00c8_76a0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00c8_76a0, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x214),
                    Set32(Member(0, 8), At(1)),
                    Set32(Member(1, 0x210), Bits(0x1000_0000)),
                    Answer(0x00c9_05b0, &[Sample(3)]),
                    Answer(0x00c8_76a0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c9_d600,
        methods::bhkentity_invoke_entity_deactivate(Ptr)
    ))
    .with_paths(
        &[
            &[Arguments(&[At(0)]), Region(0, 0xc)],
            &[Arguments(&[Zero])],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00c9_c240, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00c9d620() {
    Diff::new(entry!(0x00c9_d620, methods::bhk_entity_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(2, 0x214),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(2, 0x210), Zero),
                    Set32(Global(0x0126_81fc), Sample(6)),
                    Answer(0x00c8_76a0, &[Sample(5)]),
                    Answer(0x00c8_5790, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Set32(Global(0x0126_81fc), Sample(6)),
                    Answer(0x00c8_76a0, &[Sample(5)]),
                    Answer(0x00c8_5790, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(2, 0x214),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(2, 0x210), Bits(0x2000_0000)),
                    Set32(Global(0x0126_81fc), Sample(6)),
                    Answer(0x00c9_05b0, &[Sample(4)]),
                    Answer(0x00c8_76a0, &[Sample(5)]),
                    Answer(0x00c8_5790, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_d890, methods::hkp_shape_container_scalar_deleting_destructor(u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00c9_e340, methods::hkp_convex_transform_shape_base_ctor(Ptr, u32, f32, Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Bits(1)]), Region(0,0x1c), Set16(Member(0,6),Zero), Answer(0x00c9_0510, &[Sample(12)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Zero]), Region(0,0x1c), Set16(Member(0,6),Zero)]], true).run().assert_same();
    Diff::new(entry!(0x00c9_ef30, methods::bhksimpleshapephantom_construct() -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x00c6_d190, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_06d0, methods::bhksphereshape_construct() -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x0094_dbb0, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_0ca0, methods::hka_ragdoll_raycast_interface_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x00aa_4060, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00ca_3980, methods::hk_packed_ni_tri_strips_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00ca_3570, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00ca_3570, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00ca_5310, methods::bhkpackednitristripsshape_get_offset(Ptr) -> f32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x94),
                    Set32(Member(0, 8), At(1)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_5340, methods::bhk_packed_ni_tri_strips_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00ca_5290, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00ca_5290, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00ca_6620, methods::bhknitristripsshape_get_offset(Ptr) -> f32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
                &[Arguments(&[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x84),
                    Set32(Member(0, 8), At(1)),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_6650, methods::bhk_ni_tri_strips_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00ca_6590, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00ca_6590, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00ca_9920, methods::bhk_malleable_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00ca_9860, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00ca_9860, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00ca_9e50,
        methods::hk_malleable_constraint_cinfo_set_wrapped_constraint_data(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x00ca_9b40, &[Sample(3)]),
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
    Diff::new(entry!(0x00cb_0a80, methods::hk_string_ptr_get_length(Ptr) -> i32))
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(2)),
                    Answer(0x00cb_10d0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_10b0, methods::hk_string_str_ncpy(Ptr, Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Sample(1), Zero])],
                &[
                    Arguments(&[Sample(0), Sample(1), Bits(1)]),
                    Answer(0x00ec_c7b0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_1600, methods::hk_err_stream_construct(Ptr, u32, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero, Bits(0x5d)]),
                    Region(0, 0xc),
                    Answer(0x00cc_00b0, &[Sample(3)]),
                    Answer(0x00d2_74c0, &[Sample(5)]),
                    Answer(0x00c9_03a0, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0xffff_ffc3), Bits(0x5d)]),
                    Region(0, 0xc),
                    Answer(0x00cc_00b0, &[Sample(3)]),
                    Answer(0x00c9_03a0, &[Sample(8)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00cb3da0() {
    Diff::new(entry!(
        0x00cb_3da0,
        methods::hkp_world_operation_util_remove_constraint_from_critical_locked_island(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x148),
                Set32(Member(0, 0x144), Bits(1)),
                Answer(0x00d0_0a00, &[Sample(3)]),
                Answer(0x00d2_7820, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x148),
                Set32(Member(0, 0x144), Zero),
                Answer(0x00d2_7820, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_7460, methods::hkpworldoperationutil_get_offset(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x7fff_ffff)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_7640, methods::bhkspcollisionobject_construct() -> Ptr))
        .with_paths(
            &[
                &[Arguments(&[]), Answer(0x00aa_13e0, &[Zero])],
                &[
                    Arguments(&[]),
                    Region(0, 4),
                    Answer(0x00aa_13e0, &[At(0)]),
                    Answer(0x00c6_b910, &[Sample(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_8480, methods::bhk_orient_hinged_body_action_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cb_83f0, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cb_83f0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00cb_8ac0,
        methods::hkp_limited_hinge_constraint_data_set_motor(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xb4),
                Answer(0x00c9_0510, &[Sample(2)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0xb4)],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xb4),
                Set32(Member(0, 0xb0), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cb_8b40,
        methods::hk_referenced_object_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xb4),
                Set32(Member(0, 0xb0), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xb4),
                Set32(Member(0, 0xb0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_9b60, methods::bhk_ball_and_socket_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cc_9640, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cc_9640, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00cb_9c10, methods::bhk_ragdoll_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cc_66b0, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cc_66b0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00cb_a6d0, methods::bhk_ragdoll_template_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cb_a1d0, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cb_a1d0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00cb_b130, methods::bhk_ragdoll_template_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cb_af90, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cb_af90, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00cb_b990, methods::hk_base_system_quit_thread() -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x0126_835c), Sample(0)),
                    Answer(0x00fd_f044, &[Bits(1)]),
                    Answer(0x00cb_0df0, &[Sample(2)]),
                    Answer(0x00c8_5760, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x0126_835c), Sample(0)),
                    Answer(0x00fd_f044, &[Zero]),
                    Answer(0x00c8_5760, &[Sample(3)]),
                ],
                &[
                    Arguments(&[]),
                    Set32(Global(0x0126_835c), Sample(0)),
                    Answer(0x00fd_f044, &[Sample(1)]),
                    Answer(0x00c8_5760, &[Bits(1)]),
                    Answer(0x00c8_5730, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_f6e0, methods::hkp_phantom_overlap_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x00aa_4060, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00cc_00b0, methods::hk_ostream_construct(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xc),
                    Set16(Member(0, 6), Zero),
                    Answer(0x00c9_03a0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0xc),
                    Set16(Member(0, 6), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_00e0, methods::hk_ostream_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00c9_03b0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_1ef0, methods::bhkextradata_query_heap_allocate() -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Answer(0x00aa_13e0, &[Bits(1)]),
                    Answer(0x00cc_1d80, &[Sample(1)]),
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
        entry!(0x00cc_1f60, methods::bhk_extra_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00cc_1e40, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00cc_1e40, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00cc2b40() {
    Diff::new(
        entry!(0x00cc_2b40, methods::bhk_spring_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00cc_2ac0, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00cc_2ac0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00cc_3300, methods::bhk_motor_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Bits(1)]),
                Answer(0x00cc_3270, &[Sample(2)]),
                Answer(0x00aa_1460, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Zero]),
                Answer(0x00cc_3270, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_3a30, methods::bhk_dashpot_action_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cc_39b0, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cc_39b0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00cc_5f10, methods::bhk_ragdoll_limits_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cc_5e60, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cc_5e60, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00cc_74e0, methods::bhk_prismatic_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cc_7450, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cc_7450, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00cc_7da0, methods::bhk_generic_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00d5_0020, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00d5_0020, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00cc_7e50, methods::bhk_fixed_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cc_7d00, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cc_7d00, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00cc_8500, methods::bhk_hinge_limits_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cc_8480, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cc_8480, &[Sample(2)])]], false).run().assert_same();
    Diff::new(
        entry!(0x00cc_9d00, methods::bhkmoppbvtreeshape_construct(Ptr, u32, u32, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(1)]),
                Region(0, 0x44),
                Answer(0x00d5_44f0, &[Sample(4)]),
                Answer(0x00c9_0510, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                Region(0, 0x44),
                Answer(0x00d5_44f0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_b160, methods::bhk_height_field_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00d5_4e60, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00d5_4e60, &[Sample(2)])]], false).run().assert_same();
    Diff::new(
        entry!(0x00cc_b180, methods::bhk_plane_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Set32(Global(0x0126_866c), Sample(3)),
                Answer(0x00d5_4e60, &[Sample(4)]),
                Answer(0x00aa_1460, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Set32(Global(0x0126_866c), Sample(3)),
                Answer(0x00d5_4e60, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cc_b1b0,
        methods::bhk_plane_shape_copy_cinfo(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c8_4e20, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Answer(0x00c8_4e20, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00c8_4e20, &[Sample(2)]),
                Answer(0x004b_4db0, &[Sample(4), Sample(5), Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_ba50, methods::bhk_extended_mesh_shape_is_equal(Ptr, Ptr) -> bool))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero]), Answer(0x00c8_4dc0, &[Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x18),
                    Region(1, 0x18),
                    Answer(0x00c8_4dc0, &[Bits(0x80)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cc_ba70, methods::bhk_extended_mesh_shape_q_sub_material(Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(u32::MAX)]), Region(0, 0xc)],
            &[Arguments(&[Zero, Bits(u32::MAX)])],
            &[
                Arguments(&[Zero, Bits(0x7fff_ffff)]),
                Region(3, 8),
                Answer(0x00d5_5530, &[At(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_c420, methods::bhk_extended_mesh_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cc_bc00, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cc_bc00, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00cc_cfb0, methods::bhk_extended_mesh_shape_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cc_c720, &[Sample(2)]), Answer(0x00aa_1460, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cc_c720, &[Sample(2)])]], false).run().assert_same();
}

#[test]
fn conditions_from_00cd1e70() {
    Diff::new(entry!(0x00cd_1e70, methods::hkp_world_deletion_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00cd_1e90, methods::hkp_action_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00cd_1eb0, methods::hkp_constraint_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00cd_2870, methods::hk_process_context_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[Sample(0), Bits(1)]), Answer(0x00cd_27f0, &[Sample(2)]), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[Sample(0), Zero]), Answer(0x00cd_27f0, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00cd_2c50, methods::hkpworldobject_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x72),
                    Set16(Member(0, 0x50), Zero),
                    Set16(Member(0, 0x52), Zero),
                    Set8(Member(0, 0x29), Zero),
                    Set16(Member(0, 0x70), Zero),
                    Set8(Member(0, 0x20), Zero),
                    Answer(0x00cb_0a70, &[Sample(15)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x72),
                    Set16(Member(0, 0x70), Zero),
                    Answer(0x00cb_0a70, &[Sample(15)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_2ce0, methods::hkp_world_object_construct(Ptr, Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1), Sample(2)]),
                    Region(0, 0x8c),
                    Set16(Member(0, 6), Zero),
                    Set16(Member(0, 0x70), Zero),
                    Set8(Member(0, 0x20), Zero),
                    Answer(0x00cd_2d80, &[Sample(7)]),
                    Answer(0x00cb_0a60, &[Sample(13)]),
                    Answer(0x00c9_0510, &[Sample(20)]),
                ],
                &[
                    Arguments(&[At(0), Zero, Sample(2)]),
                    Region(0, 0x8c),
                    Set16(Member(0, 6), Zero),
                    Set16(Member(0, 0x70), Zero),
                    Set8(Member(0, 0x20), Zero),
                    Answer(0x00cd_2d80, &[Sample(7)]),
                    Answer(0x00cb_0a60, &[Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_f710, methods::hkpmalleableconstraintdata_construct(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x20),
                    Set32(Global(0x0101_3ea4), Sample(2)),
                    Set16(Member(0, 6), Zero),
                    Set16(Member(0, 0x10), Zero),
                    Answer(0x00c9_0510, &[Sample(9)]),
                    Answer(0x00d2_1ce0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x20),
                    Set32(Global(0x0101_3ea4), Sample(2)),
                    Set16(Member(0, 6), Zero),
                    Set16(Member(0, 0x10), Zero),
                    Answer(0x00d2_1ce0, &[Sample(10)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cd_f760, methods::hkpmalleableconstraintdata_destruct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x1c),
                    Answer(0x00d2_1ce0, &[Sample(4), Sample(5)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ce_26f0,
        methods::hkaragdollinstance_invoke_pose_from_current_bodies(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 4),
                Region(3, 0xc),
                Set32(Member(0, 8), At(2)),
                Set32(Member(2, 0), At(3)),
                Answer(0x00ce_18d0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Set32(Member(2, 0), Zero),
                Answer(0x00ce_18d0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 4),
                Region(3, 0xc),
                Set32(Member(0, 8), At(2)),
                Set32(Member(2, 0), At(3)),
                Set32(Member(3, 8), Bits(1)),
                Answer(0x00c9_1020, &[Sample(6)]),
                Answer(0x00ce_2430, &[Sample(7)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_3070, methods::set_priority(Ptr, u8)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x34),
                    Region(3, 0x14),
                    Set8(Member(0, 0x1c), Zero),
                    Set32(Member(0, 0x30), At(3)),
                    Set8(Member(3, 0x13), Zero),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x34),
                    Set8(Member(0, 0x1c), Zero),
                    Set32(Member(0, 0x30), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cf_3090,
        methods::entity_removed_callback(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0xc),
                Region(1, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00cb_3dd0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Bits(0x3431_0000)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_3ea0, methods::construct_instance(Ptr, u32, u32, u32, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Bits(1), Sample(3), Zero]),
                    Region(0, 0x38),
                    Set16(Member(0, 6), Zero),
                    Set8(Member(0, 0x1c), Zero),
                    Set8(Member(0, 0x1d), Zero),
                    Set8(Member(0, 0x1e), Zero),
                    Set16(Member(0, 0x26), Zero),
                    Set16(Member(0, 0x24), Zero),
                    Answer(0x00cb_0a60, &[Sample(15)]),
                    Answer(0x00c9_0490, &[Sample(22)]),
                    Answer(0x00c9_0510, &[Sample(23), Sample(24), Sample(25)]),
                    Answer(0x00c9_04e0, &[Sample(26)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Zero, Sample(3), Zero]),
                    Region(0, 0x38),
                    Set16(Member(0, 6), Zero),
                    Set8(Member(0, 0x1c), Zero),
                    Set8(Member(0, 0x1d), Zero),
                    Set8(Member(0, 0x1e), Zero),
                    Set16(Member(0, 0x26), Zero),
                    Set16(Member(0, 0x24), Zero),
                    Answer(0x00cb_0a60, &[Sample(15)]),
                    Answer(0x00c9_0490, &[Sample(22)]),
                    Answer(0x00c9_0510, &[Sample(23), Sample(25)]),
                    Answer(0x00c9_04e0, &[Sample(26)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cf_4ca0,
        methods::hkpbinaryaction_invoke_add_reference(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x00c9_0510, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x18), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(1)),
                Answer(0x00c9_0510, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_4cc0,
        methods::hkp_binary_action_entity_removed_callback(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00c9_7510, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_4ce0,
        methods::hkp_binary_action_set_entity_a(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c9_05b0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00c9_0510, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c9_76a0, &[Sample(5)]),
                Answer(0x00c9_05b0, &[Sample(6)]),
                Answer(0x00c9_2bd0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_4d30,
        methods::hkp_binary_action_set_entity_b(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(1)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c9_05b0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Zero),
                Answer(0x00c9_0510, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(1)),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00c9_0510, &[Sample(2)]),
                Answer(0x00c9_76a0, &[Sample(5)]),
                Answer(0x00c9_05b0, &[Sample(6)]),
                Answer(0x00c9_2bd0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00cf4de0() {
    Diff::new(entry!(
        0x00cf_4de0,
        methods::hkp_binary_action_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(3)]),
                Answer(0x00cb_0c00, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00cb_0c00, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(5)]),
                Answer(0x00cb_0c00, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_56f0, methods::construct_3(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x16),
                    Set8(Member(0, 0x15), Zero),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x14)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_61c0, methods::hk_statistics_collector_util_get_array_element_size(u32) -> i32)).with_paths(&[&[Arguments(&[At(0)]), Region(0,0xe), Set8(Member(0,0xd),Zero)], &[Arguments(&[At(0)]), Region(0,0xe), Region(2,0xa), Set8(Member(0,0xd),Bits(0x80)), Set16(Member(2,8),Bits(1)), Answer(0x00d8_68a0, &[At(2)])], &[Arguments(&[At(0)]), Region(0,0xe), Region(2,0xa), Set8(Member(0,0xd),Bits(0x80)), Set16(Member(2,8),Bits(0x8001)), Set8(Member(2,0),Zero), Answer(0x00d8_68a0, &[At(2)])], &[Arguments(&[At(0)]), Region(0,0xe), Region(2,0xa), Set8(Member(0,0xd),Bits(0x80)), Set16(Member(2,8),Bits(0x8001)), Set8(Member(2,0),Bits(0x19)), Answer(0x00d8_68a0, &[At(2)]), Answer(0x00d8_6910, &[Sample(5)]), Answer(0x00d4_70d0, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(0x00cf_74b0, methods::get_step(Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 0xc),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 4),
                    Region(2, 0xd8),
                    Region(3, 0xd8),
                    Set32(Member(0, 0), At(2)),
                    Set32(Member(1, 0), At(3)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cf_a430,
        methods::hkp_simulation_reset_collision_information_for_entities(Ptr, u32, i32, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), At(3), Bits(2)]),
                Region(3, 0x7c),
                Answer(0x00cf_9480, &[Sample(6)]),
            ],
            &[Arguments(&[
                Sample(0),
                Sample(1),
                Sample(2),
                Bits(0x3433_0000),
                Zero,
            ])],
            &[
                Arguments(&[Sample(0), Sample(1), Sample(2), Bits(0x3433_0000), Bits(4)]),
                Answer(0x00d1_a300, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_cb80, methods::object_get(u16, u16) -> u16))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[Arguments(&[Bits(0x8000), Bits(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cf_ce30,
        methods::hkp_simple_constraint_contact_mgr_confirm_toi(Ptr, Ptr, f32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(1, 0x28),
                Region(5, 0xc),
                Set8(Member(1, 0x27), Bits(8)),
                Set32(Member(1, 0xc), At(5)),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(1, 0x28),
                Region(5, 0xe9),
                Region(8, 0xe9),
                Set8(Member(1, 0x27), Zero),
                Set32(Member(1, 0xc), At(5)),
                Set8(Member(5, 0xe8), Bits(5)),
                Set32(Member(1, 0x10), At(8)),
                Set8(Member(8, 0xe8), Zero),
                Answer(0x00d0_c480, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(1, 0x28),
                Region(5, 0xe9),
                Set8(Member(1, 0x27), Zero),
                Set32(Member(1, 0xc), At(5)),
                Set8(Member(5, 0xe8), Bits(0x85)),
                Set32(Member(1, 0x10), Bits(0x3438_0000)),
                Answer(0x00d0_c480, &[Sample(10)]),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(1, 0x28),
                Region(5, 0xe9),
                Region(8, 0xe9),
                Set8(Member(1, 0x27), Zero),
                Set32(Member(1, 0xc), At(5)),
                Set8(Member(5, 0xe8), Bits(4)),
                Set32(Member(1, 0x10), At(8)),
                Set8(Member(8, 0xe8), Bits(5)),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_4300, methods::mt_entity_entity_broad_phase_listener_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00d0_a1a0, methods::construct_4(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Answer(0x0040_1030, &[Sample(4)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 8)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a2b0, methods::set_offset_2(Ptr, Ptr)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x14),
                    Region(0, 9),
                    Set32(Member(1, 0x10), Bits(1)),
                    Set8(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[Bits(0x3430_0000), At(1)]),
                    Region(1, 0x14),
                    Set32(Member(1, 0x10), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a340, methods::update_offset(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xe),
                    Set8(Member(0, 0xd), Zero),
                    Set8(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xe),
                    Set8(Member(0, 0xd), Bits(0x80)),
                    Answer(0x00d0_a270, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_a360, methods::update_offset_2(Ptr, Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, At(1)]),
                    Region(1, 0x14),
                    Set32(Member(1, 0x10), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x14),
                    Region(0, 0xa),
                    Set32(Member(1, 0x10), Bits(0x8000_0000)),
                    Set8(Member(0, 9), Bits(1)),
                    Answer(0x00d0_a270, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0x14),
                    Region(0, 0xa),
                    Set32(Member(1, 0x10), Bits(0x8000_0000)),
                    Set8(Member(0, 9), Zero),
                    Set8(Member(0, 8), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_ae30, methods::invoke_part_call(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00d9_e280, &[Sample(2)]),
                    Answer(0x00c9_1750, &[Sample(3)]),
                    Answer(0x00c9_1a70, &[Sample(4)]),
                    Answer(0x00c9_05b0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[Bits(0xc), Sample(1)]),
                    Answer(0x00d9_e280, &[Sample(2)]),
                    Answer(0x00c9_1750, &[Sample(3)]),
                    Answer(0x00c9_1a70, &[Sample(4)]),
                    Answer(0x00c9_05b0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d1_0860,
        methods::hkp_entity_entity_broad_phase_listener_remove_collision_pair(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 8),
                Region(2, 6),
                Region(4, 6),
                Set32(Member(1, 0), At(2)),
                Set8(Member(2, 5), Zero),
                Set32(Member(1, 4), At(4)),
                Set8(Member(4, 5), Zero),
                Answer(0x00cf_dd70, &[Bits(1)]),
                Answer(0x00cc_10b0, &[Sample(7)]),
            ],
            &[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 8),
                Region(2, 6),
                Region(4, 6),
                Set32(Member(1, 0), At(2)),
                Set8(Member(2, 5), Zero),
                Set32(Member(1, 4), At(4)),
                Set8(Member(4, 5), Zero),
                Answer(0x00cf_dd70, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d1_9d70, methods::hkp3axissweep_get(u16, u16) -> u16))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Bits(1), Zero])],
                &[Arguments(&[Bits(1), Bits(0x4000)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d1_df70,
        methods::hkp_keyframed_rigid_motion_set_stored_motion(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x11c),
                Answer(0x00c9_0510, &[Sample(2)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x11c)],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x11c),
                Set32(Member(0, 0x118), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00d1dff0() {
    Diff::new(entry!(
        0x00d1_dff0,
        methods::hkp_keyframed_rigid_motion_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x11c),
                Set32(Member(0, 0x118), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x11c),
                Set32(Member(0, 0x118), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_1a30,
        methods::hkp_constraint_data_add_instance(Ptr, Ptr, Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1), Sample(3)]),
                Answer(0x00cb_1280, &[Sample(4)]),
            ],
            &[Arguments(&[Sample(0), Sample(1), Zero, Sample(3)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_1de0, methods::hkpconstraintatom_initialize_offset(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xb),
                    Set8(Member(0, 9), Zero),
                    Set8(Member(0, 8), Zero),
                    Set8(Member(0, 0xa), Zero),
                ],
                &[Arguments(&[Bits(0x3430_0000), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_6210, methods::nearest_hit_collector_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00d2_7460, methods::hk_buffered_stream_writer_hk_buffered_stream_writer(Ptr, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1), Sample(2)]), Region(0,0x19), Region(8,0x14), Set16(Member(0,6),Zero), Set8(Member(0,0x18),Zero), Answer(0x00c9_0510, &[Sample(7)]), Answer(0x00c8_5750, &[At(8)]), Answer(0x00c8_5620, &[Sample(10)])], &[Arguments(&[At(0), Zero, Sample(2)]), Region(0,0x19), Region(8,0x14), Set16(Member(0,6),Zero), Set8(Member(0,0x18),Zero), Answer(0x00c8_5750, &[At(8)]), Answer(0x00c8_5620, &[Sample(10)])]], false).run().assert_same();
    Diff::new(entry!(0x00d2_74c0, methods::hk_buffered_stream_writer_hk_buffered_stream_writer_ov2(Ptr, u32, u32, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Bits(1)]), Region(0,0x19), Set16(Member(0,6),Zero), Set8(Member(0,0x18),Zero), Answer(0x00cb_1280, &[Sample(11)])], &[Arguments(&[At(0), Sample(1), Sample(2), Zero]), Region(0,0x19), Set16(Member(0,6),Zero), Set8(Member(0,0x18),Zero)]], false).run().assert_same();
    Diff::new(entry!(
        0x00d2_7ec0,
        methods::update_small_array_grow(Ptr, u32, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(0x7fff_2000)]),
                Region(0, 8),
                Set16(Member(0, 4), Bits(0x21)),
                Set16(Member(0, 6), Zero),
                Answer(0x00d0_6c30, &[Sample(6)]),
                Answer(0x00d2_cb70, &[Sample(8), Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(0xffff_6feb)]),
                Region(0, 8),
                Set16(Member(0, 4), Bits(0x201a)),
                Set16(Member(0, 6), Zero),
                Answer(0x00d2_cb70, &[Sample(8), Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Bits(0xffff_e00f)]),
                Region(0, 8),
                Set16(Member(0, 4), Bits(0x2016)),
                Set16(Member(0, 6), Bits(0x13)),
                Answer(0x00d0_6c30, &[Sample(6)]),
                Answer(0x00d2_cb70, &[Sample(8), Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_b1f0,
        methods::entity_removed_callback_2(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00c9_7510, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_b210,
        methods::hkpunaryaction_update_world_detach_entity(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(5)]),
                Answer(0x00c9_0510, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00c9_0510, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Set32(Member(0, 8), Bits(1)),
                Answer(0x00c9_76a0, &[Sample(4)]),
                Answer(0x00c9_05b0, &[Sample(5)]),
                Answer(0x00c9_0510, &[Sample(6)]),
                Answer(0x00c9_2bd0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d2_b260, methods::hkp_unary_action_hkp_unary_action(Ptr, Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 0x1c),
                Set16(Member(0, 6), Zero),
                Answer(0x00cb_0a60, &[Sample(8)]),
                Answer(0x00c9_0510, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0x1c),
                Set16(Member(0, 6), Zero),
                Answer(0x00cb_0a60, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_b2b0,
        methods::hkp_unary_action_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(3)]),
                Answer(0x00cb_0c00, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00cb_0c00, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_b360, methods::query_argument(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x00d6_1c10, &[Sample(2)]),
                    Answer(0x00d6_1840, &[Sample(3)]),
                    Answer(0x00d6_2190, &[Sample(4)]),
                    Answer(0x00d6_1560, &[Bits(1)]),
                    Answer(0x00d6_17d0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 4),
                    Answer(0x00d6_1c10, &[Sample(2)]),
                    Answer(0x00d6_1840, &[Sample(3)]),
                    Answer(0x00d6_2190, &[Sample(4)]),
                    Answer(0x00d6_1560, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_b5c0,
        methods::hk_default_error_set_enabled(Ptr, u32, u8)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1)]),
                Answer(0x00cb_1fb0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Region(4, 0x14),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00cb_1870, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_bb40, methods::hk_buffered_stream_reader_rewind_to_mark(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x1c), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bcd0, methods::hk_stdio_stream_reader_read(Ptr, u32, u32) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x11),
                    Set8(Member(0, 0x10), Zero),
                    Answer(0x00ec_b3a8, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x10),
                    Answer(0x00ec_b3a8, &[Bits(0x4000_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bda0, methods::hk_base_object_destruct(Ptr)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(1)),
                    Answer(0x00ec_9907, &[Sample(3)]),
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
}

#[test]
fn conditions_from_00d2bec0() {
    Diff::new(entry!(0x00d2_bec0, methods::hk_stdio_stream_writer_flush(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00ec_da70, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_c3a0,
        methods::hkthreadmemory_initialize_offset(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0), Bits(1), Sample(2)]), Region(0, 0xc)],
            &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 8)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d3_2b20, methods::hkpconvexlistagent3_query_invalidate_tim(u32, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2)]), Region(1,0xc), Set8(Member(1,0xb),Bits(0x20))], &[Arguments(&[Sample(0), At(1), Sample(2)]), Region(1,0xc), Set8(Member(1,0xb),Zero), Answer(0x00da_3510, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_2b40, methods::hkpconvexlistagent3_query_warp_time(u32, Ptr, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4)]), Region(1,0xc), Set8(Member(1,0xb),Bits(0x20))], &[Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4)]), Region(1,0xc), Set8(Member(1,0xb),Zero), Answer(0x00da_35f0, &[Sample(6)])]], true).run().assert_same();
    Diff::new(entry!(0x00d3_2ba0, methods::hkpconvexlistagent3_query_predicate_destroy(u32, Ptr, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4)]), Region(1,0xc), Set8(Member(1,0xb),Bits(0x20)), Answer(0x00d4_18b0, &[Sample(6)])], &[Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4)]), Region(1,0xc), Set8(Member(1,0xb),Zero), Answer(0x00da_42b0, &[Sample(7)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_2be0, methods::hkpconvexlistagent3_query_predicate_slot_0_c(u32, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2)]), Region(1,0xc), Set8(Member(1,0xb),Zero)], &[Arguments(&[Sample(0), At(1), Sample(2)]), Region(1,0xc), Set8(Member(1,0xb),Bits(0x20)), Answer(0x00d4_17b0, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_2c00, methods::hkpconvexlistagent3_query_predicate_slot_10(u32, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2)]), Region(1,0xc), Set8(Member(1,0xb),Zero)], &[Arguments(&[Sample(0), At(1), Sample(2)]), Region(1,0xc), Set8(Member(1,0xb),Bits(0x20)), Answer(0x00d4_17f0, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_2c20, methods::hkpconvexlistagent3_query_predicate_slot_14(u32, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2)]), Region(1,0xc), Set8(Member(1,0xb),Zero)], &[Arguments(&[Sample(0), At(1), Sample(2)]), Region(1,0xc), Set8(Member(1,0xb),Bits(0x20)), Answer(0x00d4_1830, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_fdf0, methods::query_step(u32, u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1), Bits(1)]),
                    Answer(0x00db_0920, &[Sample(3)]),
                ],
                &[Arguments(&[Sample(0), Sample(1), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d4_0b90, methods::hkppredgskcylinderagent3_update_offset(u32, u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0xc),
                Region(0, 8),
                Region(5, 4),
                Region(6, 0x10),
                Region(8, 4),
                Region(9, 0x10),
                Set8(Member(2, 0xb), Zero),
                Set32(Member(0, 0), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(6, 0xc), Bits(2)),
                Set32(Member(0, 4), At(8)),
                Set32(Member(8, 0), At(9)),
                Answer(0x00d4_18d0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0xc),
                Region(0, 8),
                Region(5, 4),
                Region(6, 0x10),
                Region(8, 4),
                Region(9, 0x10),
                Set8(Member(2, 0xb), Zero),
                Set32(Member(0, 0), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(6, 0xc), Zero),
                Set32(Member(0, 4), At(8)),
                Set32(Member(8, 0), At(9)),
                Answer(0x00d4_18d0, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), At(2)]),
                Region(2, 0xc),
                Region(0, 8),
                Region(5, 4),
                Region(6, 0x10),
                Region(8, 4),
                Region(9, 0x10),
                Set8(Member(2, 0xb), Zero),
                Set32(Member(0, 0), At(5)),
                Set32(Member(5, 0), At(6)),
                Set32(Member(0, 4), At(8)),
                Set32(Member(8, 0), At(9)),
                Set32(Member(9, 0xc), Bits(2)),
                Answer(0x00d4_18d0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_7750, methods::copy_construct(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 4),
                    Set32(Member(1, 0), Bits(1)),
                    Answer(0x00c9_0510, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 4),
                    Set32(Member(1, 0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_7770,
        methods::hk_ref_variant_set(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), Sample(2)]),
                Region(0, 4),
                Answer(0x00c9_0510, &[Sample(3)]),
            ],
            &[Arguments(&[At(0), Zero, Sample(2)]), Region(0, 4)],
            &[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 4),
                Set32(Member(0, 0), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_7aa0,
        methods::hk_dynamic_class_name_registry_register_class(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), Zero]),
                Answer(0x00d4_6d40, &[Sample(3)]),
                Answer(0x00d8_74d0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), Bits(1)]),
                Answer(0x00d8_74d0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_7fa0, methods::hk_string_ptr_release(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00c9_05b0, &[Sample(2)]),
                    Answer(0x00cb_0c00, &[Sample(3), Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00cb_0c00, &[Sample(3), Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_81d0, methods::hk_root_level_container_named_variant_named_variant(Ptr, u32, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0xc), Answer(0x00cb_0a60, &[Sample(4), Sample(5)]), Answer(0x00cb_0c10, &[Sample(7), Sample(12)]), Answer(0x00d4_7770, &[Sample(8)]), Answer(0x00d4_77a0, &[Bits(1), Sample(10)]), Answer(0x00d4_6d40, &[Sample(11)])], &[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(0,0xc), Answer(0x00cb_0a60, &[Sample(4), Sample(5)]), Answer(0x00cb_0c10, &[Sample(7), Sample(13)]), Answer(0x00d4_7770, &[Sample(8)]), Answer(0x00d4_77a0, &[Zero])]], false).run().assert_same();
    Diff::new(
        entry!(0x00d4_83a0, methods::hk_binary_tagfile_is_binary_magic(u32, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0xcab0_0d1e), Sample(2)]),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x1e0d_b0ca), Sample(2)]),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0xcab0_0d1e), Bits(0xd011_face)]),
                Region(0, 1),
                Set8(Member(0, 0), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00d49350() {
    Diff::new(entry!(0x00d4_9350, methods::hk_string_ptr_operator_ov3(Ptr, u32) -> bool))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(2)),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(2)),
                    Answer(0x00cb_0fa0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_93e0, methods::forwarding_packfile_listerer_wrap_object(Ptr, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1), Bits(1), Sample(3)]), Region(0,0x10), Answer(0x00db_b4f0, &[Sample(5)]), Answer(0x00db_a760, &[Sample(6)])], &[Arguments(&[Bits(0x3430_0000), Sample(1), Zero, Sample(3)]), Answer(0x00db_a760, &[Sample(7)])]], false).run().assert_same();
    Diff::new(entry!(0x00d4_95a0, methods::install_table(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x1e),
                    Set8(Member(0, 0x1d), Zero),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_96b0, methods::hkp_storage_sampled_height_field_shape_calc_size_for_spu(u32, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Bits(0x4000_0000)])], &[Arguments(&[Sample(0), Sample(1), Zero])]], false).run().assert_same();
    Diff::new(entry!(
        0x00d4_96d0,
        methods::hkpstoragesampledheightfieldshape_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x71),
                Set8(Member(0, 0x70), Bits(1)),
                Answer(0x0040_1030, &[Sample(4)]),
                Answer(0x00d2_4660, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x71),
                Set8(Member(0, 0x70), Zero),
                Answer(0x00d2_4660, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_e580,
        methods::hkp_wheel_constraint_data_get_runtime_info(Ptr, u8, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Bits(1), At(2)]), Region(2, 8)],
            &[Arguments(&[Sample(0), Zero, At(2)]), Region(2, 8)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_f850, methods::prismatic_set_motor(Ptr, Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xb0),
                    Answer(0x00c9_0510, &[Sample(2)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0xb0)],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xb0),
                    Set32(Member(0, 0xac), Bits(1)),
                    Answer(0x00c9_05b0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_f8d0, methods::destructor_00d4f8d0(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xb0),
                    Set32(Member(0, 0xac), Bits(1)),
                    Answer(0x00c9_05b0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xb0),
                    Set32(Member(0, 0xac), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_0c00, methods::hkpgenericconstraintdata_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x18),
                    Answer(0x00d2_1ce0, &[Sample(4), Sample(6)]),
                    Answer(0x00dd_0420, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Answer(0x00dd_0420, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d5_3cf0,
        methods::hkp_ball_socket_chain_data_get_runtime_info(Ptr, u8, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), At(2)]),
                Region(0, 0x20),
                Region(2, 8),
            ],
            &[Arguments(&[Bits(0x3430_0000), Zero, At(2)]), Region(2, 8)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_43e0,
        methods::hkpmoppbvtreeshape_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(4), Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Zero),
                Answer(0x00c9_05b0, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_54a0, methods::update_count_child_shapes(Ptr) -> i32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xd4),
                    Set32(Member(0, 0xd0), Bits(0x8000_0000)),
                    Answer(0x00d1_f1e0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xd4),
                    Set32(Member(0, 0xd0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_9830, methods::hkpconvexverticesshape_construct_2(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x10)],
                &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_e0f0, methods::get_offset_3(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[Zero])], &[Arguments(&[Bits(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_e2e0, methods::get_offset_4(Ptr, i32) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0xffbf_ffff)]),
                    Region(0, 0x38),
                    Set32(Member(0, 0x34), Bits(0x7fc0_0001)),
                ],
                &[
                    Arguments(&[At(0), Bits(0x7dff_ffff)]),
                    Region(0, 0x38),
                    Set32(Member(0, 0x34), Bits(0xfe00_0001)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d5_fc70,
        methods::hkfreelistallocator_update_free_list_clear(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x7fff_fffc)]),
                Region(0, 0x23c),
                Set32(Member(0, 0x238), Bits(0x8000_0030)),
                Answer(0x00dd_7200, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x23c),
                Set32(Member(0, 0x238), Bits(0x8000_0030)),
                Answer(0x00dd_7200, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00d603f0() {
    Diff::new(
        entry!(0x00d6_03f0, methods::hk_system_memory_block_server_recommend_size(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
            ],
            &[
                Arguments(&[At(0), Bits(0x1008_0843)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x9008_0042)),
                Set32(Member(0, 8), Bits(0x7fff_f800)),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 4), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_0480, methods::hk_system_memory_block_server_get_total_available_memory(Ptr) -> i32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x10), Set32(Member(0,0xc),Zero)], &[Arguments(&[At(0)]), Region(0,0x10), Set32(Member(0,0xc),Bits(1))]], false).run().assert_same();
    Diff::new(entry!(0x00d6_04a0, methods::hk_system_memory_block_server_set_memory_limit(Ptr, Ptr, u32) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), At(1), Zero]), Region(0,0x10), Region(1,1), Set8(Member(1,0),Zero)], &[Arguments(&[At(0), At(1), Bits(0x8000_0000)]), Region(0,0xc), Region(1,1), Set8(Member(1,0),Zero), Set32(Member(0,8),Bits(0x8000_0001))], &[Arguments(&[At(0), At(1), Bits(0x8000_0000)]), Region(0,0x10), Region(1,1), Set8(Member(1,0),Zero), Set32(Member(0,8),Bits(0x8000_0000))]], false).run().assert_same();
    Diff::new(entry!(0x00d6_0500, methods::hkfreelistmemorysystem_construct(Ptr, u32, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Sample(1), Zero]), Region(0, 0x14)],
                &[Arguments(&[At(0), Sample(1), Bits(1)]), Region(0, 0x14)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_1480, methods::query(Ptr, u32, u32, u32) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                    Region(0, 4),
                    Answer(0x00cb_1130, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                    Region(0, 4),
                    Answer(0x00cb_1130, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3210, methods::hkp_world_snapshot_viewer_get_step(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x21),
                    Set8(Member(0, 0x20), Bits(1)),
                    Set32(Global(0x0126_8fc0), Sample(2)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x21),
                    Set8(Member(0, 0x20), Zero),
                    Set32(Global(0x0126_8fc4), Sample(3)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_3480,
        methods::hkpvehicleviewer_invoke_entity_call_a(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_1700, &[Sample(2)]),
                Answer(0x00c9_18e0, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(0x20), Sample(1)]),
                Answer(0x00c9_1700, &[Sample(2)]),
                Answer(0x00c9_18e0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_6bf0,
        methods::hkp_mouse_spring_action_set_mouse_position(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x30),
                Region(2, 0xc),
                Set32(Member(0, 0x2c), At(2)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x30),
                Set32(Member(0, 0x2c), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x30),
                Region(2, 0xc),
                Set32(Member(0, 0x2c), At(2)),
                Set32(Member(2, 8), Bits(1)),
                Answer(0x00cb_b150, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_6c10,
        methods::hkp_mouse_picking_viewer_release_object(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Region(1, 0x1c),
                Set32(Member(0, 0x2c), At(1)),
                Set32(Member(1, 8), Bits(1)),
                Answer(0x00c9_7f50, &[Sample(4)]),
                Answer(0x00c9_c1d0, &[Sample(6)]),
                Answer(0x00c9_05b0, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Set32(Member(0, 0x2c), Zero),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x30),
                Region(1, 0xc),
                Set32(Member(0, 0x2c), At(1)),
                Set32(Member(1, 8), Zero),
                Answer(0x00c9_05b0, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_7970,
        methods::invoke_world_add_post_simulation_listener(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
                Answer(0x00c9_3a20, &[Sample(3)]),
            ],
            &[
                Arguments(&[Bits(0x20), Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
                Answer(0x00c9_3a20, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_8270, methods::hkptoicontactpointviewer_query_step(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00c9_3a20, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Bits(0x20), Sample(1)]),
                    Answer(0x00c9_3a20, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_82a0, methods::hkptoicontactpointviewer_query_step_2(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, Sample(1)]),
                    Answer(0x00c9_1a20, &[Sample(2)]),
                ],
                &[
                    Arguments(&[Bits(0x20), Sample(1)]),
                    Answer(0x00c9_1a20, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_9200,
        methods::hkp_constraint_viewer_invoke_world_add_post_simulation_listener(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0x20), Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_9230,
        methods::hkp_constraint_viewer_invoke_world_remove_listener_second(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0x20), Sample(1)]),
                Answer(0x00c9_18e0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_18e0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_a8e0,
        methods::hkp_broadphase_viewer_invoke_world_add_post_simulation_listener(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0x20), Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_a910,
        methods::hkp_broadphase_viewer_invoke_world_remove_post_simulation_listener(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Bits(0x20), Sample(1)]),
                Answer(0x00c9_18e0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_18e0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00d6ae10() {
    Diff::new(entry!(0x00d6_ae10, methods::destruct_4(Ptr, u32)))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1)])],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x38),
                    Set16(Member(0, 0x26), Zero),
                    Set16(Member(0, 0x24), Zero),
                    Answer(0x00cb_0a70, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_6960, methods::hk_class_member_get_attribute(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(1)),
                    Answer(0x00d4_6cf0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d8_7150,
        methods::hkclassmemberaccessor_update_class_get_member_by_name(Ptr, u32, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 8),
                Region(5, 0x14),
                Set16(Member(5, 0x12), Zero),
                Answer(0x00d4_6fe0, &[At(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 8),
                Answer(0x00d4_6fe0, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d8_8310, methods::buffer_has_room(Ptr, Ptr, u32, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                    Region(1, 0x18),
                    Region(0, 1),
                    Set32(Member(1, 0x14), Zero),
                    Set32(Member(1, 0xc), Zero),
                    Set8(Member(0, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2), Sample(3)]),
                    Region(1, 0x18),
                    Region(0, 1),
                    Set32(Member(1, 0x14), Bits(1)),
                    Set32(Member(1, 0xc), Zero),
                    Set8(Member(0, 0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d9_3350,
        methods::hkp_deferred_constraint_owner_add_callback_request(Ptr, Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1), Sample(2)]),
                Region(1, 0x34),
                Region(3, 0x13),
                Set32(Member(1, 0x30), At(3)),
                Set8(Member(3, 0x12), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x34),
                Region(0, 0x24),
                Set32(Member(1, 0x30), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d9_79a0, methods::hk_kd_tree_bundle_cast_collector_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(
        0x00d9_e250,
        methods::hkp_world_invoke_world_add_post_simulation_listener(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(1), Sample(1)]),
                Answer(0x00c9_3920, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d9_e280,
        methods::invoke_world_remove_post_simulation_listener(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, Sample(1)]),
                Answer(0x00c9_18e0, &[Sample(2)]),
            ],
            &[
                Arguments(&[Bits(1), Sample(1)]),
                Answer(0x00c9_18e0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00da_0680, methods::initialize_step(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x5c),
                    Set16(Member(0, 0x42), Zero),
                    Set16(Member(0, 0x40), Zero),
                    Set8(Member(0, 0x19), Zero),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x5c)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_2dc0, methods::hk_bsd_socket_close(Ptr)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                    Answer(0x00ee_6d44, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(u32::MAX)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_6fa0, methods::hk_agent1n_machine_update_track_first_sector(u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,0xc), Answer(0x00da_4430, &[Sample(6)])], &[Arguments(&[Sample(0), Sample(1), Zero]), Answer(0x00da_4430, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(0x00db_a610, methods::initialize_globals() -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[]),
                    Set32(Global(0x0126_9b80), Zero),
                    Set16(Global(0x0126_9b7e), Zero),
                    Set32(Global(0x0126_9b78), Sample(2)),
                    Answer(0x00ec_658f, &[Sample(3)]),
                ],
                &[Arguments(&[]), Set32(Global(0x0126_9b80), Bits(1))],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dc_1bb0,
        methods::invoke_map_find_key(u32, u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Sample(3)]),
                Region(2, 0xc),
                Set32(Member(2, 8), Zero),
                Answer(0x00cb_18f0, &[Bits(2)]),
                Answer(0x00dc_1960, &[Sample(6)]),
            ],
            &[
                Arguments(&[Sample(0), Sample(1), At(2), Sample(3)]),
                Region(2, 0xc),
                Set32(Member(2, 8), Bits(0x4000_0000)),
                Answer(0x00cb_18f0, &[Bits(1)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dc_1bf0, methods::hkdataobjectutil_query_object_value_as_int(u32, Ptr, Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]), Region(1,0xd), Set8(Member(1,0xc),Bits(0x18))], &[Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]), Region(1,0xd), Set8(Member(1,0xc),Bits(0x58))], &[Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]), Region(1,0xd), Set8(Member(1,0xc),Bits(0x1f)), Set32(Member(1,8),Bits(1)), Answer(0x00db_a990, &[Sample(6)]), Answer(0x00d8_6bc0, &[Sample(7)])]], false).run().assert_same();
    Diff::new(entry!(0x00dc_c160, methods::hk_istream_destruct(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00c9_05b0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00dc_d4b0, methods::entity_selector_scalar_deleting_destructor(Ptr, u8) -> Ptr),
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
fn conditions_from_00dd0420() {
    Diff::new(entry!(0x00dd_0420, methods::update_fill_table(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x10),
                    Answer(0x00d5_1760, &[Sample(6)]),
                ],
                &[Arguments(&[Bits(0x3430_0000), Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dd_0460,
        methods::hkp_constraint_chain_instance_entity_removed_callback(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(2, 0xa8),
                Region(0, 0x48),
                Set32(Member(1, 8), At(2)),
                Set32(Member(2, 0x94), Zero),
                Set8(Member(2, 0x9c), Zero),
                Answer(0x00c9_7510, &[Sample(5)]),
                Answer(0x00cb_3da0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(2, 0x98),
                Region(0, 0x48),
                Set32(Member(1, 8), At(2)),
                Set32(Member(2, 0x94), Bits(1)),
                Answer(0x00c9_7510, &[Sample(5)]),
                Answer(0x00cb_3da0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(2, 0xa8),
                Region(0, 0x48),
                Set32(Member(1, 8), At(2)),
                Set32(Member(2, 0x94), Zero),
                Set8(Member(2, 0x9c), Zero),
                Set32(Member(2, 0x8c), Bits(1)),
                Answer(0x00c9_7510, &[Sample(5)]),
                Answer(0x00cb_3da0, &[Sample(6)]),
                Answer(0x00c9_1120, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(2, 0xa8),
                Region(0, 0x48),
                Set32(Member(1, 8), At(2)),
                Set32(Member(2, 0x94), Zero),
                Set8(Member(2, 0x9c), Zero),
                Set32(Member(2, 0x8c), Bits(1)),
                Set32(Member(2, 0xa4), Bits(1)),
                Answer(0x00c9_7510, &[Sample(5)]),
                Answer(0x00cb_3da0, &[Sample(6)]),
                Answer(0x00c9_1120, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xc),
                Region(2, 0xa8),
                Region(0, 0x48),
                Set32(Member(1, 8), At(2)),
                Set32(Member(2, 0x94), Zero),
                Set8(Member(2, 0x9c), Zero),
                Set32(Member(2, 0x8c), Zero),
                Set32(Member(2, 0xa4), Bits(1)),
                Set32(Member(2, 0x90), Bits(1)),
                Answer(0x00c9_7510, &[Sample(5)]),
                Answer(0x00cb_3da0, &[Sample(6)]),
                Answer(0x00c9_1140, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_73d0, methods::hkfreelist_construct(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Sample(0), Bits(0x31)])],
                &[Arguments(&[Sample(0), Bits(2)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_7de0, methods::hk_free_list_allocator_server_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00dd_91f0, methods::hk_i_archive_destruct(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00c9_05b0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_97c0, methods::hk_debug_display_handler_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00dd_b5d0, methods::hkinspectprocess_query_in_order(u32, u32, u8, u32, Ptr) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Bits(1), Sample(3), Sample(4)]), Answer(0x00dd_b310, &[Sample(5)])], &[Arguments(&[Sample(0), Sample(1), Zero, Sample(3), Sample(4)]), Answer(0x00dd_b550, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(0x00dd_cc40, methods::hkp_physics_context_world_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(
        0x00dd_cc60,
        methods::hkpworldviewerbase_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Set32(Member(0, 0x24), Bits(1)),
                Answer(0x00cd_2210, &[Sample(5)]),
                Answer(0x00c9_05b0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x28),
                Set32(Member(0, 0x24), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00de_2950,
        methods::hkp_world_invoke_world_add_listener(Ptr, u32)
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
        0x00de_2980,
        methods::invoke_world_remove_listener(Ptr, u32)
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
        0x00de_8550,
        methods::hk_type_info_registry_invoke_offset(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Bits(1), Zero])],
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x4000_0000)]),
                Region(0, 0xc),
                Answer(0x00d2_1ce0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00de_8570,
        methods::hk_type_info_registry_invoke_offset_2(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Bits(1), Zero])],
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x4000_0000)]),
                Region(0, 0xc),
                Answer(0x00d2_1ce0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00de_e620, methods::hk_geometry_processing_i_function_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Answer(0x0040_1030, &[Sample(3)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(
        0x00de_e6f0,
        methods::hk_ref_ptr_update_add_reference(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1c),
                Answer(0x00c9_0510, &[Sample(2)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x1c)],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00de_e7d0, methods::point_to_path_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Set32(Member(0, 0x18), Bits(1)),
                    Answer(0x00c9_05b0, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Set32(Member(0, 0x18), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00dee840() {
    Diff::new(entry!(0x00de_e840, methods::point_to_path_is_valid(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x21),
                    Region(1, 1),
                    Set32(Member(0, 0x18), Bits(1)),
                    Set8(Member(0, 0x20), Zero),
                    Set8(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x1c),
                    Region(1, 1),
                    Set32(Member(0, 0x18), Zero),
                    Set8(Member(1, 0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_64d0,
        methods::hk_type_info_initialize_offset(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x2c),
                Set16(Member(0, 0x20), Zero),
                Set16(Member(0, 0x22), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_6500,
        methods::hk_type_info_initialize_offset_2(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x4c),
                Set16(Member(0, 0x40), Zero),
                Set16(Member(0, 0x42), Zero),
                Set8(Member(0, 0x19), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_6550,
        methods::hk_simple_localframe_set_group(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x64),
                Answer(0x00c9_0510, &[Sample(2)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x64)],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x64),
                Set32(Member(0, 0x60), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_6dd0, methods::destruct_6(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xc),
                    Answer(0x0040_1030, &[Sample(5)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0xc)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_7a90, methods::ret_update_step(u32, u32, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1), At(2)]),
                    Region(2, 0x18),
                    Region(4, 4),
                    Set8(Member(2, 0), Zero),
                    Set32(Member(2, 0x14), At(4)),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), At(2)]),
                    Region(2, 0x18),
                    Set8(Member(2, 0), Bits(6)),
                    Set32(Member(2, 0x14), Bits(0x3434_0000)),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), At(2)]),
                    Region(2, 0x18),
                    Region(4, 4),
                    Set8(Member(2, 0), Bits(2)),
                    Set32(Member(2, 0x14), At(4)),
                    Set32(Member(4, 0), Bits(1)),
                    Answer(0x00df_7a60, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_b040, methods::clear_2(Ptr, Ptr, u32, Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1), Sample(2), At(3), At(4)]),
                    Region(4, 4),
                    Region(3, 4),
                    Region(0, 8),
                    Region(1, 0x48),
                    Set32(Global(0x010d_bb3c), Sample(7)),
                    Set32(Global(0x0104_da48), Sample(9)),
                    Answer(0x00e6_3af0, &[Bits(1)]),
                    Answer(0x00e2_d0d0, &[Sample(13)]),
                ],
                &[
                    Arguments(&[At(0), At(1), Sample(2), At(3), At(4)]),
                    Region(4, 4),
                    Region(3, 4),
                    Region(0, 8),
                    Region(1, 0x48),
                    Set32(Global(0x010d_bb3c), Sample(7)),
                    Set32(Global(0x0104_da48), Sample(9)),
                    Answer(0x00e6_3af0, &[Zero]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_b570,
        methods::hka_wavelet_compressed_animation_finish_loaded_object(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)])],
            &[Arguments(&[At(0), Sample(1)]), Region(0, 4)],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Answer(0x00e2_fc10, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b8b0,
        methods::hk_type_info_destruct(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)])],
            &[Arguments(&[At(0), Sample(1)]), Region(0, 4)],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Answer(0x00e3_1900, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_b9d0, methods::update(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x00c9_05b0, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_bb50,
        methods::hka_delta_compressed_animation_destruct(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)])],
            &[Arguments(&[At(0), Sample(1)]), Region(0, 4)],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Answer(0x00e3_5050, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_bcf0,
        methods::hk_type_info_install_table(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x28),
                Set8(Member(0, 9), Zero),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x28)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_bdf0,
        methods::hk_string_ptr_destruct(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_c970, methods::destruct_7(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x9b),
                    Set8(Member(0, 0x9a), Zero),
                ],
                &[Arguments(&[Zero, Bits(1)])],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0x9b),
                    Set8(Member(0, 0x9a), Bits(4)),
                    Answer(0x00d4_f270, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ca00, methods::destruct_8(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x117),
                    Set8(Member(0, 0x116), Zero),
                ],
                &[Arguments(&[Zero, Bits(1)])],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
                &[
                    Arguments(&[At(0), Bits(0x8000_0000)]),
                    Region(0, 0x117),
                    Set8(Member(0, 0x116), Bits(4)),
                    Answer(0x00cd_ea00, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cf60, methods::construct_7(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x16),
                    Set8(Member(0, 0x15), Zero),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x14)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00dfd0f0() {
    Diff::new(entry!(0x00df_d0f0, methods::construct_8(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
                &[Arguments(&[Zero, Zero])],
                &[Arguments(&[At(0), Bits(0x1000_0000)]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_d7d0,
        methods::hk_string_ptr_destruct_2(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3), Sample(4)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_d970, methods::hk_type_info_release(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Set32(Member(0, 0), Bits(1)),
                    Answer(0x00c9_05b0, &[Sample(2)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_dd90,
        methods::hkx_attribute_cleanup_loaded_object(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(2)]),
                Answer(0x00cb_0c00, &[Sample(3)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 8),
                Set32(Member(0, 4), Zero),
                Answer(0x00cb_0c00, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e5b0,
        methods::hk_string_ptr_destruct_3(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3), Sample(4)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_eac0, methods::install_table_2(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x20),
                    Set8(Member(0, 9), Zero),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x20)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_ef20,
        methods::hk_type_info_install_table_2(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0), Sample(1)]), Region(0, 0xc)],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ef50,
        methods::hk_string_ptr_destruct_4(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f0f0,
        methods::hk_string_ptr_destruct_5(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f1f0,
        methods::hk_string_ptr_destruct_6(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_f270, methods::hk_array_destruct(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x60),
                    Answer(0x00cb_0a70, &[Sample(3)]),
                ],
                &[Arguments(&[Zero, Sample(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_f340,
        methods::hk_string_ptr_destruct_7(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f3e0,
        methods::hk_type_info_registry_install_table(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0), Sample(1)]), Region(0, 0x18)],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f9b0,
        methods::hk_string_ptr_destruct_8(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_fbe0,
        methods::hk_string_ptr_destruct_9(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ff20,
        methods::hkp_point_to_path_constraint_data_finish_loaded_object(Ptr, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x18),
                Answer(0x00d2_1ce0, &[Sample(4)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 4)],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn conditions_from_00e001c0() {
    Diff::new(entry!(
        0x00e0_01c0,
        methods::hk_string_ptr_destruct_10(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0240,
        methods::hk_string_ptr_destruct_11(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x38),
                Set16(Member(0, 0x26), Zero),
                Set16(Member(0, 0x24), Zero),
                Answer(0x00cb_0a70, &[Sample(6)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_0570, methods::construct_9(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
                &[Arguments(&[Zero, Zero])],
                &[Arguments(&[At(0), Bits(0x1000_0000)]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0610, methods::construct_10(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x16),
                    Set8(Member(0, 0x15), Zero),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x14)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_06d0, methods::construct_11(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x18),
                    Set8(Member(0, 0x10), Zero),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0740, methods::construct_12(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero]), Region(0, 0x14)],
                &[Arguments(&[Zero, Zero])],
                &[Arguments(&[At(0), Bits(0x1000_0000)]), Region(0, 0x14)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_07b0, methods::construct_13(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
                &[Arguments(&[Zero, Zero])],
                &[Arguments(&[At(0), Bits(0x1000_0000)]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_0950,
        methods::hkp_remove_terminals_mopp_modifier_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[At(0), Sample(1)]), Region(0, 0xc)],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_09e0,
        methods::hkp_plane_shape_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x10)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_0a80, methods::construct_14(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x24)],
                &[Arguments(&[At(0), Zero]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_0b00,
        methods::hkp_multi_sphere_shape_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x10)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_0ba0, methods::construct_15(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x24)],
                &[Arguments(&[At(0), Zero]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0c90, methods::destruct_9(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x14),
                    Answer(0x00dc_d380, &[Sample(2)]),
                ],
                &[Arguments(&[Zero, Bits(1)])],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x14),
                    Answer(0x00dc_d380, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0e90, methods::hkp_shape_construct(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x18)],
                &[Arguments(&[At(0), Zero]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_0f00,
        methods::hkp_shape_construct_2(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x18)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x18)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_0fb0, methods::construct_16(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x16),
                    Set8(Member(0, 0x15), Zero),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x14)],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00e01070() {
    Diff::new(entry!(
        0x00e0_1070,
        methods::hkp_shape_construct_3(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[Arguments(&[At(0), Bits(1)]), Region(0, 0x18)],
            &[Arguments(&[At(0), Zero]), Region(0, 0x18)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_10e0,
        methods::hkp_shape_construct_4(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Bits(1)])],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x1e),
                Set8(Member(0, 0x1d), Zero),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_1250, methods::construct_17(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Bits(1)]), Region(0, 0x24)],
                &[Arguments(&[At(0), Zero]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1340, methods::construct_18(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
                &[Arguments(&[Zero, Zero])],
                &[Arguments(&[At(0), Bits(0x1000_0000)]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_13a0, methods::construct_19(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero]), Region(0, 0x18)],
                &[Arguments(&[Zero, Zero])],
                &[Arguments(&[At(0), Bits(0x1000_0000)]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1410, methods::construct_20(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
                &[Arguments(&[Zero, Zero])],
                &[Arguments(&[At(0), Bits(0x1000_0000)]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_1470,
        methods::hk_string_ptr_destruct_12(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_16e0,
        methods::hk_string_ptr_destruct_13(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3), Sample(4)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_17f0,
        methods::hk_string_ptr_destruct_14(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3), Sample(4), Sample(5)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_1c30,
        methods::hk_string_ptr_destruct_15(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3), Sample(4)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_1e80,
        methods::hk_string_ptr_destruct_16(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3), Sample(4)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_2140,
        methods::hk_string_ptr_destruct_17(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Answer(0x00cb_0a70, &[Sample(3), Sample(4), Sample(5), Sample(6)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_3100, methods::calc_c_array_size(Ptr) -> i32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Answer(0x00d8_6940, &[Bits(1), Sample(2)]),
                ],
                &[Arguments(&[Sample(0)]), Answer(0x00d8_6940, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_32d0, methods::are_members_compatible(Ptr, Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1), At(2)]),
                    Region(1, 0xe),
                    Region(2, 0xe),
                    Set8(Member(1, 0xc), Zero),
                    Set8(Member(2, 0xc), Zero),
                    Set8(Member(1, 0xd), Zero),
                    Set8(Member(2, 0xd), Zero),
                ],
                &[
                    Arguments(&[Sample(0), At(1), At(2)]),
                    Region(1, 0xe),
                    Region(2, 0xe),
                    Set8(Member(1, 0xc), Zero),
                    Set8(Member(2, 0xc), Bits(1)),
                    Set8(Member(1, 0xd), Zero),
                    Set8(Member(2, 0xd), Zero),
                ],
                &[
                    Arguments(&[Sample(0), At(1), At(2)]),
                    Region(1, 0xe),
                    Region(2, 0xe),
                    Set8(Member(1, 0xc), Bits(1)),
                    Set8(Member(2, 0xc), Bits(1)),
                    Set8(Member(1, 0xd), Bits(1)),
                    Set8(Member(2, 0xd), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_49c0, methods::hkobjectcopier_get(i32, i32) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Zero, Bits(1)])],
                &[Arguments(&[Bits(0x2000_0000), Bits(1)])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_4a60, methods::initialize_step_3(Ptr)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe),
                    Set8(Member(0, 0xc), Bits(0x14)),
                    Set8(Member(0, 0xd), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xd),
                    Set8(Member(0, 0xc), Bits(0x94)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe),
                    Set8(Member(0, 0xc), Bits(0x14)),
                    Set8(Member(0, 0xd), Bits(2)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn conditions_from_00e05140() {
    Diff::new(entry!(0x00e0_5140, methods::hkp_packfile_data_get_contents_type_name(Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Answer(0x00cb_1930, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_59e0, methods::hk_memory_stream_reader_rewind_to_mark(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x8000_0000)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_5b40, methods::hk_memory_stream_reader_hk_memory_stream_reader(Ptr, u32, u32, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Zero]), Region(0,0x1c), Region(10,0x14), Set16(Member(0,6),Zero), Answer(0x00c8_5750, &[At(10)]), Answer(0x00c8_5690, &[Sample(12)]), Answer(0x00cb_1260, &[Sample(14)])], &[Arguments(&[At(0), Sample(1), Sample(2), Bits(0x8000_0000)]), Region(0,0x1c), Set16(Member(0,6),Zero)]], false).run().assert_same();
    Diff::new(entry!(
        0x00e0_5bb0,
        methods::hk_memory_stream_reader_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(4, 0x14),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00c8_5750, &[At(4)]),
                Answer(0x00c8_56c0, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_6af0, methods::hkpmoppdefaultassembler_initialize_offset(Ptr, Ptr, Ptr, Ptr) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[Zero, At(1), At(2), Zero]), Region(2,0xc), Region(1,1), Set32(Member(2,8),Zero), Set8(Member(1,0),Zero)], &[Arguments(&[At(0), At(1), At(2), At(3)]), Region(2,0xc), Region(3,4), Region(0,0x1c), Region(1,1), Set32(Member(2,8),Bits(0x4000_0000)), Set8(Member(1,0),Zero)]], false).run().assert_same();
    Diff::new(entry!(0x00e0_7040, methods::hkpmoppdefaultassembler_get_offset(Ptr, Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(0, 0x28),
                    Set32(Member(1, 8), Bits(0x8000_0000)),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(0, 0x28),
                    Set32(Member(1, 8), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(0, 0x28),
                    Set32(Member(1, 8), Bits(0x8000_0007)),
                    Set32(Member(0, 0x24), Bits(0x8000_0002)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_def0, methods::hk_resource_map_deleting_destructor(Ptr, u8) -> Ptr))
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
    Diff::new(entry!(0x00e2_df40, methods::hk_memory_resource_handle_get_name(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Bits(2)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e2_f1e0, methods::hk_container_resource_map_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 4),
                Answer(0x00d8_77d0, &[Sample(2)]),
                Answer(0x0040_1030, &[Sample(4)]),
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
    Diff::new(entry!(0x00e3_1740, methods::update_step_3(u8, u32, Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1), Zero])],
                &[
                    Arguments(&[Bits(0x80), Sample(1), At(2)]),
                    Region(2, 4),
                    Answer(0x00e3_1570, &[Sample(3)]),
                    Answer(0x00e3_15a0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_1780, methods::update_step_4(u8, u32, Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Zero, Sample(1), Zero])],
                &[
                    Arguments(&[Bits(0x80), Sample(1), At(2)]),
                    Region(2, 4),
                    Answer(0x00e3_1570, &[Sample(3)]),
                    Answer(0x00e3_1010, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_6100, methods::set_offset_4(Ptr, Ptr)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(0, 8),
                    Set32(Member(1, 4), Zero),
                    Set32(Member(0, 4), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 0xc),
                    Region(0, 8),
                    Region(2, 0x19),
                    Set32(Member(1, 4), At(2)),
                    Set32(Member(0, 4), Zero),
                    Set8(Member(2, 0x18), Zero),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 8),
                    Region(0, 8),
                    Region(2, 0x19),
                    Set32(Member(1, 4), At(2)),
                    Set32(Member(0, 4), Zero),
                    Set8(Member(2, 0x18), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e3_af80,
        methods::hkp_stiff_spring_chain_data_get_runtime_info(Ptr, u8, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1), At(2)]),
                Region(0, 0x20),
                Region(2, 8),
            ],
            &[Arguments(&[Bits(0x3430_0000), Zero, At(2)]), Region(2, 8)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_b520,
        methods::hkp_rotational_constraint_data_get_runtime_info(u32, u32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Sample(0), Bits(1), At(2)]), Region(2, 8)],
            &[Arguments(&[Sample(0), Zero, At(2)]), Region(2, 8)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e3_dbd0, methods::construct_22(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xd0),
                    Set8(Member(0, 0x15), Zero),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x14)],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0xd0),
                    Set8(Member(0, 0x15), Zero),
                    Set32(Member(0, 0xcc), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e4_1f10,
        methods::hkp_vehicle_ray_cast_wheel_collide_set_collision_filter_info(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(3, 0x30),
                Set32(Member(0, 0x10), At(3)),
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
}

#[test]
fn conditions_from_00e42940() {
    Diff::new(entry!(0x00e4_2940, methods::hkpvehiclecastbatchingmanager_get_offset(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x80),
                    Region(1, 0x24),
                    Set32(Member(0, 0x7c), At(1)),
                    Set32(Member(1, 0x20), Bits(2)),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x80),
                    Region(1, 0x24),
                    Set32(Member(0, 0x7c), At(1)),
                    Set32(Member(1, 0x20), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_3c00, methods::calc_is_reversing(Ptr, Ptr, Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1), At(2), At(3)]),
                    Region(2, 0xb1),
                    Region(3, 0xf),
                    Region(1, 1),
                    Set8(Member(2, 0xb0), Bits(1)),
                    Set8(Member(3, 0xe), Zero),
                    Set8(Member(1, 0), Zero),
                ],
                &[
                    Arguments(&[Sample(0), At(1), At(2), Bits(0x3433_0000)]),
                    Region(2, 0xb1),
                    Region(1, 1),
                    Set8(Member(2, 0xb0), Zero),
                    Set8(Member(1, 0), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e4_4c90,
        methods::hkpprojectilegun_invoke_entity_fn_c9_c540(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set8(Member(0, 0xc), Bits(4)),
                Answer(0x00c9_c540, &[Sample(4)]),
                Answer(0x00c9_14d0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set8(Member(0, 0xc), Zero),
                Answer(0x00c9_14d0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_5120, methods::construct_23(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 9),
                    Set8(Member(0, 8), Zero),
                    Answer(0x00e4_6f20, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Answer(0x00e4_6f20, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_6300, methods::hkpgravitygun_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x2c),
                    Set8(Member(0, 8), Zero),
                    Answer(0x00e4_66a0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x2c),
                    Answer(0x00e4_66a0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_66a0, methods::hk_string_ptr_construct(Ptr, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x20),
                    Set8(Member(0, 8), Zero),
                    Answer(0x00cb_0a70, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x20),
                    Answer(0x00cb_0a70, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_6b30, methods::construct_24(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x38),
                    Answer(0x00cb_fba0, &[Sample(2)]),
                    Answer(0x00c9_0510, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x38),
                    Answer(0x00cb_fba0, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e4_6b80,
        methods::hkpconstrainedsystemfilterclass_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Bits(1)),
                Answer(0x00c9_05b0, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x38),
                Set32(Member(0, 0x34), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_9100, methods::get_step_4(Ptr, i32) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0x7fff_fffd)]),
                    Region(0, 0xc),
                    Region(2, 0x28),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(2, 0x24), Bits(0xc7fd_d0bb)),
                    Set32(Member(2, 0x18), Bits(0x3802_2f44)),
                ],
                &[
                    Arguments(&[At(0), Bits(0xffff_fffd)]),
                    Region(0, 0xc),
                    Region(2, 0x28),
                    Set32(Member(0, 8), At(2)),
                    Set32(Member(2, 0x24), Bits(0x77ef_ea5d)),
                    Set32(Member(2, 0x18), Bits(0x0810_15a2)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_0660, methods::get_step_5(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[Zero])], &[Arguments(&[Bits(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_0680, methods::get_step_6(Ptr, i32) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(0xffbf_ffff)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0x7fc0_0001)),
                ],
                &[
                    Arguments(&[At(0), Bits(0x7dff_ffff)]),
                    Region(0, 0x18),
                    Set32(Member(0, 0x14), Bits(0xfe00_0001)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_00c66280() {
    Diff::new(entry!(0x00c6_6280, methods::bhkworld_get_step(Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x14),
                Region(0, 4),
                Slot(0, 0xb0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_62b0, methods::bhkworld_get_step_2(Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 0x10),
                Region(0, 4),
                Slot(0, 0xc0, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_62d0, methods::bhkworld_invoke_slot(Ptr, Ptr)))
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Slot(0, 0x3c, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 0x10),
                    Slot(0, 0x3c, &[Bits(0x8000_0000)]),
                    Answer(0x00c8_1b40, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 4),
                    Region(1, 0x10),
                    Set32(Member(1, 0xc), Bits(1)),
                    Slot(0, 0x3c, &[Bits(0x8000_0000)]),
                    Answer(0x00c8_1ae0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_6510, methods::ahkp_world_delete(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 6),
                    Region(4, 0x14),
                    Region(5, 4),
                    Set32(Member(4, 0x10), At(5)),
                    Set16(Member(0, 4), Zero),
                    Answer(0x00c9_3e50, &[Sample(3)]),
                    Answer(0x00c8_5750, &[At(4)]),
                    Slot(5, 8, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Answer(0x00c9_3e50, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_6de0, methods::bhk_world_link(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Region(2, 0x354),
                    Slot(0, 0x94, &[At(2)]),
                    Answer(0x00c8_7c90, &[Sample(4)]),
                ],
                &[Arguments(&[Zero, Zero]), Answer(0x00c8_7c90, &[Sample(4)])],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Slot(0, 0x94, &[Zero]),
                    Answer(0x00c8_7c90, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x10)]),
                    Region(0, 4),
                    Region(2, 0x354),
                    Slot(0, 0x94, &[At(2)]),
                    Answer(0x00c8_7c90, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c6_6f90, methods::bhk_world_has_active_items(Ptr) -> bool))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 0x30),
                    Slot(0, 0x94, &[At(1)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x94, &[Zero])],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c6_7110,
        methods::bhkworld_set_sp_world_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Slot(2, 0xa0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c6_7150,
        methods::bhkworld_set_sp_world_object_2(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Slot(2, 0x40, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(3, 0xc),
                Region(1, 0x10),
                Region(4, 0x98),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(3, 8), At(4)),
                Slot(2, 0x40, &[At(3)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c6_7180,
        methods::bhkworld_set_sp_world_object_3(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Slot(2, 0x40, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(3, 0xc),
                Region(1, 0x10),
                Region(4, 0x94),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(3, 8), At(4)),
                Slot(2, 0x40, &[At(3)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c6_71b0,
        methods::bhkworld_invoke_sp_world_object_2(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero])],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Slot(2, 0x40, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(1, 0x10),
                Set32(Member(0, 0x10), At(2)),
                Slot(2, 0x40, &[Bits(0x8000_0000)]),
                Answer(0x0056_1580, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c6_8990,
        methods::bhkworld_initialize_sp_world_object(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Slot(2, 0x40, &[Zero]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(3, 0x14),
                Region(1, 0x10),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(1, 0xc), Bits(1)),
                Slot(2, 0x40, &[At(3)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(3, 0x14),
                Region(1, 0x10),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(1, 0xc), Zero),
                Slot(2, 0x40, &[At(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c6_89c0,
        methods::bhkworld_set_sp_world_object_4(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Slot(2, 0x40, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(3, 0xc),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(3, 8), Zero),
                Slot(2, 0x40, &[At(3)]),
                Slot(3, 0xe4, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(3, 0xc),
                Region(4, 0xe9),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(3, 8), At(4)),
                Set8(Member(4, 0xe8), Bits(5)),
                Slot(2, 0x40, &[At(3)]),
                Slot(3, 0xe4, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(3, 0xc),
                Region(4, 0xe9),
                Set32(Member(0, 0x10), At(2)),
                Set32(Member(3, 8), At(4)),
                Set8(Member(4, 0xe8), Bits(0x45)),
                Slot(2, 0x40, &[At(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00c6_b730, methods::bhk_ni_collision_object_register_streamables(Ptr, Ptr) -> u8),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Slot(2, 0x54, &[Sample(3)]),
                Answer(0x00a8_1010, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00a8_1010, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c6_b760, methods::bhk_ni_collision_object_is_equal(Ptr, Ptr) -> u8))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero]), Answer(0x00a8_1060, &[Zero])],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x14),
                    Region(1, 0x14),
                    Set32(Member(0, 0x10), Zero),
                    Set16(Member(1, 0xc), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Answer(0x00a8_1060, &[Bits(0x80)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x14),
                    Region(1, 0x14),
                    Region(3, 4),
                    Set32(Member(0, 0x10), At(3)),
                    Set16(Member(1, 0xc), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Answer(0x00a8_1060, &[Bits(0x80)]),
                    Slot(3, 0x5c, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x14),
                    Region(1, 0x14),
                    Set32(Member(0, 0x10), Zero),
                    Set32(Member(1, 0x10), Bits(1)),
                    Set16(Member(1, 0xc), Zero),
                    Set16(Member(0, 0xc), Zero),
                    Answer(0x00a8_1060, &[Bits(0x80)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c6_c0e0,
        methods::bhknicollisionobject_invoke_world_object_set_flag(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Region(2, 4),
                Set32(Member(0, 0x1c), At(2)),
                Slot(2, 0x38, &[Zero]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Set32(Member(0, 0x1c), Zero),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Region(2, 4),
                Region(3, 0x14),
                Set32(Member(0, 0x1c), At(2)),
                Slot(2, 0x38, &[At(3)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x20),
                Region(2, 4),
                Region(3, 0x14),
                Set32(Member(0, 0x1c), At(2)),
                Set32(Member(3, 0x10), Bits(1)),
                Slot(2, 0x38, &[At(3)]),
                Answer(0x00c8_5d20, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c7_f970,
        methods::bhkutilfunctions_update_copy_elements(Ptr, u32, u32)
    ))
    .family(&HAVOK)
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
                Answer(0x00c7_f900, &[Sample(8)]),
                Slot(0, 8, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00c80240() {
    Diff::new(entry!(0x00c8_0240, methods::do_thread_shutdown(Ptr)))
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x14),
                    Region(3, 4),
                    Region(9, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0x10), At(3)),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00fd_f05c, &[Sample(2)]),
                    Slot(3, 8, &[Sample(5)]),
                    Answer(0x00fd_f1d0, &[Bits(1)]),
                    Answer(0x00cb_bfc0, &[At(9)]),
                    Slot(9, 0x10, &[Sample(10)]),
                    Answer(0x00fd_f100, &[Sample(14)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x14),
                    Region(3, 4),
                    Region(9, 4),
                    Set32(Member(0, 0), At(1)),
                    Set32(Member(1, 0x10), At(3)),
                    Set32(Member(0, 8), Zero),
                    Answer(0x00fd_f05c, &[Sample(2)]),
                    Slot(3, 8, &[Sample(5)]),
                    Answer(0x00fd_f1d0, &[Zero]),
                    Answer(0x00cb_b990, &[Sample(8)]),
                    Answer(0x00cb_bfc0, &[At(9)]),
                    Slot(9, 0x10, &[Sample(10)]),
                    Answer(0x00fd_f100, &[Sample(14)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_4f10, methods::bhkshape_get_slot(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 0x14),
                    Slot(0, 0xcc, &[Zero]),
                ],
                &[Arguments(&[At(0), Bits(u32::MAX)]), Region(0, 0x14)],
                &[
                    Arguments(&[At(0), Bits(0x7fff_ffff)]),
                    Region(0, 4),
                    Region(2, 4),
                    Slot(0, 0xcc, &[At(2)]),
                    Slot(2, 0xe0, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c8_5690, methods::hk_memory_router_easy_alloc(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Region(2, 8),
                Slot(0, 4, &[At(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c8_7650,
        methods::bhk_serializable_load_binary(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Answer(0x00a5_d610, &[Sample(2)]),
            Slot(0, 0xac, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_7670,
        methods::bhk_serializable_link_object(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(1)),
                Answer(0x00a8_9af0, &[Sample(2)]),
                Slot(0, 0xb0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Zero),
                Answer(0x00a8_9af0, &[Sample(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c8_76a0, methods::bhk_serializable_kill(Ptr)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Bits(1)),
                    Slot(0, 0x8c, &[Sample(2)]),
                    Slot(0, 0xa4, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Set32(Member(0, 8), Zero),
                    Slot(0, 0xa4, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c8_7760,
        methods::bhk_serializable_seth_k_object(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
            ],
            &[
                Arguments(&[Zero, Bits(1)]),
                Answer(0x00c8_7c50, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(0x200)),
                Slot(0, 0x94, &[Zero]),
                Answer(0x00c8_7c50, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xc),
                Region(3, 0x354),
                Set32(Member(0, 8), Bits(0x200)),
                Set32(Member(3, 0x350), Zero),
                Slot(0, 0x94, &[At(3)]),
                Answer(0x00c8_7c50, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0xc),
                Region(3, 0x354),
                Set32(Member(0, 8), Bits(0x200)),
                Set32(Member(3, 0x350), Bits(0x4000_0000)),
                Slot(0, 0x94, &[At(3)]),
                Slot(0, 0xa0, &[Sample(5)]),
                Answer(0x00c8_7c50, &[Sample(6)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c8_7c50,
        methods::bhk_ref_object_set_hk_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0xc),
                Set32(Member(0, 8), Bits(1)),
                Slot(0, 0x90, &[Sample(3), Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c9_03e0, methods::hkreferencedobject_update_in_order() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 6),
                Set32(Member(0, 0x10), At(1)),
                Set16(Member(2, 4), Zero),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
                Answer(0x00c9_0830, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_0880, methods::delete_critical_section_destruct(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 6),
                    Region(4, 0x14),
                    Region(5, 4),
                    Set32(Member(4, 0x10), At(5)),
                    Set16(Member(0, 4), Zero),
                    Answer(0x00fd_f058, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(4)]),
                    Slot(5, 8, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Answer(0x00fd_f058, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_9eb0, methods::hk_debug_display_constructor(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(6, 0x14),
                    Region(7, 4),
                    Set16(Member(0, 6), Zero),
                    Set32(Member(6, 0x10), At(7)),
                    Answer(0x00c8_5750, &[At(6)]),
                    Slot(7, 4, &[Bits(1)]),
                    Answer(0x00cf_6da0, &[Sample(9)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(6, 0x14),
                    Region(7, 4),
                    Set16(Member(0, 6), Zero),
                    Set32(Member(6, 0x10), At(7)),
                    Answer(0x00c8_5750, &[At(6)]),
                    Slot(7, 4, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c9_9f10,
        methods::hk_debug_display_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(4, 0x14),
                Region(5, 4),
                Region(7, 0x14),
                Set32(Member(0, 0x14), Bits(1)),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00fd_f058, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4), At(7)]),
                Slot(5, 8, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(7, 0x14),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(0, 0x14), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c9_9f80, methods::hkdebugdisplay_update_in_order() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 6),
                Set32(Member(0, 0x10), At(1)),
                Set16(Member(2, 4), Zero),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
                Answer(0x00c9_9eb0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c9_a5e0,
        methods::bhk_entity_listener_entity_removed_callback(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 4),
            Slot(0, 0x24, &[Sample(2)]),
            Answer(0x00c9_a520, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c9_d590, methods::bhk_entity_remove(Ptr) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 0x354),
                    Slot(0, 0x94, &[At(1)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x94, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x354),
                    Set32(Member(1, 0x350), Bits(1)),
                    Slot(0, 0x94, &[At(1)]),
                    Answer(0x00c6_8bf0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c9_d5d0,
        methods::bhk_entity_update_c_filter(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Slot(0, 0x98, &[Bits(1)]),
                Answer(0x00c9_46e0, &[Sample(3)]),
            ],
            &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x98, &[Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00c9f420() {
    Diff::new(entry!(0x00c9_f420, methods::bhk_phantom_remove(Ptr) -> u8))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(1, 0x354),
                    Slot(0, 0x94, &[At(1)]),
                ],
                &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x94, &[Zero])],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x354),
                    Set32(Member(1, 0x350), Bits(1)),
                    Slot(0, 0x94, &[At(1)]),
                    Answer(0x00c6_8cb0, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c9_f460,
        methods::bhk_phantom_update_c_filter(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Slot(0, 0x98, &[Bits(1)]),
                Answer(0x00c9_44a0, &[Sample(3)]),
            ],
            &[Arguments(&[At(0)]), Region(0, 4), Slot(0, 0x98, &[Zero])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_0db0, methods::hk_monitor_stream_init()))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x18),
                Region(1, 4),
                Region(2, 0x11),
                Set32(Member(0, 0x14), At(1)),
                Set32(Global(0x0126_835c), Sample(3)),
                Set8(Member(2, 0x10), Zero),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
                Answer(0x00fd_f04c, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_0df0, methods::hk_monitor_stream_quit(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x11),
                    Region(9, 0x18),
                    Region(10, 4),
                    Set32(Global(0x0126_835c), Sample(1)),
                    Set32(Member(0, 0), Bits(1)),
                    Set8(Member(0, 0x10), Zero),
                    Set32(Member(9, 0x14), At(10)),
                    Answer(0x00fd_f044, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(9)]),
                    Slot(10, 8, &[Sample(11)]),
                    Answer(0x00fd_f04c, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(9, 0x18),
                    Region(10, 4),
                    Set32(Global(0x0126_835c), Sample(1)),
                    Set32(Member(0, 0), Zero),
                    Set32(Member(9, 0x14), At(10)),
                    Answer(0x00fd_f044, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(9)]),
                    Slot(10, 8, &[Sample(11)]),
                    Answer(0x00fd_f04c, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x11),
                    Region(6, 0x18),
                    Region(7, 4),
                    Region(9, 0x18),
                    Region(10, 4),
                    Set32(Global(0x0126_835c), Sample(1)),
                    Set32(Member(0, 0), Bits(0x8000_0000)),
                    Set8(Member(0, 0x10), Bits(0x80)),
                    Set32(Member(6, 0x14), At(7)),
                    Set32(Member(9, 0x14), At(10)),
                    Answer(0x00fd_f044, &[Sample(2)]),
                    Answer(0x00c8_5750, &[At(6), At(9)]),
                    Slot(7, 0x10, &[Sample(8)]),
                    Slot(10, 8, &[Sample(11)]),
                    Answer(0x00fd_f04c, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cb_4740,
        methods::hkp_world_operation_util_remove_entity_si(Ptr, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 0xd0),
                Region(2, 0x50),
                Set32(Member(1, 0xcc), At(2)),
                Set16(Member(2, 0x20), Zero),
                Set32(Member(2, 0x4c), Bits(1)),
                Answer(0x00d0_71b0, &[Sample(4)]),
            ],
            &[
                Arguments(&[Zero, At(1)]),
                Region(1, 0xd0),
                Region(2, 0x22),
                Set32(Member(1, 0xcc), At(2)),
                Set16(Member(2, 0x20), Bits(0xffff)),
                Answer(0x00d0_71b0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xd0),
                Region(2, 0x50),
                Region(0, 0xc9),
                Set32(Member(1, 0xcc), At(2)),
                Set16(Member(2, 0x20), Bits(0x7fff)),
                Set32(Member(2, 0x4c), Zero),
                Set8(Member(0, 0xc8), Zero),
                Answer(0x00d0_71b0, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), At(1)]),
                Region(1, 0xd0),
                Region(2, 0x50),
                Region(0, 0xc9),
                Set32(Member(1, 0xcc), At(2)),
                Set16(Member(2, 0x20), Bits(0x7fff)),
                Set32(Member(2, 0x4c), Zero),
                Set8(Member(0, 0xc8), Bits(2)),
                Answer(0x00d0_71b0, &[Sample(4)]),
                Answer(0x00cb_4000, &[Sample(8)]),
                Slot(2, 0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_b9c0, methods::hkbasesystem_install_table_and_call() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 8),
                Set32(Member(0, 0x10), At(1)),
                Set16(Member(2, 4), Zero),
                Set16(Member(2, 6), Zero),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_f1b0, methods::hk_memory_allocator_buf_alloc(Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 4),
                Slot(0, 4, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_0080, methods::hkostream_query_string_length(Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 4),
                    Answer(0x00cb_10d0, &[Sample(2)]),
                    Slot(0, 0x10, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(0, 4),
                    Slot(0, 0x10, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_0470, methods::hkostream_get_offset(Ptr, Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Region(3, 4),
                Set32(Member(0, 8), At(3)),
                Slot(3, 0x10, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cc_04a0,
        methods::hk_ostream_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 0xc),
            Region(1, 4),
            Slot(1, 0xc, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_04d0, methods::hk_ostream_construct_2(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(4, 4),
                Set16(Member(0, 6), Zero),
                Set32(Global(0x0126_8364), At(4)),
                Slot(4, 0x10, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_05a0, methods::hk_ostream_shl_ov6(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Region(3, 4),
                    Set32(Member(1, 0), Bits(2)),
                    Set32(Member(0, 8), At(3)),
                    Answer(0x00cb_0a80, &[Sample(4)]),
                    Slot(3, 0x10, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Region(3, 4),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(0, 8), At(3)),
                    Slot(3, 0x10, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_05f0, methods::hkostream_get_offset_2(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 8),
                    Region(0, 0xc),
                    Region(3, 4),
                    Set32(Member(1, 0), Bits(1)),
                    Set32(Member(0, 8), At(3)),
                    Slot(3, 0x10, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0xc),
                    Region(3, 4),
                    Set32(Member(1, 0), Zero),
                    Set32(Member(0, 8), At(3)),
                    Slot(3, 0x10, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cc_ba30, methods::bhk_extended_mesh_shape_register_streamables(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x18),
            Region(2, 4),
            Set32(Member(0, 0x14), At(2)),
            Slot(2, 0x54, &[Sample(3)]),
            Answer(0x00aa_0ad0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00cd_0740, methods::hk_free_list_memory_system_main_init(Ptr, Ptr, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Bits(3)]),
                Region(1, 8),
                Region(0, 0xb08),
                Set32(Member(1, 4), Zero),
                Slot(0, 0xc, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(2)]),
                Region(1, 8),
                Region(0, 0xb08),
                Set32(Member(1, 4), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), Zero]),
                Region(1, 8),
                Region(0, 0xb08),
                Set32(Member(1, 4), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), Bits(2)]),
                Region(1, 8),
                Region(0, 0xb08),
                Region(8, 4),
                Set32(Member(1, 4), Bits(0x8000_0000)),
                Set32(Member(0, 4), At(8)),
                Slot(8, 4, &[Sample(9)]),
                Answer(0x00d5_e960, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cd_2b00,
        methods::hkp_world_object_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x84),
                Region(1, 4),
                Set32(Member(0, 0x68), Zero),
                Slot(1, 0xc, &[Sample(4)]),
                Answer(0x00d0_6f80, &[Sample(8), Sample(13)]),
                Slot(1, 0x14, &[Sample(10), Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x84),
                Region(1, 0x11),
                Set32(Member(0, 0x68), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Zero),
                Slot(1, 0xc, &[Sample(4)]),
                Answer(0x00d0_6f80, &[Sample(13)]),
                Slot(1, 0x14, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x84),
                Region(1, 0x11),
                Set32(Member(0, 0x68), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Zero),
                Set32(Member(0, 0x80), Bits(0x8000_0000)),
                Slot(1, 0xc, &[Sample(4)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x84),
                Region(1, 0x11),
                Set32(Member(0, 0x68), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Zero),
                Set32(Member(0, 0x80), Bits(0x8000_0000)),
                Set32(Member(0, 0x54), Bits(1)),
                Set16(Member(0, 0x52), Zero),
                Slot(1, 0xc, &[Sample(4)]),
                Answer(0x00d0_6fb0, &[Sample(18), Sample(20)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00cdf620() {
    Diff::new(entry!(
        0x00cd_f620,
        methods::hkp_malleable_constraint_data_get_constraint_info(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x10),
            Region(2, 4),
            Region(1, 0x18),
            Set32(Member(0, 0xc), At(2)),
            Slot(2, 0x3c, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cd_f650,
        methods::hkp_malleable_constraint_data_get_runtime_info(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x10),
            Region(3, 4),
            Set32(Member(0, 0xc), At(3)),
            Slot(3, 0x24, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00cd_f690, methods::hkp_malleable_constraint_data_is_valid(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x10),
            Region(2, 4),
            Set32(Member(0, 0xc), At(2)),
            Slot(2, 0x1c, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_2ae0,
        methods::hkp_aabb_phantom_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xdc),
                Region(1, 4),
                Set32(Member(0, 0xd8), Zero),
                Answer(0x00d0_6f80, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(8)]),
                Answer(0x00d0_7cf0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xdc),
                Region(1, 0x11),
                Set32(Member(0, 0xd8), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Bits(1)),
                Answer(0x00d0_6f80, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(8)]),
                Answer(0x00d0_7cf0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xdc),
                Region(1, 0x11),
                Set32(Member(0, 0xd8), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Zero),
                Answer(0x00d0_7cf0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_57e0, methods::destruct(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x14),
                    Region(4, 0x14),
                    Region(6, 4),
                    Set16(Member(0, 4), Zero),
                    Set32(Member(4, 0x10), At(6)),
                    Answer(0x00c8_5750, &[At(4)]),
                    Slot(6, 8, &[Sample(7)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x14)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cf_58c0,
        methods::calc_content_statistics(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 0x18),
            Region(1, 4),
            Slot(1, 0xc, &[Sample(4)]),
            Answer(0x00c9_0360, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_5e50, methods::hkp_transform_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x18), Set32(Member(0,0x14),Bits(1)), Answer(0x00c9_05b0, &[Sample(4)])], &[Arguments(&[At(0), Zero]), Region(0,0x18), Set32(Member(0,0x14),Zero)], &[Arguments(&[At(0), Bits(1)]), Region(0,0x18), Region(6,0x14), Region(7,4), Set32(Member(6,0x10),At(7)), Set16(Member(0,4),Zero), Answer(0x00c8_5750, &[At(6)]), Slot(7,8, &[Sample(9)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00cf_5fe0,
        methods::hk_statistics_collector_util_add_cstring(u32, u32, u32)
    ))
    .with_paths(
        &[
            &[Arguments(&[Zero, Zero, Zero])],
            &[
                Arguments(&[At(0), Bits(0x8000_0000), At(2)]),
                Region(4, 0x14),
                Region(5, 4),
                Region(0, 4),
                Region(2, 4),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x00cb_10d0, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 0x2c, &[Sample(6)]),
                Slot(2, 0x14, &[Sample(8)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cf_8730, methods::hkp_simulation_step_delta_time(Ptr, f32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x2c),
                    Set32(Member(0, 0x28), Zero),
                    Slot(0, 0x10, &[Sample(3)]),
                    Slot(0, 0x14, &[Sample(4)]),
                    Slot(0, 0x18, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x2c),
                    Set32(Member(0, 0x28), Bits(1)),
                    Slot(0, 0x10, &[Sample(3)]),
                    Answer(0x00c9_3570, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x2c),
                    Set32(Member(0, 0x28), Bits(2)),
                    Slot(0, 0x14, &[Sample(4)]),
                    Answer(0x00c9_3570, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x2c),
                    Set32(Member(0, 0x28), Bits(4)),
                    Answer(0x00c9_3570, &[Bits(1)]),
                    Answer(0x00d0_1df0, &[Sample(8)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00cf_d5e0,
        methods::hkp_simple_constraint_contact_mgr_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(0, 0x40),
                Region(4, 4),
                Set32(Member(0, 0x3c), At(4)),
                Set16(Member(4, 2), Zero),
                Set32(Member(0, 0x28), Zero),
                Slot(1, 0x18, &[Sample(3)]),
                Answer(0x00d0_6fb0, &[Sample(6)]),
                Answer(0x00d0_6f80, &[Sample(10)]),
                Slot(1, 0x14, &[Sample(12)]),
                Slot(1, 0x1c, &[Sample(13)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(1, 0x11),
                Region(0, 0x40),
                Region(4, 4),
                Set32(Member(0, 0x3c), At(4)),
                Set16(Member(4, 2), Zero),
                Set32(Member(0, 0x28), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Zero),
                Slot(1, 0x18, &[Sample(3)]),
                Answer(0x00d0_6fb0, &[Sample(6)]),
                Slot(1, 0x1c, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00cf_da50,
        methods::hkp_simple_contact_constraint_data_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(1, 4),
                Region(5, 0x14),
                Region(6, 4),
                Region(8, 0x14),
                Set32(Member(0, 0x28), At(1)),
                Set16(Member(1, 2), Zero),
                Set32(Member(5, 0x10), At(6)),
                Set32(Member(8, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00d9_2440, &[Sample(4)]),
                Answer(0x00c8_5750, &[At(5), At(8)]),
                Slot(6, 8, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(8, 0x14),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(8, 0x10), Zero),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x2c),
                Region(8, 0x14),
                Region(9, 4),
                Set32(Member(0, 0x28), Zero),
                Set32(Member(8, 0x10), At(9)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00c8_5750, &[At(8)]),
                Slot(9, 0x10, &[Sample(13)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_1a80,
        methods::hkp_collidable_bounding_volume_data_deallocate(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x2c),
            Region(3, 0x14),
            Region(4, 4),
            Region(7, 0x14),
            Region(8, 4),
            Set16(Member(0, 0x22), Zero),
            Set32(Member(3, 0x10), At(4)),
            Set32(Member(7, 0x10), At(8)),
            Set16(Member(0, 0x20), Zero),
            Answer(0x00c8_5750, &[At(3), At(7)]),
            Slot(4, 8, &[Sample(5)]),
            Slot(8, 8, &[Sample(9)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_1ae0,
        methods::hkp_collidable_bounding_volume_data_allocate(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x2c),
                Region(4, 0x14),
                Region(5, 4),
                Region(8, 0x14),
                Region(9, 4),
                Set16(Member(0, 0x20), Zero),
                Set16(Member(0, 0x22), Zero),
                Set32(Member(4, 0x10), At(5)),
                Set32(Member(8, 0x10), At(9)),
                Answer(0x00c8_5750, &[At(4), At(8)]),
                Slot(5, 4, &[Sample(6)]),
                Slot(9, 4, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 0x24),
                Set16(Member(0, 0x20), Zero),
                Set16(Member(0, 0x22), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_1ce0, methods::hkpworldmemoryutil_get_offset(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x2c),
                    Set32(Member(0, 8), At(1)),
                    Set32(Member(1, 0x28), Zero),
                    Slot(1, 0x14, &[Sample(3)]),
                    Slot(1, 0x18, &[Sample(4)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 0x2c),
                    Set32(Member(0, 8), At(1)),
                    Set32(Member(1, 0x28), Bits(1)),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_6d50, methods::get_slot(Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[Zero, Zero])],
                &[
                    Arguments(&[Zero, At(1)]),
                    Region(1, 4),
                    Slot(1, 4, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0x10),
                    Set32(Member(0, 0xc), Zero),
                    Slot(1, 4, &[Zero]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(1, 4),
                    Region(0, 0x10),
                    Region(3, 4),
                    Set32(Member(0, 0xc), At(3)),
                    Slot(1, 4, &[Zero]),
                    Slot(3, 0x10, &[Sample(4)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_6d90, methods::hk_statistics_collector_get_referenced_object_size(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Zero, At(1)]), Region(1,6), Set16(Member(1,4),Bits(1))], &[Arguments(&[At(0), At(1)]), Region(1,6), Region(0,0x11), Set16(Member(1,4),Zero), Set8(Member(0,0x10),Zero)], &[Arguments(&[At(0), At(1)]), Region(1,6), Region(0,0x11), Region(4,4), Set16(Member(1,4),Zero), Set8(Member(0,0x10),Bits(0x80)), Set32(Member(0,0xc),At(4)), Slot(4,0x10, &[Sample(5)])], &[Arguments(&[At(0), At(1)]), Region(1,6), Region(0,0x11), Region(4,4), Set16(Member(1,4),Zero), Set8(Member(0,0x10),Bits(0x80)), Set32(Member(0,0xc),At(4)), Slot(4,0x10, &[Bits(1)]), Answer(0x00d4_70d0, &[Sample(6)])]], false).run().assert_same();
}

#[test]
fn slots_from_00d06f80() {
    Diff::new(
        entry!(0x00d0_6f80, methods::hk_statistics_collector_get_allocated_size(u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[Arguments(&[Zero, Sample(1)])],
            &[
                Arguments(&[Bits(0x8000_0000), Sample(1)]),
                Region(2, 0x14),
                Region(3, 4),
                Set32(Member(2, 0x10), At(3)),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 0x2c, &[Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_a4f0, methods::hk_kd_tree_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Region(9, 0x14),
                    Region(10, 4),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set32(Member(9, 0x10), At(10)),
                    Answer(0x00c9_17a0, &[Sample(5)]),
                    Answer(0x00c9_17f0, &[Sample(6)]),
                    Answer(0x00d9_7850, &[Sample(8)]),
                    Answer(0x00c8_5750, &[At(9)]),
                    Slot(10, 8, &[Sample(11)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x20),
                    Set32(Member(0, 0x10), Zero),
                    Answer(0x00c9_17a0, &[Sample(5)]),
                    Answer(0x00c9_17f0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d0_bc20, methods::hkpcontinuoussimulation_get_event_flags(u32, u32, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(1, 0x28),
            Region(4, 4),
            Region(0, 1),
            Set8(Member(1, 0x27), Zero),
            Set32(Member(1, 0x14), At(4)),
            Set8(Member(0, 0), Zero),
            Slot(4, 0x44, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d0_c8d0,
        methods::hkp_continuous_simulation_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x4c),
                Region(1, 4),
                Set32(Member(0, 0x38), Zero),
                Answer(0x00d0_6f80, &[Sample(6), Sample(13)]),
                Slot(1, 0x14, &[Sample(8), Sample(14)]),
                Slot(1, 0xc, &[Sample(10)]),
                Answer(0x00cb_17e0, &[Sample(11)]),
                Answer(0x00c9_0360, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x4c),
                Region(1, 0x11),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Bits(1)),
                Answer(0x00d0_6f80, &[Sample(6), Sample(13)]),
                Slot(1, 0x14, &[Sample(8), Sample(14)]),
                Slot(1, 0xc, &[Sample(10)]),
                Answer(0x00cb_17e0, &[Sample(11)]),
                Answer(0x00c9_0360, &[Sample(15)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x4c),
                Region(1, 0x11),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Zero),
                Slot(1, 0xc, &[Sample(10)]),
                Answer(0x00cb_17e0, &[Sample(11)]),
                Answer(0x00d0_6f80, &[Sample(13)]),
                Slot(1, 0x14, &[Sample(14)]),
                Answer(0x00c9_0360, &[Sample(15)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d1_f620,
        methods::hkp_simple_shape_phantom_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x16c),
                Region(1, 0x11),
                Set32(Member(0, 0x168), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Bits(1)),
                Answer(0x00d0_7cf0, &[Sample(3)]),
                Answer(0x00d0_6f80, &[Sample(7)]),
                Slot(1, 0x14, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x16c),
                Region(1, 4),
                Set32(Member(0, 0x168), Zero),
                Answer(0x00d0_7cf0, &[Sample(3)]),
                Answer(0x00d0_6f80, &[Sample(7)]),
                Slot(1, 0x14, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x16c),
                Region(1, 0x11),
                Set32(Member(0, 0x168), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Zero),
                Answer(0x00d0_7cf0, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_68b0, methods::calc_size_for_spu(Ptr, u32, u32) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x1c),
                    Region(3, 4),
                    Set32(Member(0, 0x18), At(3)),
                    Slot(3, 0x18, &[Bits(0x301)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x20),
                    Region(3, 4),
                    Set32(Member(0, 0x18), At(3)),
                    Slot(3, 0x18, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_6ae0,
        methods::get_aabb_impl(Ptr, Ptr, f32, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x1c),
            Region(4, 4),
            Set32(Member(0, 0x18), At(4)),
            Slot(4, 0x1c, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_6b00, methods::cast_ray_impl(Ptr, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x1c),
                Region(5, 4),
                Answer(0x00d2_6450, &[At(5)]),
                Slot(5, 0x20, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_73f0, methods::hk_buffered_stream_writer_tell(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 8), Zero),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(1, 4),
                    Set32(Member(0, 8), At(1)),
                    Slot(1, 0x20, &[Sample(3)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 4),
                    Set32(Member(0, 8), At(1)),
                    Slot(1, 0x20, &[Bits(0x8000_0000)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_7420,
        methods::hk_buffered_stream_writer_calc_content_statistics(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 0x18),
            Region(1, 4),
            Slot(1, 0x14, &[Sample(5)]),
            Slot(1, 0xc, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_b6b0, methods::hk_default_error_destruct(Ptr)))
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
                    Answer(0x00c8_5750, &[At(1), At(7)]),
                    Slot(2, 0x10, &[Sample(6)]),
                    Answer(0x00cb_1a90, &[Sample(9)]),
                    Answer(0x00a2_9680, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x20),
                    Region(7, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7)]),
                    Answer(0x00cb_1a90, &[Sample(9)]),
                    Answer(0x00a2_9680, &[Sample(10)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_b790, methods::hk_socket_reader_adapter_is_ok(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Slot(2, 0xc, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_b800, methods::hk_socket_writer_adapter_is_ok(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Slot(2, 0xc, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_b820, methods::hksocket_construct() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 6),
                Set32(Member(0, 0x10), At(1)),
                Set16(Member(2, 4), Zero),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
                Answer(0x00da_30a0, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_b8c0, methods::hk_socket_scalar_deleting_destructor(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x18),
                    Region(5, 0x14),
                    Region(7, 4),
                    Set16(Member(0, 4), Zero),
                    Set32(Member(5, 0x10), At(7)),
                    Answer(0x00c8_5750, &[At(5)]),
                    Slot(7, 8, &[Sample(8)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bb60, methods::hk_buffered_stream_reader_seek_tell_supported(Ptr, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0xc), Region(2,4), Set32(Member(0,8),At(2)), Slot(2,0x24, &[Sample(3)])]], false).run().assert_same();
}

#[test]
fn slots_from_00d2bb80() {
    Diff::new(entry!(0x00d2_bb80, methods::hk_buffered_stream_reader_seek(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x24),
                Region(7, 4),
                Set32(Member(0, 8), At(7)),
                Slot(7, 0x28, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bba0, methods::hk_buffered_stream_reader_tell(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xc),
                    Region(1, 4),
                    Set32(Member(0, 8), At(1)),
                    Slot(1, 0x2c, &[Bits(0x8000_0000)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(1, 4),
                    Set32(Member(0, 8), At(1)),
                    Slot(1, 0x2c, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bdd0, methods::hk_seekable_stream_reader_set_mark(Ptr, u32) -> bool))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Slot(0, 0x2c, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bdf0, methods::hk_seekable_stream_reader_rewind_to_mark(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Slot(0, 0x28, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_c000, methods::hk_thread_memory_buf_alloc(Ptr, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(1, 4),
                Region(0, 4),
                Slot(0, 4, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_c0f0,
        methods::hk_thread_memory_get_memory_statistics(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 8),
            Region(2, 4),
            Set32(Member(0, 4), At(2)),
            Slot(2, 0x28, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_c670, methods::hk_thread_memory_can_alloc_total(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 8),
                Region(2, 4),
                Set32(Member(0, 4), At(2)),
                Slot(2, 0x24, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d2_c6d0, methods::hk_thread_memory_buf_realloc(Ptr, u32, i32, Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Bits(1), At(3)]),
                Region(3, 4),
                Region(0, 4),
                Set32(Member(3, 0), Zero),
                Slot(0, 4, &[Sample(5)]),
                Answer(0x00d2_caa0, &[Sample(6)]),
                Slot(0, 8, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Bits(0x8000_0001), At(3)]),
                Region(3, 4),
                Region(0, 4),
                Set32(Member(3, 0), Zero),
                Slot(0, 4, &[Sample(5)]),
                Answer(0x00d2_caa0, &[Sample(6)]),
                Slot(0, 8, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_dbe0, methods::destruct_2(Ptr, u8) -> Ptr))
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
    Diff::new(entry!(0x00d2_dc10, methods::hkp_simple_closest_contact_collector_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Answer(0x00c8_5750, &[At(3)]), Slot(4,8, &[Sample(5)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00d2_dc40, methods::hkp_symmetric_agent_flip_body_collector_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Answer(0x00c8_5750, &[At(3)]), Slot(4,8, &[Sample(5)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(
        0x00d2_dda0,
        methods::hkp_bv_tree_stream_agent_cleanup(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x10),
            Answer(0x00da_42b0, &[Sample(4)]),
            Slot(0, 0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d2_de90,
        methods::hkp_bv_tree_stream_agent_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x3c),
                Region(1, 0xc),
                Set32(Member(0, 0x38), Zero),
                Answer(0x00d0_6f80, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(8)]),
                Answer(0x00d9_7250, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x3c),
                Region(1, 0x11),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Bits(1)),
                Answer(0x00d0_6f80, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(8)]),
                Answer(0x00d9_7250, &[Sample(10)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x3c),
                Region(1, 0x11),
                Set32(Member(0, 0x38), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Zero),
                Answer(0x00d9_7250, &[Sample(10)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_f240, methods::hkpmoppagent_install_table_and_call(u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), At(1), Sample(2), Sample(3)]), Region(0,4), Region(4,0x18), Region(1,4), Region(6,0x18), Region(5,0x28), Region(7,0x28), Region(10,0x14), Region(11,4), Region(12,6), Set32(Member(0,0),At(4)), Set32(Member(4,0x14),At(5)), Set32(Member(1,0),At(6)), Set32(Member(6,0x14),At(7)), Set32(Member(5,0x24),Zero), Set32(Member(7,0x24),Bits(1)), Set32(Member(10,0x10),At(11)), Set16(Member(12,4),Zero), Answer(0x00c8_5750, &[At(10)]), Slot(11,4, &[At(12)]), Answer(0x00d2_f220, &[Sample(14)])], &[Arguments(&[At(0), At(1), Sample(2), Sample(3)]), Region(0,4), Region(4,0x18), Region(1,4), Region(6,0x18), Region(5,0x28), Region(7,0x28), Region(10,0x14), Region(11,4), Region(12,6), Set32(Member(0,0),At(4)), Set32(Member(4,0x14),At(5)), Set32(Member(1,0),At(6)), Set32(Member(6,0x14),At(7)), Set32(Member(5,0x24),Zero), Set32(Member(7,0x24),Bits(0x8000_0001)), Set32(Member(10,0x10),At(11)), Set16(Member(12,4),Zero), Answer(0x00c8_5750, &[At(10)]), Slot(11,4, &[At(12)]), Answer(0x00d2_f220, &[Sample(14)])]], false).run().assert_same();
    Diff::new(entry!(0x00d2_f380, methods::hkpmoppagent_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(2, 0x14),
                    Region(3, 4),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(0, 0x14), Zero),
                    Answer(0x00c8_5750, &[At(2)]),
                    Slot(3, 0x10, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x18),
                    Region(2, 0x14),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 0x14), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d3_2ae0,
        methods::calc_statistics(u32, Ptr, u32, Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2), Zero]),
                Region(1, 0xc),
                Set8(Member(1, 0xb), Bits(0x20)),
            ],
            &[
                Arguments(&[Sample(0), At(1), Sample(2), At(3)]),
                Region(1, 0xc),
                Region(3, 4),
                Set8(Member(1, 0xb), Zero),
                Slot(3, 0x18, &[Sample(5)]),
                Answer(0x00d9_7250, &[Sample(6)]),
                Slot(3, 0x1c, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00d33210() {
    Diff::new(entry!(0x00d3_3210, methods::cleanup(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(Member(0, 0xc), At(1)),
                Slot(1, 0x24, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_3220, methods::reserve_contact_points(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x10),
                Region(2, 4),
                Set32(Member(0, 0xc), At(2)),
                Slot(2, 0x10, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_3230, methods::remove_contact_point(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Region(3, 4),
                Set32(Member(0, 0xc), At(3)),
                Slot(3, 0x14, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_3240, methods::process_contact(Ptr, u32, u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
                Region(0, 0x10),
                Region(5, 4),
                Set32(Member(0, 0xc), At(5)),
                Slot(5, 0x18, &[Sample(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_3250, methods::remove_toi(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Region(3, 4),
                Set32(Member(0, 0xc), At(3)),
                Slot(3, 0x20, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_4900, methods::hkpconvexlistagent_destruct(Ptr, u32) -> Ptr))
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
        0x00d3_4d30,
        methods::hkp_collection_collection_agent3_calc_statistics(u32, u32, u32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), At(3)]),
            Region(3, 4),
            Slot(3, 0x18, &[Sample(4)]),
            Answer(0x00d9_7250, &[Sample(5)]),
            Slot(3, 0x1c, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d3_6820,
        methods::hkp_list_agent_cleanup(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x10),
            Answer(0x00da_42b0, &[Sample(4)]),
            Slot(0, 0, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d3_6f50, methods::hkp_list_agent_scalar_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero]),
                Region(2, 0x14),
                Region(0, 0x1c),
                Region(3, 4),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 0x10, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(2, 0x14),
                Region(0, 0x1c),
                Set32(Member(2, 0x10), Bits(0x3433_0000)),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(2)]),
            ],
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(2, 0x14),
                Region(0, 0x1c),
                Region(9, 0x14),
                Region(10, 4),
                Set32(Member(2, 0x10), Bits(0x3433_0000)),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set32(Member(9, 0x10), At(10)),
                Set16(Member(0, 4), Zero),
                Answer(0x00c8_5750, &[At(2), At(9)]),
                Slot(10, 8, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d3_98c0, methods::install_table_and_call(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 0x12),
                Region(1, 4),
                Set32(Member(4, 0x10), At(5)),
                Set16(Member(6, 4), Zero),
                Set16(Member(6, 6), Zero),
                Set16(Member(6, 0xc), Zero),
                Set16(Member(6, 0xe), Zero),
                Set16(Member(6, 0x10), Zero),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
                Answer(0x00cd_72a0, &[Sample(15)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_b380, methods::install_table_and_call_2(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 0x12),
                Set32(Member(4, 0x10), At(5)),
                Set16(Member(6, 4), Zero),
                Set16(Member(6, 6), Zero),
                Set16(Member(6, 0xc), Zero),
                Set16(Member(6, 0xe), Zero),
                Set16(Member(6, 0x10), Zero),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_c380, methods::install_table_and_call_3(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 0xe),
                Set32(Member(4, 0x10), At(5)),
                Set16(Member(6, 4), Zero),
                Set16(Member(6, 6), Zero),
                Set16(Member(6, 0xc), Zero),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_c3c0, methods::hkp_sphere_box_agent_cleanup(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xe),
                    Region(3, 4),
                    Set16(Member(0, 0xc), Zero),
                    Set32(Member(0, 8), At(3)),
                    Slot(3, 0x14, &[Sample(4)]),
                    Slot(0, 0, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0xe),
                    Set16(Member(0, 0xc), Bits(0xffff)),
                    Slot(0, 0, &[Sample(5)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d3_c400, methods::hkpsphereboxagent_install_table_and_call(u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,0xe), Set32(Member(4,0x10),At(5)), Set16(Member(6,4),Zero), Set16(Member(6,6),Zero), Set16(Member(6,0xc),Zero), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_d1a0, methods::install_table_and_call_4(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 0xe),
                Region(1, 4),
                Set32(Member(4, 0x10), At(5)),
                Set16(Member(6, 4), Zero),
                Set16(Member(6, 6), Zero),
                Set16(Member(6, 0xc), Zero),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
                Answer(0x00cd_7160, &[Sample(13)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d3_d200,
        methods::hkp_sphere_triangle_agent_cleanup(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe),
                Region(3, 4),
                Set16(Member(0, 0xc), Zero),
                Set32(Member(0, 8), At(3)),
                Slot(3, 0x14, &[Sample(4)]),
                Slot(0, 0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe),
                Set16(Member(0, 0xc), Bits(0xffff)),
                Slot(0, 0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00d3d240() {
    Diff::new(entry!(0x00d3_d240, methods::hkpspheretriangleagent_install_table_and_call(u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,0xe), Region(0,4), Set32(Member(4,0x10),At(5)), Set16(Member(6,4),Zero), Set16(Member(6,6),Zero), Set16(Member(6,0xc),Zero), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)]), Answer(0x00cd_7160, &[Sample(13)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_e270, methods::install_table_and_call_5(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 0xe),
                Set32(Member(4, 0x10), At(5)),
                Set16(Member(6, 4), Zero),
                Set16(Member(6, 6), Zero),
                Set16(Member(6, 0xc), Zero),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d3_e2b0,
        methods::hkp_sphere_capsule_agent_cleanup(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe),
                Region(3, 4),
                Set16(Member(0, 0xc), Zero),
                Set32(Member(0, 8), At(3)),
                Slot(3, 0x14, &[Sample(4)]),
                Slot(0, 0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe),
                Set16(Member(0, 0xc), Bits(0xffff)),
                Slot(0, 0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d3_e2f0, methods::hkpspherecapsuleagent_install_table_and_call(u32, u32, u32, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]), Region(4,0x14), Region(5,4), Region(6,0xe), Set32(Member(4,0x10),At(5)), Set16(Member(6,4),Zero), Set16(Member(6,6),Zero), Set16(Member(6,0xc),Zero), Answer(0x00c8_5750, &[At(4)]), Slot(5,4, &[At(6)])]], false).run().assert_same();
    Diff::new(entry!(0x00d3_f620, methods::install_table_and_call_6(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
                Region(4, 0x14),
                Region(5, 4),
                Region(6, 0xe),
                Set32(Member(4, 0x10), At(5)),
                Set16(Member(6, 4), Zero),
                Set16(Member(6, 6), Zero),
                Set16(Member(6, 0xc), Zero),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 4, &[At(6)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d3_f660,
        methods::hkp_sphere_sphere_agent_cleanup(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe),
                Region(3, 4),
                Set16(Member(0, 0xc), Zero),
                Set32(Member(0, 8), At(3)),
                Slot(3, 0x14, &[Sample(4)]),
                Slot(0, 0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xe),
                Set16(Member(0, 0xc), Bits(0xffff)),
                Slot(0, 0, &[Sample(5)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_1f50, methods::hkp_gskf_agent_construct(u32, u32, u32, u32) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2), Bits(1)]),
                    Region(4, 0x14),
                    Region(5, 4),
                    Region(6, 6),
                    Set32(Member(4, 0x10), At(5)),
                    Set16(Member(6, 4), Zero),
                    Answer(0x00c8_5750, &[At(4)]),
                    Slot(5, 4, &[At(6)]),
                    Answer(0x00da_cbd0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[Sample(0), Sample(1), Sample(2), Zero]),
                    Region(4, 0x14),
                    Region(5, 4),
                    Region(10, 6),
                    Set32(Member(4, 0x10), At(5)),
                    Set16(Member(10, 4), Zero),
                    Answer(0x00c8_5750, &[At(4)]),
                    Slot(5, 4, &[At(10)]),
                    Answer(0x00da_bf10, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_29c0,
        methods::hkp_transform_agent_cleanup(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x10),
            Region(2, 4),
            Set32(Member(0, 0xc), At(2)),
            Slot(2, 0x1c, &[Sample(3)]),
            Slot(0, 0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_29e0,
        methods::hkp_transform_agent_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 0x10),
            Region(1, 4),
            Slot(1, 0xc, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_2a00,
        methods::hkp_transform_agent_invalidate_tim(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x10),
            Region(2, 4),
            Set32(Member(0, 0xc), At(2)),
            Slot(2, 0x24, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_2a10,
        methods::hkp_transform_agent_warp_time(Ptr, f32, f32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x10),
            Region(4, 4),
            Set32(Member(0, 0xc), At(4)),
            Slot(4, 0x28, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_2a40,
        methods::hkp_transform_agent_remove_point(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x10),
            Region(2, 4),
            Set32(Member(0, 0xc), At(2)),
            Slot(2, 0x2c, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_2a50,
        methods::hkp_transform_agent_commit_potential(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x10),
            Region(2, 4),
            Set32(Member(0, 0xc), At(2)),
            Slot(2, 0x30, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_2a60,
        methods::hkp_transform_agent_create_zombie(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x10),
            Region(2, 4),
            Set32(Member(0, 0xc), At(2)),
            Slot(2, 0x34, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_50f0, methods::hkp_multi_sphere_agent_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x18), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x14),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x18), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x14),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x18), Region(9,0x14), Region(10,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x14),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Set16(Member(0,4),Zero), Answer(0x00c8_5750, &[At(2), At(9)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(0x00d4_5230, methods::hkp_bv_agent_cleanup(Ptr, u32)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x14),
                    Region(2, 4),
                    Region(4, 4),
                    Set32(Member(0, 0xc), At(2)),
                    Set32(Member(0, 0x10), At(4)),
                    Slot(2, 0x1c, &[Sample(3)]),
                    Slot(4, 0x1c, &[Sample(5)]),
                    Slot(0, 0, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1)]),
                    Region(0, 0x14),
                    Region(2, 4),
                    Set32(Member(0, 0xc), At(2)),
                    Set32(Member(0, 0x10), Zero),
                    Slot(2, 0x1c, &[Sample(3)]),
                    Slot(0, 0, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_00d45270() {
    Diff::new(entry!(
        0x00d4_5270,
        methods::hkp_bv_agent_invalidate_tim(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(4, 4),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(0, 0x10), At(4)),
                Slot(2, 0x24, &[Sample(3)]),
                Slot(4, 0x24, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0xc), At(2)),
                Set32(Member(0, 0x10), Zero),
                Slot(2, 0x24, &[Sample(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_52a0,
        methods::hkp_bv_agent_warp_time(Ptr, f32, f32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x14),
                Region(4, 4),
                Region(6, 4),
                Set32(Member(0, 0xc), At(4)),
                Set32(Member(0, 0x10), At(6)),
                Slot(4, 0x28, &[Sample(5)]),
                Slot(6, 0x28, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x14),
                Region(4, 4),
                Set32(Member(0, 0xc), At(4)),
                Set32(Member(0, 0x10), Zero),
                Slot(4, 0x28, &[Sample(5)]),
            ],
        ],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_52f0,
        methods::hkp_bv_agent_remove_point(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Slot(2, 0x2c, &[Sample(3)]),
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
        0x00d4_5310,
        methods::hkp_bv_agent_commit_potential(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Slot(2, 0x30, &[Sample(3)]),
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
        0x00d4_5330,
        methods::hkp_bv_agent_create_zombie(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(2, 4),
                Set32(Member(0, 0x10), At(2)),
                Slot(2, 0x34, &[Sample(3)]),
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
        0x00d4_6770,
        methods::array_stream_writer_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Zero, Sample(2)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xc),
                Region(3, 0xc),
                Region(1, 0x11),
                Set32(Member(0, 8), At(3)),
                Set32(Member(3, 8), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Bits(1)),
                Answer(0x00d0_6f80, &[Sample(7)]),
                Slot(1, 0x14, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xc),
                Region(3, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), At(3)),
                Set32(Member(3, 8), Zero),
                Answer(0x00d0_6f80, &[Sample(7)]),
                Slot(1, 0x14, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0xc),
                Region(3, 0xc),
                Region(1, 0x11),
                Set32(Member(0, 8), At(3)),
                Set32(Member(3, 8), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_77a0, methods::hk_ref_variant_get_class(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[Arguments(&[At(0)]), Region(0, 4), Set32(Member(0, 0), Zero)],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 4),
                    Region(2, 4),
                    Set32(Member(0, 0), Bits(0x8000_0000)),
                    Set32(Global(0x0126_9b10), At(2)),
                    Slot(2, 0x10, &[Sample(3)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_77c0,
        methods::hk_builtin_type_registry_add_type(u32, u32, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(3, 4),
                Region(6, 4),
                Region(1, 0x10),
                Region(9, 4),
                Set32(Global(0x0126_9b14), At(3)),
                Set32(Global(0x0126_9b18), At(6)),
                Set32(Global(0x0126_9b10), At(9)),
                Answer(0x00d4_6d40, &[Sample(4)]),
                Slot(3, 0x1c, &[Sample(5)]),
                Slot(6, 0xc, &[Sample(7)]),
                Answer(0x00d4_6de0, &[Bits(1)]),
                Slot(9, 0xc, &[Sample(11)]),
            ],
            &[
                Arguments(&[Sample(0), Bits(0x3431_0000), Sample(2)]),
                Region(3, 4),
                Region(6, 4),
                Set32(Global(0x0126_9b14), At(3)),
                Set32(Global(0x0126_9b18), At(6)),
                Answer(0x00d4_6d40, &[Sample(4)]),
                Slot(3, 0x1c, &[Sample(5)]),
                Slot(6, 0xc, &[Sample(7)]),
                Answer(0x00d4_6de0, &[Bits(0x8000_0001)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_7820, methods::hkbuiltintyperegistry_initialize_globals() -> u32))
        .with_paths(
            &[
                &[Arguments(&[]), Set32(Global(0x0126_9b10), Zero)],
                &[
                    Arguments(&[]),
                    Set32(Global(0x0126_9b10), Bits(1)),
                    Set32(Global(0x0126_9b14), Bits(1)),
                    Set32(Global(0x0126_9b18), Zero),
                ],
                &[
                    Arguments(&[]),
                    Region(3, 0x14),
                    Region(4, 4),
                    Region(5, 6),
                    Set32(Global(0x0126_9b10), Bits(1)),
                    Set32(Global(0x0126_9b14), Bits(1)),
                    Set32(Global(0x0126_9b18), Bits(0x8000_0000)),
                    Set32(Member(3, 0x10), At(4)),
                    Set16(Member(5, 4), Zero),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 4, &[At(5)]),
                    Answer(0x00d4_78c0, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_bd60,
        methods::hk_array_install_table_and_call(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x4c),
                Region(2, 4),
                Region(7, 0x14),
                Set32(Member(1, 0x10), At(2)),
                Set32(Member(0, 0x48), Zero),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x3c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(2, 0x10, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x4c),
                Region(7, 0x14),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x48), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), Zero),
                Set32(Member(0, 0x3c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(1), At(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(0, 0x4c),
                Region(7, 0x14),
                Region(8, 4),
                Set32(Member(1, 0x10), Bits(0x3432_0000)),
                Set32(Member(0, 0x48), Bits(0x8000_0000)),
                Set32(Member(7, 0x10), At(8)),
                Set32(Member(0, 0x3c), Zero),
                Answer(0x00c8_5750, &[At(1), At(7)]),
                Slot(8, 0x10, &[Sample(12)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_d7f0, methods::hkp_motor_action_clone(Ptr, Ptr, Ptr) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Zero, At(1), Zero]),
                    Region(1, 8),
                    Set32(Member(1, 4), Zero),
                ],
                &[
                    Arguments(&[Zero, At(1), At(2)]),
                    Region(1, 8),
                    Region(2, 8),
                    Set32(Member(1, 4), Bits(1)),
                    Set32(Member(2, 4), Bits(1)),
                ],
                &[
                    Arguments(&[At(0), At(1), At(2)]),
                    Region(1, 8),
                    Region(2, 8),
                    Region(5, 0x14),
                    Region(6, 4),
                    Region(7, 6),
                    Region(9, 4),
                    Region(0, 0x39),
                    Region(13, 0x39),
                    Set32(Member(1, 4), Bits(1)),
                    Set32(Member(2, 4), Zero),
                    Set32(Member(5, 0x10), At(6)),
                    Set16(Member(7, 4), Zero),
                    Set32(Member(1, 0), At(9)),
                    Set8(Member(0, 0x38), Zero),
                    Set8(Member(13, 0x38), Zero),
                    Answer(0x00c8_5750, &[At(5)]),
                    Slot(6, 4, &[At(7)]),
                    Answer(0x00d4_d720, &[At(13)]),
                ],
            ],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_de50,
        methods::hkp_breakable_constraint_data_get_constraint_info(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1)]),
            Region(0, 0x1c),
            Region(2, 4),
            Region(1, 0x18),
            Set32(Member(0, 0x18), At(2)),
            Slot(2, 0x3c, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d4_dea0, methods::hkp_breakable_constraint_data_is_valid(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x1c),
            Region(2, 4),
            Set32(Member(0, 0x18), At(2)),
            Slot(2, 0x1c, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_3e30,
        methods::hkpballsocketchaindata_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(2, 0x14),
                Region(3, 4),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0x20), Zero),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 0x10, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(2, 0x14),
                Set32(Member(2, 0x10), Bits(0x3433_0000)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_4300,
        methods::hkp_mopp_bv_tree_shape_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 0x38),
            Region(1, 4),
            Slot(1, 0xc, &[Sample(4), Sample(6)]),
            Answer(0x00c9_0360, &[Sample(7)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d5_4420,
        methods::get_aabb_impl_2(Ptr, u32, f32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
            Region(0, 0x38),
            Region(4, 4),
            Set32(Member(0, 0x34), At(4)),
            Slot(4, 0x1c, &[Sample(5)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00d548f0() {
    Diff::new(entry!(0x00d5_48f0, methods::hk_mopp_bv_tree_shape_base_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,0x18), Region(5,0x14), Region(7,4), Set16(Member(0,4),Zero), Set32(Member(5,0x10),At(7)), Answer(0x00c9_05b0, &[Sample(4)]), Answer(0x00c8_5750, &[At(5)]), Slot(7,8, &[Sample(8)])], &[Arguments(&[At(0), Zero]), Region(0,0x18), Answer(0x00c9_05b0, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x00d5_d720, methods::hkp_convex_transform_shape_get_num_collision_spheres_impl(Ptr) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x1c), Region(1,4), Set32(Member(0,0x18),At(1)), Slot(1,0x2c, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00d5_d730,
        methods::hkp_convex_transform_shape_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 0x1c),
            Region(1, 4),
            Slot(1, 0xc, &[Sample(4)]),
            Answer(0x00c9_0360, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d5_e070, methods::hkp_tri_sampled_height_field_bv_tree_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x1c), Set32(Member(0,0x18),Bits(1)), Answer(0x00c9_05b0, &[Sample(4)])], &[Arguments(&[At(0), Zero]), Region(0,0x1c), Set32(Member(0,0x18),Zero)], &[Arguments(&[At(0), Bits(1)]), Region(0,0x1c), Region(6,0x14), Region(7,4), Set32(Member(6,0x10),At(7)), Set16(Member(0,4),Zero), Answer(0x00c8_5750, &[At(6)]), Slot(7,8, &[Sample(9)])]], false).run().assert_same();
    Diff::new(entry!(0x00d5_ee60, methods::hk_leak_detect_allocator_get_memory_statistics(Ptr, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x34), Region(2,4), Set32(Member(0,0x30),At(2)), Slot(2,0x28, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(0x00d5_ee70, methods::hk_leak_detect_allocator_get_allocated_size(Ptr, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x34), Region(3,4), Set32(Member(0,0x30),At(3)), Slot(3,0x2c, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x00d5_f640, methods::destruct_3(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0xc),
                    Region(1, 4),
                    Set32(Member(0, 4), Zero),
                    Answer(0x00dc_3980, &[Sample(2)]),
                    Slot(1, 8, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Bits(0x3431_0000)]),
                    Region(0, 8),
                    Set32(Member(0, 4), Bits(0x8000_0000)),
                    Answer(0x00dc_3980, &[Sample(2)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d6_0420, methods::hk_system_memory_block_server_allocate(Ptr, u32, Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(0x8020_1081), Zero]),
                Region(0, 0x10),
                Set32(Member(0, 0xc), Bits(0x0002_0000)),
                Set32(Member(0, 8), Bits(0x8002_0000)),
            ],
            &[
                Arguments(&[At(0), Bits(0x8020_1081), At(2)]),
                Region(0, 0x14),
                Region(2, 4),
                Region(6, 4),
                Set32(Member(0, 0xc), Zero),
                Set32(Member(0, 8), Bits(0x8002_0000)),
                Set32(Member(0, 0x10), At(6)),
                Slot(6, 4, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d6_0460, methods::hk_system_memory_block_server_free(Ptr, Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x14),
            Region(4, 4),
            Set32(Member(0, 0x10), At(4)),
            Slot(4, 8, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d6_04e0, methods::hk_system_memory_block_server_critical_alloc(Ptr, u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x14),
            Region(2, 4),
            Set32(Member(0, 0x10), At(2)),
            Slot(2, 4, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_04f0, methods::hk_system_memory_block_server_critical_free(Ptr, Ptr, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x14), Region(3,4), Set32(Member(0,0x10),At(3)), Slot(3,8, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x00d6_07b0, methods::hk_oarchive_write_raw(Ptr, Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Region(3, 4),
                Set32(Member(0, 8), At(3)),
                Slot(3, 0x10, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_07e0, methods::hk_oarchive_is_ok(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Slot(2, 0xc, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_0860, methods::hkoarchive_construct(Ptr, u32, u8) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0xd),
                Region(6, 4),
                Set16(Member(0, 6), Zero),
                Set8(Member(0, 0xc), Zero),
                Set32(Global(0x0126_8364), At(6)),
                Slot(6, 0x10, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_08a0, methods::hkoarchive_construct_2(Ptr, u32, u32, u8) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Zero]),
                Region(0, 0xd),
                Region(7, 0x14),
                Region(8, 4),
                Region(9, 6),
                Set16(Member(0, 6), Zero),
                Set8(Member(0, 0xc), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set16(Member(9, 4), Zero),
                Answer(0x00c8_5750, &[At(7)]),
                Slot(8, 4, &[At(9)]),
                Answer(0x00d2_74c0, &[Sample(11)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_0b40, methods::construct_5(Ptr, u32, u8) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Zero]),
                Region(0, 0xd),
                Region(6, 0x14),
                Region(7, 4),
                Region(8, 6),
                Set16(Member(0, 6), Zero),
                Set8(Member(0, 0xc), Zero),
                Set32(Member(6, 0x10), At(7)),
                Set16(Member(8, 4), Zero),
                Answer(0x00c8_5750, &[At(6)]),
                Slot(7, 4, &[At(8)]),
                Answer(0x00cc_06f0, &[Sample(10)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_00d62e20() {
    Diff::new(entry!(0x00d6_2e20, methods::hk_process_factory_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_26b0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_26b0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_32c0, methods::hkpworldmemoryviewer_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_3280, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_3280, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_3d60, methods::hkpvehicleviewer_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_3c50, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_3c50, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d6_45f0, methods::hkpswepttransformdisplayviewer_update_in_order(u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x14),
                Region(2, 4),
                Region(3, 6),
                Set32(Member(1, 0x10), At(2)),
                Set16(Member(3, 4), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 4, &[At(3)]),
                Answer(0x00d6_4260, &[Bits(1)]),
            ],
            &[
                Arguments(&[Sample(0)]),
                Region(1, 0x14),
                Region(2, 4),
                Region(3, 6),
                Set32(Member(1, 0x10), At(2)),
                Set16(Member(3, 4), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 4, &[At(3)]),
                Answer(0x00d6_4260, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_5180, methods::hkpsimulationislandviewer_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_4a50, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_4a50, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d6_52a0,
        methods::hkp_shape_display_viewer_set_step(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x1c),
            Slot(0, 0x10, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_5910, methods::hkpshapedisplayviewer_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_57d0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_57d0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d6_6730, methods::hkpphantomdisplayviewer_install_table_and_call() -> u32),
    )
    .with_paths(
        &[&[
            Arguments(&[]),
            Region(0, 0x14),
            Region(1, 4),
            Region(2, 0x14),
            Set32(Member(0, 0x10), At(1)),
            Set16(Member(2, 4), Zero),
            Set16(Member(2, 6), Zero),
            Answer(0x00c8_5750, &[At(0)]),
            Slot(1, 4, &[At(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_6770, methods::hkpphantomdisplayviewer_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_6430, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_6430, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_6c50, methods::hkpmousepickingviewer_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_6b90, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_6b90, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_7d60, methods::hkptoicountviewer_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_7ce0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_7ce0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_86b0, methods::hkptoicontactpointviewer_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_82d0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_82d0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_87c0, methods::hk_process_factory_update_in_order_2(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_8770, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_8770, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8890, methods::hk_process_factory_update_in_order_3(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_8840, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_8840, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_8e00, methods::hkpconvexradiusviewer_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_8b90, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_8b90, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_99c0, methods::hkpconstraintviewer_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_98b0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_98b0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_00d6a810() {
    Diff::new(entry!(0x00d6_a810, methods::hkpmidphaseviewer_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_a280, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_a280, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_ad00, methods::hkpbroadphaseviewer_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_a940, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00d6_a940, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d7_4dd0,
        methods::hkgpconvexhull_set_owned_object(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 4),
                Set32(Member(0, 0x10), At(1)),
                Slot(1, 0, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d8_61c0, methods::clone(Ptr) -> Ptr))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(1, 0x14),
                Region(2, 4),
                Region(3, 0x1d),
                Region(0, 0x1d),
                Set32(Member(1, 0x10), At(2)),
                Set16(Member(3, 4), Zero),
                Set16(Member(3, 6), Zero),
                Set8(Member(0, 8), Zero),
                Set8(Member(3, 8), Zero),
                Set8(Member(0, 0x1c), Zero),
                Set8(Member(3, 0x1c), Zero),
                Answer(0x00c8_5750, &[At(1)]),
                Slot(2, 4, &[At(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_7b90, methods::install_table_and_call_7() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 0x1c),
                Set32(Member(0, 0x10), At(1)),
                Set16(Member(2, 4), Zero),
                Set16(Member(2, 6), Zero),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_21e0, methods::get_slot_2(u32, Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]),
                Region(1, 4),
                Region(4, 4),
                Set32(Member(1, 0), At(4)),
                Slot(4, 0x1c, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_2230, methods::get_slot_3(u32, Ptr, u32, Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2), At(3)]),
                Region(1, 4),
                Region(3, 4),
                Slot(3, 0xc, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_2250, methods::get_slot_4(u32, Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(3, 4),
                Set32(Member(1, 0), At(3)),
                Slot(3, 0x24, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_2270, methods::get_slot_5(u32, Ptr, f32, f32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2), Sample(3), Sample(4)]),
                Region(1, 4),
                Region(5, 4),
                Set32(Member(1, 0), At(5)),
                Slot(5, 0x28, &[Sample(6)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_22a0, methods::get_slot_6(u32, Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(3, 4),
                Set32(Member(1, 0), At(3)),
                Slot(3, 0x2c, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_22c0, methods::get_slot_7(u32, Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(3, 4),
                Set32(Member(1, 0), At(3)),
                Slot(3, 0x30, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_22e0, methods::get_slot_8(u32, Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 4),
                Region(3, 4),
                Set32(Member(1, 0), At(3)),
                Slot(3, 0x34, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_2380, methods::get_step_2(Ptr, u32, Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), At(2), Sample(3), Sample(4)]),
                Region(2, 4),
                Region(0, 0x10),
                Region(5, 4),
                Set32(Member(2, 0), At(5)),
                Slot(5, 0x18, &[Sample(9)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d9_7070,
        methods::hkp_broad_phase_enable_multi_threading(Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Region(4, 4),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(3, 0x10), At(4)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[Sample(5)]),
                Answer(0x00cf_6d30, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(3, 0x14),
                Region(4, 4),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(3, 0x10), At(4)),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 4, &[Bits(1)]),
                Answer(0x00cf_6da0, &[Sample(6)]),
                Answer(0x00cf_6d30, &[Sample(7)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d9_70c0, methods::hkp_broad_phase_destruct(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(4, 0x14),
                    Region(5, 4),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set32(Member(4, 0x10), At(5)),
                    Answer(0x00fd_f058, &[Sample(3)]),
                    Answer(0x00c8_5750, &[At(4)]),
                    Slot(5, 8, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_7850, methods::hk_kd_tree_destructor(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x28),
                    Region(2, 4),
                    Region(7, 0x14),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(0, 0x24), Zero),
                    Set32(Member(7, 0x10), Zero),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7)]),
                    Slot(2, 0x10, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x28),
                    Region(7, 0x14),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x24), Bits(0x8000_0000)),
                    Set32(Member(7, 0x10), Zero),
                    Set32(Member(0, 8), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1), At(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x28),
                    Region(7, 0x14),
                    Region(8, 4),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x24), Bits(0x8000_0000)),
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
}

#[test]
fn slots_from_00d98360() {
    Diff::new(entry!(0x00d9_8360, methods::hk_kd_tree_collidable_ray_bundle_caster_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Answer(0x00c8_5750, &[At(3)]), Slot(4,8, &[Sample(5)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00d9_a270, methods::destruct_5(Ptr, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 8),
                    Region(4, 0x14),
                    Region(5, 4),
                    Set32(Member(4, 0x10), At(5)),
                    Answer(0x00c8_5750, &[At(4)]),
                    Slot(5, 8, &[Sample(6)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 8)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d9_fb50,
        methods::hkp_default_toi_resource_mgr_calc_content_statistics(Ptr, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1), Sample(2)]),
            Region(1, 4),
            Slot(1, 0x18, &[Sample(3)]),
            Slot(1, 0x1c, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d9_fc30,
        methods::hkp_default_toi_resource_mgr_end_toi_and_free_resources(Ptr, u32, u32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
            Region(0, 0xc),
            Region(3, 0x1c),
            Region(6, 0x1c),
            Region(7, 4),
            Set32(Member(6, 0x18), At(7)),
            Answer(0x00c8_5750, &[At(6)]),
            Slot(7, 0x10, &[Sample(8)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00da_06d0, methods::update_step(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x5c),
                    Region(2, 4),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(0, 0x58), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 0x10, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x5c),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x58), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_0800, methods::hk_localframe_group_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,6), Region(4,0x14), Region(6,4), Set16(Member(0,4),Zero), Set32(Member(4,0x10),At(6)), Answer(0x00cb_0c00, &[Sample(2)]), Answer(0x00c8_5750, &[At(4)]), Slot(6,8, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(0,4), Answer(0x00cb_0c00, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00da_2560,
        methods::hk_display_geometry_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(4, 0x14),
                Region(5, 4),
                Set32(Member(0, 8), Bits(1)),
                Set32(Member(4, 0x10), At(5)),
                Answer(0x00cc_e530, &[Sample(3)]),
                Answer(0x00c8_5750, &[At(4)]),
                Slot(5, 8, &[Sample(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Set32(Member(0, 8), Zero),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00da_2de0, methods::open_socket_00da2de0(Ptr) -> bool))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Slot(0, 0x10, &[Sample(1)]),
                Answer(0x00ee_6d4a, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_2e10, methods::hk_bsd_socket_read(Ptr, u32, u32) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(u32::MAX)),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                    Answer(0x00ee_6d56, &[Sample(4)]),
                    Answer(0x00ee_6d50, &[Sample(5)]),
                    Slot(0, 0x10, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                    Answer(0x00ee_6d56, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                    Answer(0x00ee_6d56, &[Bits(0x8000_0001)]),
                    Answer(0x00ee_6d50, &[Bits(0x2733)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_2e60, methods::hk_bsd_socket_write(Ptr, u32, u32) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Bits(u32::MAX)),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                    Answer(0x00ee_6d5c, &[Sample(4)]),
                    Answer(0x00ee_6d50, &[Sample(5)]),
                    Slot(0, 0x10, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                    Answer(0x00ee_6d5c, &[Bits(1)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Sample(2)]),
                    Region(0, 0x24),
                    Set32(Member(0, 0x20), Zero),
                    Answer(0x00ee_6d5c, &[Bits(0x8000_0001)]),
                    Answer(0x00ee_6d50, &[Bits(0x2733)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00da_6de0,
        methods::hk_list_agent3_calc_statistics(u32, u32, u32, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), At(3)]),
            Region(3, 4),
            Slot(3, 0x18, &[Sample(4)]),
            Answer(0x00d9_7250, &[Sample(5)]),
            Slot(3, 0x1c, &[Sample(6)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_7150,
        methods::hkp_symmetric_agent_flip_body_collector_add_cd_body_pair(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0xc),
            Region(3, 5),
            Set32(Member(0, 8), At(3)),
            Set8(Member(3, 4), Zero),
            Set8(Member(0, 4), Zero),
            Slot(3, 4, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_be90,
        methods::hkp_gsk_base_agent_cleanup(Ptr, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 4),
                Slot(0, 0, &[Sample(2)]),
            ],
            &[Arguments(&[Zero, Sample(1)])],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_caf0,
        methods::hkp_gskf_agent_cleanup(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0xc),
            Answer(0x00da_d640, &[Sample(3)]),
            Slot(0, 0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_8540, methods::hk_array_construct(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Region(9, 0x14),
                    Region(12, 0x14),
                    Region(13, 4),
                    Set16(Member(0, 6), Zero),
                    Set32(Member(12, 0x10), At(13)),
                    Answer(0x00c8_5750, &[At(9), At(12)]),
                    Answer(0x00cb_2030, &[Sample(11)]),
                    Slot(13, 4, &[Zero]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x24),
                    Region(9, 0x14),
                    Region(12, 0x14),
                    Region(13, 4),
                    Region(14, 0x1c),
                    Set16(Member(0, 6), Zero),
                    Set32(Member(12, 0x10), At(13)),
                    Answer(0x00c8_5750, &[At(9), At(12)]),
                    Answer(0x00cb_2030, &[Sample(11)]),
                    Slot(13, 4, &[At(14)]),
                    Answer(0x00d8_7790, &[Sample(16), Sample(20)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00db_bb40, methods::hk_data_object_native_get_member_value(Ptr, Ptr, u32) -> Ptr),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 4),
            Region(1, 8),
            Slot(0, 0x20, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00dbd730() {
    Diff::new(entry!(0x00db_d730, methods::sub_stream_is_ok(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Slot(2, 0xc, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_d750, methods::sub_stream_write(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Region(3, 4),
                Set32(Member(0, 8), At(3)),
                Slot(3, 0x10, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_d760, methods::sub_stream_flush(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(1, 4),
                Set32(Member(0, 8), At(1)),
                Slot(1, 0x14, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_d770, methods::sub_stream_seek_tell_supported(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Slot(2, 0x18, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_d790, methods::sub_stream_seek(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Sample(1), Zero]),
                    Region(0, 0x10),
                    Region(3, 4),
                    Set32(Member(0, 8), At(3)),
                    Slot(3, 0x1c, &[Sample(5)]),
                ],
                &[
                    Arguments(&[At(0), Sample(1), Bits(0x8000_0000)]),
                    Region(0, 0xc),
                    Region(3, 4),
                    Set32(Member(0, 8), At(3)),
                    Slot(3, 0x1c, &[Sample(6)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_d7d0, methods::sub_stream_tell(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Region(1, 4),
                Set32(Member(0, 8), At(1)),
                Slot(1, 0x20, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_c670, methods::hk_istream_construct(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(4, 4),
                Set16(Member(0, 6), Zero),
                Set32(Global(0x0126_8364), At(4)),
                Slot(4, 0xc, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dc_d140,
        methods::hkp_mesh_shape_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x40),
                Region(1, 4),
                Set32(Member(0, 0x3c), Zero),
                Answer(0x00d0_6f80, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(8)]),
                Answer(0x00d2_13e0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x40),
                Region(1, 0x11),
                Set32(Member(0, 0x3c), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Bits(1)),
                Answer(0x00d0_6f80, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(8)]),
                Answer(0x00d2_13e0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x40),
                Region(1, 0x11),
                Set32(Member(0, 0x3c), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Zero),
                Answer(0x00d2_13e0, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_52a0, methods::hkpmoppshapemediator_construct(Ptr, u32) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x10),
                Region(1, 4),
                Set16(Member(0, 6), Zero),
                Slot(1, 4, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_5d50, methods::hkpmoppcachedshapemediator_construct(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set16(Member(0, 6), Zero),
                Slot(1, 4, &[Sample(8)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dd_5d90,
        methods::hkpmoppcachedshapemediator_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(3, 0x14),
                Region(4, 4),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0x10), Zero),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 0x10, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Region(3, 0x14),
                Set32(Member(3, 0x10), Bits(0x3434_0000)),
                Set32(Member(0, 0x10), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_5e60, methods::hkp_convex_translate_shape_get_num_collision_spheres_impl(Ptr) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x1c), Region(1,4), Set32(Member(0,0x18),At(1)), Slot(1,0x2c, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00dd_5e70,
        methods::hkp_convex_translate_shape_calc_content_statistics(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), At(1), Sample(2)]),
            Region(0, 0x1c),
            Region(1, 4),
            Slot(1, 0xc, &[Sample(4)]),
            Answer(0x00c9_0360, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_8fa0, methods::install_table_and_call_8() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 8),
                Set32(Member(0, 0x10), At(1)),
                Set16(Member(2, 4), Zero),
                Set16(Member(2, 6), Zero),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_90d0, methods::hk_i_archive_read_raw(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Region(3, 4),
                Set32(Member(0, 8), At(3)),
                Slot(3, 0x10, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_90e0, methods::hk_i_archive_is_ok(Ptr, Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0xc),
                Region(2, 4),
                Set32(Member(0, 8), At(2)),
                Slot(2, 0xc, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn slots_from_00dd9160() {
    Diff::new(entry!(0x00dd_9160, methods::hk_i_archive_construct(u32, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xd),
                Region(6, 4),
                Set16(Member(0, 6), Zero),
                Set8(Member(0, 0xc), Zero),
                Set32(Global(0x0126_8364), At(6)),
                Slot(6, 0xc, &[Sample(7)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_91a0, methods::hk_i_archive_construct_2(u32, u32, u32, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0xd),
                Region(7, 0x14),
                Region(8, 4),
                Region(9, 6),
                Set16(Member(0, 6), Zero),
                Set8(Member(0, 0xc), Zero),
                Set32(Member(7, 0x10), At(8)),
                Set16(Member(9, 4), Zero),
                Answer(0x00c8_5750, &[At(7)]),
                Slot(8, 4, &[At(9)]),
                Answer(0x00e0_5b40, &[Sample(11)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_9460, methods::hk_process_factory_construct(Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Region(7, 0x14),
                    Region(8, 4),
                    Set16(Member(0, 6), Zero),
                    Set32(Member(7, 0x10), At(8)),
                    Answer(0x00c8_5750, &[At(7)]),
                    Slot(8, 4, &[Bits(1)]),
                    Answer(0x00cf_6da0, &[Sample(10)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x1c),
                    Region(7, 0x14),
                    Region(8, 4),
                    Set16(Member(0, 6), Zero),
                    Set32(Member(7, 0x10), At(8)),
                    Answer(0x00c8_5750, &[At(7)]),
                    Slot(8, 4, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_9550, methods::hkprocessfactory_update_in_order() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 6),
                Set32(Member(0, 0x10), At(1)),
                Set16(Member(2, 4), Zero),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
                Answer(0x00dd_9460, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00dd_9cc0, methods::hk_server_debug_display_handler_construct(u32, u32) -> u32),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(6, 0x14),
                Region(7, 4),
                Set16(Member(0, 6), Zero),
                Set32(Member(6, 0x10), At(7)),
                Answer(0x00c8_5750, &[At(6)]),
                Slot(7, 4, &[Bits(1)]),
                Answer(0x00cf_6da0, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(6, 0x14),
                Region(7, 4),
                Set16(Member(0, 6), Zero),
                Set32(Member(6, 0x10), At(7)),
                Answer(0x00c8_5750, &[At(6)]),
                Slot(7, 4, &[Zero]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_9d20, methods::hk_base_object_destruct_2(u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Region(5, 0x14),
                    Region(6, 4),
                    Set32(Member(0, 0x10), Bits(1)),
                    Set32(Member(5, 0x10), At(6)),
                    Answer(0x00fd_f058, &[Sample(4)]),
                    Answer(0x00c8_5750, &[At(5)]),
                    Slot(6, 8, &[Sample(7)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0x14),
                    Set32(Member(0, 0x10), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00dd_a6e0, methods::hk_display_serialize_o_stream_constructor(Ptr, u32) -> Ptr),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(2, 0x14),
            Region(3, 4),
            Region(4, 6),
            Region(0, 0xc),
            Set32(Member(2, 0x10), At(3)),
            Set16(Member(4, 4), Zero),
            Answer(0x00c8_5750, &[At(2)]),
            Slot(3, 4, &[At(4)]),
            Answer(0x00d2_7460, &[Sample(6)]),
            Answer(0x00d6_0830, &[Sample(7)]),
            Answer(0x00c9_05b0, &[Sample(10)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00dd_b710, methods::hkinspectprocess_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00dd_b600, &[Zero]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00dd_b600, &[Bits(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_c160, methods::hkstatisticsprocess_update_in_order(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00dd_bf00, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00dd_bf00, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_cb90, methods::hk_process_factory_update_in_order_4(u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00dd_caf0, &[Bits(1)]),
                ],
                &[
                    Arguments(&[Sample(0)]),
                    Region(1, 0x14),
                    Region(2, 4),
                    Region(3, 6),
                    Set32(Member(1, 0x10), At(2)),
                    Set16(Member(3, 4), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 4, &[At(3)]),
                    Answer(0x00dd_caf0, &[Zero]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_fcd0, methods::hkpshapedisplaybuilder_install_table_and_call() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 0x14),
                Set32(Member(0, 0x10), At(1)),
                Set16(Member(2, 4), Zero),
                Set16(Member(2, 6), Zero),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_10b0, methods::hk_base_object_destruct_3(u32, u32) -> u32))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 6),
                    Region(3, 0x14),
                    Region(4, 4),
                    Set32(Member(3, 0x10), At(4)),
                    Set16(Member(0, 4), Zero),
                    Answer(0x00c8_5750, &[At(3)]),
                    Slot(4, 8, &[Sample(6)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 4)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_43e0, methods::hkpconvexradiusbuilder_install_table_and_call() -> u32))
        .with_paths(
            &[&[
                Arguments(&[]),
                Region(0, 0x14),
                Region(1, 4),
                Region(2, 0x14),
                Set32(Member(0, 0x10), At(1)),
                Set16(Member(2, 4), Zero),
                Set16(Member(2, 6), Zero),
                Answer(0x00c8_5750, &[At(0)]),
                Slot(1, 4, &[At(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00de_e6c0, methods::hk_geometry_processing_internals_nearest_feature_policy_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,4), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Answer(0x00c8_5750, &[At(3)]), Slot(4,8, &[Sample(5)])], &[Arguments(&[At(0), Zero]), Region(0,4)]], false).run().assert_same();
    Diff::new(entry!(0x00df_71d0, methods::deleting_destructor_00df71d0(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x10),
                    Region(6, 0x14),
                    Region(7, 4),
                    Set32(Member(6, 0x10), At(7)),
                    Answer(0x00c8_5750, &[At(6)]),
                    Slot(7, 8, &[Sample(8)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_8960, methods::deleting_destructor_00df8960(Ptr, u8) -> Ptr))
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
}

#[test]
fn slots_from_00df9470() {
    Diff::new(
        entry!(0x00df_9470, methods::hk_cpu_world_ray_cast_collector_destruct(Ptr, u8) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 0x10),
                Region(6, 0x14),
                Region(7, 4),
                Set32(Member(6, 0x10), At(7)),
                Answer(0x00c8_5750, &[At(6)]),
                Slot(7, 8, &[Sample(8)]),
            ],
            &[Arguments(&[At(0), Zero]), Region(0, 0x10)],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_b6d0, methods::hka_animation_get_extracted_motion_reference_frame(Ptr, f32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x1c), Region(3,4), Set32(Member(0,0x18),At(3)), Slot(3,0xc, &[Sample(4)])]], true).run().assert_same();
    Diff::new(entry!(0x00df_b6f0, methods::hkawaveletcompressedanimationclass_get_offset(Ptr, f32, f32, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Region(0,0x1c), Region(5,4), Set32(Member(0,0x18),At(5)), Slot(5,0x10, &[Sample(6)])]], true).run().assert_same();
    Diff::new(entry!(0x00df_bac0, methods::update_step_2(Ptr)))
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
    Diff::new(entry!(0x00df_c080, methods::hkp_vehicle_default_brake_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x14), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x10),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x14), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x10),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x14), Region(9,0x14), Region(11,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x10),Bits(0x8000_0000)), Set16(Member(0,4),Zero), Set32(Member(9,0x10),At(11)), Answer(0x00c8_5750, &[At(2), At(9)]), Slot(11,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(0x00df_c2c0, methods::hkp_tyremarks_wheel_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(0,0x1c), Region(3,0x14), Region(4,4), Set32(Member(3,0x10),At(4)), Set32(Member(0,0x18),Zero), Answer(0x00c8_5750, &[At(3)]), Slot(4,0x10, &[Sample(8)])], &[Arguments(&[At(0), Zero]), Region(0,0x1c), Region(3,0x14), Set32(Member(3,0x10),Bits(0x3434_0000)), Set32(Member(0,0x18),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(3)])], &[Arguments(&[At(0), Bits(1)]), Region(0,0x1c), Region(3,0x14), Region(9,0x14), Region(10,4), Set32(Member(3,0x10),Bits(0x3434_0000)), Set32(Member(0,0x18),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Set16(Member(0,4),Zero), Answer(0x00c8_5750, &[At(3), At(9)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(0x00df_d130, methods::hkp_multi_ray_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x1c), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x18),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x1c), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x18),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x1c), Region(9,0x14), Region(10,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x18),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Set16(Member(0,4),Zero), Answer(0x00c8_5750, &[At(2), At(9)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(0x00df_ee20, methods::hkp_vehicle_default_steering_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x1c), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x18),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x1c), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x18),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x1c), Region(9,0x14), Region(11,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x18),Bits(0x8000_0000)), Set16(Member(0,4),Zero), Set32(Member(9,0x10),At(11)), Answer(0x00c8_5750, &[At(2), At(9)]), Slot(11,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(0x00df_f470, methods::deleting_destructor_00dff470(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x18),
                    Region(7, 0x14),
                    Region(9, 4),
                    Set16(Member(0, 4), Zero),
                    Set32(Member(7, 0x10), At(9)),
                    Answer(0x00c8_5750, &[At(7)]),
                    Slot(9, 8, &[Sample(10)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1180, methods::hkp_compressed_sampled_height_field_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x6c), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x68),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)]), Answer(0x00d2_4660, &[Sample(8)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x6c), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x68),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)]), Answer(0x00d2_4660, &[Sample(8)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x6c), Region(9,0x14), Region(10,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x68),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Set16(Member(0,4),Zero), Answer(0x00c8_5750, &[At(2), At(9)]), Answer(0x00d2_4660, &[Sample(8)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(
        0x00e0_1750,
        methods::hkx_texture_inplace_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(3, 0x14),
                Region(0, 0x18),
                Region(4, 4),
                Set32(Member(3, 0x10), At(4)),
                Set32(Member(0, 0x14), Zero),
                Answer(0x00cb_0c00, &[Sample(1), Sample(2)]),
                Answer(0x00c8_5750, &[At(3)]),
                Slot(4, 0x10, &[Sample(8)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(3, 0x14),
                Region(0, 0x18),
                Set32(Member(3, 0x10), Bits(0x3434_0000)),
                Set32(Member(0, 0x14), Bits(0x8000_0000)),
                Answer(0x00cb_0c00, &[Sample(1), Sample(2)]),
                Answer(0x00c8_5750, &[At(3)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e0_1870, methods::hkx_texture_file_scalar_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .with_paths(
        &[
            &[
                Arguments(&[At(0), Bits(1)]),
                Region(0, 6),
                Region(6, 0x14),
                Region(8, 4),
                Set16(Member(0, 4), Zero),
                Set32(Member(6, 0x10), At(8)),
                Answer(0x00cb_0c00, &[Sample(2), Sample(3), Sample(4)]),
                Answer(0x00c8_5750, &[At(6)]),
                Slot(8, 8, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), Zero]),
                Region(0, 4),
                Answer(0x00cb_0c00, &[Sample(2), Sample(3), Sample(4)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_25a0, methods::hkx_vertex_vector_data_channel_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x14), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x10),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x14), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x10),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x14), Region(9,0x14), Region(11,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x10),Bits(0x8000_0000)), Set16(Member(0,4),Zero), Set32(Member(9,0x10),At(11)), Answer(0x00c8_5750, &[At(2), At(9)]), Slot(11,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(0x00e0_2650, methods::hkx_animated_matrix_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x14), Region(3,4), Set32(Member(2,0x10),At(3)), Set32(Member(0,0x10),Zero), Answer(0x00c8_5750, &[At(2)]), Slot(3,0x10, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(2,0x14), Region(0,0x14), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x10),Bits(0x8000_0000)), Answer(0x00c8_5750, &[At(2)])], &[Arguments(&[At(0), Bits(1)]), Region(2,0x14), Region(0,0x14), Region(9,0x14), Region(10,4), Set32(Member(2,0x10),Bits(0x3433_0000)), Set32(Member(0,0x10),Bits(0x8000_0000)), Set32(Member(9,0x10),At(10)), Set16(Member(0,4),Zero), Answer(0x00c8_5750, &[At(2), At(9)]), Slot(10,8, &[Sample(12)])]], false).run().assert_same();
    Diff::new(entry!(0x00e0_2a40, methods::hk_platform_object_writer_write_raw(Ptr, Ptr, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[Sample(0), At(1), Sample(2), Sample(3)]), Region(1,4), Slot(1,0x10, &[Sample(4)])]], false).run().assert_same();
    Diff::new(entry!(0x00e0_4e70, methods::hk_object_resource_steal_contents_pointer(Ptr, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2)]), Region(0,0x10), Slot(0,0x18, &[Sample(3)])]], false).run().assert_same();
}

#[test]
fn slots_from_00e04f10() {
    Diff::new(entry!(0x00e0_4f10, methods::hkobjectresource_construct(Ptr, Ptr) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x18),
                    Region(1, 8),
                    Region(8, 4),
                    Set16(Member(0, 6), Zero),
                    Set32(Global(0x0126_8b08), At(8)),
                    Slot(8, 0x10, &[Bits(1)]),
                    Answer(0x00c9_0510, &[Sample(10)]),
                    Slot(8, 0xc, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x18),
                    Region(1, 8),
                    Region(8, 4),
                    Set16(Member(0, 6), Zero),
                    Set32(Global(0x0126_8b08), At(8)),
                    Slot(8, 0x10, &[Zero]),
                    Slot(8, 0xc, &[Sample(12)]),
                ],
                &[
                    Arguments(&[At(0), At(1)]),
                    Region(0, 0x18),
                    Region(1, 8),
                    Region(8, 4),
                    Set16(Member(0, 6), Zero),
                    Set32(Global(0x0126_8b08), At(8)),
                    Slot(8, 0x10, &[Sample(9)]),
                    Slot(8, 0xc, &[Bits(1)]),
                    Answer(0x00c9_0510, &[Sample(13)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_63e0,
        methods::hkp_constraint_chain_instance_action_entity_removed_callback(Ptr, Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x1c),
            Region(2, 4),
            Set32(Member(0, 0x18), At(2)),
            Slot(2, 0x10, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_6650,
        methods::hkp_mopp_code_generator_destructor(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(3, 0x14),
                Region(6, 0x14),
                Set32(Member(0, 0x10), Bits(1)),
                Set32(Member(6, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(3), At(6)]),
                Answer(0x00c8_56c0, &[Sample(5)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(6, 0x14),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(6, 0x10), Zero),
                Set32(Member(0, 0x1c), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(6)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x20),
                Region(6, 0x14),
                Region(7, 4),
                Set32(Member(0, 0x10), Zero),
                Set32(Member(6, 0x10), At(7)),
                Set32(Member(0, 0x1c), Zero),
                Answer(0x00c8_5750, &[At(6)]),
                Slot(7, 0x10, &[Sample(11)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_9450,
        methods::hkp_mopp_default_assembler_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Region(2, 0x14),
                Region(3, 4),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0x48), Zero),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 0x10, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x4c),
                Region(2, 0x14),
                Set32(Member(2, 0x10), Bits(0x3433_0000)),
                Set32(Member(0, 0x48), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e1_14c0, methods::hkgpmesh_destruct(Ptr)))
        .family(&HAVOK)
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe8),
                    Region(1, 4),
                    Set32(Member(0, 0xe4), At(1)),
                    Slot(1, 0, &[Sample(2)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(0, 0xe8),
                    Set32(Member(0, 0xe4), Zero),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e2_df80, methods::hk_container_resource_map_find_object_by_name(Ptr, u32, Ptr) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1), At(2)]), Region(2,4), Region(4,4), Answer(0x00d8_7800, &[At(4)]), Slot(4,0x1c, &[Sample(5)]), Slot(4,0x18, &[Sample(6)])], &[Arguments(&[Sample(0), Sample(1), Zero]), Answer(0x00d8_7800, &[Zero])], &[Arguments(&[Sample(0), Sample(1), Zero]), Region(4,4), Answer(0x00d8_7800, &[At(4)]), Slot(4,0x18, &[Sample(6)])]], false).run().assert_same();
    Diff::new(entry!(0x00e2_f8e0, methods::hka_wavelet_compressed_animation_sample_tracks(Ptr, f32, u32, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]), Region(0,0x18), Slot(0,0x10, &[Sample(7)])]], true).run().assert_same();
    Diff::new(entry!(
        0x00e3_2ee0,
        methods::hka_spline_compressed_animation_sample_tracks(Ptr, f32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Region(0, 0x18),
            Slot(0, 0x10, &[Sample(7)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_4a60,
        methods::sample_tracks(Ptr, f32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Region(0, 0x18),
            Slot(0, 0x10, &[Sample(7)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e3_6f50, methods::hkp_vehicle_instance_get_phantoms(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x40),
                Region(2, 4),
                Set32(Member(0, 0x3c), At(2)),
                Slot(2, 0x14, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e3_6f60,
        methods::hkpvehicleinstance_initialize_offset(Ptr, f32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), At(2)]),
            Region(0, 0xb1),
            Region(2, 0xe),
            Region(6, 4),
            Set8(Member(0, 0xb0), Zero),
            Set8(Member(2, 0xd), Zero),
            Set32(Member(0, 0x20), At(6)),
            Slot(6, 0xc, &[Sample(7)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_7080,
        methods::hkpvehicleinstance_set_offset(Ptr, f32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2)]),
            Region(0, 0x3c),
            Region(3, 4),
            Set32(Member(0, 0x38), At(3)),
            Slot(3, 0xc, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_71a0,
        methods::hkpvehicleinstance_set_offset_2(Ptr, f32, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), At(3)]),
            Region(0, 0x38),
            Region(3, 4),
            Region(4, 4),
            Set32(Member(0, 0x34), At(4)),
            Slot(4, 0xc, &[Sample(6)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_78e0,
        methods::hkp_vehicle_instance_add_to_world(Ptr, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x40),
            Region(4, 4),
            Set32(Member(0, 0x3c), At(4)),
            Answer(0x00c9_14d0, &[Sample(3)]),
            Slot(4, 0x20, &[Sample(5)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_b0a0,
        methods::hkpstiffspringchaindata_destruct(Ptr)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(2, 0x14),
                Region(3, 4),
                Set32(Member(2, 0x10), At(3)),
                Set32(Member(0, 0x20), Zero),
                Answer(0x00c8_5750, &[At(2)]),
                Slot(3, 0x10, &[Sample(7)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0x24),
                Region(2, 0x14),
                Set32(Member(2, 0x10), Bits(0x3433_0000)),
                Set32(Member(0, 0x20), Bits(0x8000_0000)),
                Answer(0x00c8_5750, &[At(2)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e3_c620,
        methods::hkp_multi_ray_shape_calc_content_statistics(Ptr, Ptr, u32)
    ))
    .with_paths(
        &[
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x1c),
                Region(1, 4),
                Set32(Member(0, 0x18), Zero),
                Answer(0x00d0_6f80, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(8)]),
                Answer(0x00c9_0360, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x1c),
                Region(1, 0x11),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Bits(1)),
                Answer(0x00d0_6f80, &[Sample(6)]),
                Slot(1, 0x14, &[Sample(8)]),
                Answer(0x00c9_0360, &[Sample(9)]),
            ],
            &[
                Arguments(&[At(0), At(1), Sample(2)]),
                Region(0, 0x1c),
                Region(1, 0x11),
                Set32(Member(0, 0x18), Bits(0x8000_0000)),
                Set8(Member(1, 0x10), Zero),
                Answer(0x00c9_0360, &[Sample(9)]),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn slots_from_00e3f920() {
    Diff::new(entry!(
        0x00e3_f920,
        methods::sample_tracks_2(Ptr, f32, u32, u32, u32)
    ))
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1), Sample(2), Sample(3), Sample(4)]),
            Region(0, 0x18),
            Slot(0, 0x10, &[Sample(7)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e4_4c70,
        methods::hkpprojectilegun_set_offset(Ptr)
    ))
    .family(&HAVOK)
    .with_paths(
        &[
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd),
                Set8(Member(0, 0xc), Zero),
                Slot(0, 0xc, &[Sample(2)]),
            ],
            &[
                Arguments(&[At(0)]),
                Region(0, 0xd),
                Set8(Member(0, 0xc), Bits(1)),
            ],
        ],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_6340, methods::deleting_destructor(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Zero]),
                    Region(2, 0x14),
                    Region(0, 0x2c),
                    Region(3, 4),
                    Set32(Member(2, 0x10), At(3)),
                    Set32(Member(0, 0x28), Zero),
                    Answer(0x00c8_5750, &[At(2)]),
                    Slot(3, 0x10, &[Sample(7)]),
                    Answer(0x00e4_66e0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Zero]),
                    Region(2, 0x14),
                    Region(0, 0x2c),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(2)]),
                    Answer(0x00e4_66e0, &[Sample(8)]),
                ],
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(2, 0x14),
                    Region(0, 0x2c),
                    Region(9, 0x14),
                    Region(10, 4),
                    Set32(Member(2, 0x10), Bits(0x3433_0000)),
                    Set32(Member(0, 0x28), Bits(0x8000_0000)),
                    Set32(Member(9, 0x10), At(10)),
                    Set16(Member(0, 4), Zero),
                    Answer(0x00c8_5750, &[At(2), At(9)]),
                    Answer(0x00e4_66e0, &[Sample(8)]),
                    Slot(10, 8, &[Sample(12)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_6e30, methods::invoke_find_agent(Ptr, u32)))
        .with_paths(
            &[
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x10),
                    Region(2, 4),
                    Set32(Member(1, 0xc), At(2)),
                    Slot(2, 0x20, &[Bits(0xb)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x1c),
                    Region(2, 4),
                    Set32(Member(1, 0xc), At(2)),
                    Slot(2, 0x20, &[Zero]),
                    Answer(0x00cf_dd70, &[Sample(6)]),
                ],
                &[
                    Arguments(&[Sample(0), At(1)]),
                    Region(1, 0x1c),
                    Region(2, 4),
                    Set32(Member(1, 0xc), At(2)),
                    Slot(2, 0x20, &[Zero]),
                    Answer(0x00cf_dd70, &[Bits(1)]),
                    Answer(0x00cc_1160, &[Sample(7)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_afa0, methods::hk_align_scene_to_node_options_scalar_deleting_destructor(Ptr, u8) -> Ptr)).with_paths(&[&[Arguments(&[At(0), Bits(1)]), Region(0,6), Region(4,0x14), Region(5,4), Set32(Member(4,0x10),At(5)), Set16(Member(0,4),Zero), Answer(0x00cb_0c00, &[Sample(2)]), Answer(0x00c8_5750, &[At(4)]), Slot(5,8, &[Sample(7)])], &[Arguments(&[At(0), Zero]), Region(0,4), Answer(0x00cb_0c00, &[Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00e4_e3c0, methods::deleting_destructor_00e4e3c0(Ptr, u8) -> Ptr))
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
    Diff::new(entry!(0x00e6_0c30, methods::destruct_10(Ptr, u8) -> Ptr))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0), Bits(1)]),
                    Region(0, 0x18),
                    Region(4, 0x14),
                    Region(6, 4),
                    Set16(Member(0, 4), Zero),
                    Set32(Member(4, 0x10), At(6)),
                    Answer(0x00c8_5750, &[At(4)]),
                    Slot(6, 8, &[Sample(7)]),
                ],
                &[Arguments(&[At(0), Zero]), Region(0, 0x18)],
            ],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_5ea0, methods::release(Ptr)))
        .with_paths(
            &[
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x40),
                    Region(2, 4),
                    Set32(Member(1, 0x10), At(2)),
                    Set32(Member(0, 0x3c), Zero),
                    Answer(0x00c8_5750, &[At(1)]),
                    Slot(2, 0x10, &[Sample(6)]),
                ],
                &[
                    Arguments(&[At(0)]),
                    Region(1, 0x14),
                    Region(0, 0x40),
                    Set32(Member(1, 0x10), Bits(0x3432_0000)),
                    Set32(Member(0, 0x3c), Bits(0x8000_0000)),
                    Answer(0x00c8_5750, &[At(1)]),
                ],
            ],
            false,
        )
        .run()
        .assert_same();
}

#[test]
fn queries_from_00c86490() {
    Diff::new(entry!(
        0x00c8_6490,
        methods::hkp_motion_approx_transform_at(Ptr, u32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2)]),
            Answer(0x00cf_22d0, &[Sample(3)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00c9_c380, methods::hkpentity_get_offset(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xbc),
                Set16(Member(0, 0xb0), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_98e0, methods::bhkmalleableconstraint_read_global_max_linear_impulse() -> f32)).family(&HAVOK).with_paths(&[&[Arguments(&[]), Set32(Global(0x0104_da48),Sample(0))]], true).run().assert_same();
    Diff::new(entry!(0x00ca_c910, methods::hkp_character_proxy_get_position(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x34),
                Region(1, 0x1c),
                Set32(Member(0, 0x30), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00ca_c950, methods::hkp_character_proxy_get_linear_velocity(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_15a0, methods::hk_stream_reader_tell(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_15e0, methods::hk_stream_writer_tell(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[Sample(0)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_17e0, methods::hk_map_base_u32_get_mem_size(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cb_8ab0, methods::hkp_limited_hinge_constraint_data_get_notified_body_index(Ptr) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0)]), Region(0,0xd7), Set8(Member(0,0xd6),Zero)]], false).run().assert_same();
    Diff::new(
        entry!(0x00cb_e1d0, methods::hkp_hinge_constraint_data_get_notified_body_index(Ptr) -> u32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0xa7),
            Set8(Member(0, 0xa6), Zero),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00cc_0680, methods::hk_memory_track_stream_writer_tell(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(1, 0x10),
                Set32(Member(0, 8), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00cc_ba20, methods::bhk_extended_mesh_shape_data_is_equal(Ptr, u32) -> bool),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00ce_00f0, methods::hk_math_query_atan2_approximation(f32, f32) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), Sample(1)]),
                Answer(0x00cb_ff80, &[Sample(2)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00cf_5830, methods::get_offset(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x18),
                Set16(Member(0, 0x16), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_4440, methods::hkjobqueue_get_offset(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x1c),
                Region(1, 0x1c),
                Set32(Member(0, 0x18), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_70c0,
        methods::hkp_simulation_island_add_constraint_to_critical_locked_island(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0x18),
            Region(2, 0xc),
            Set32(Member(1, 0x14), At(2)),
            Answer(0x00cb_3c80, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_00d070e0() {
    Diff::new(entry!(
        0x00d0_70e0,
        methods::hkp_simulation_island_remove_constraint_from_critical_locked_island(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), At(1)]),
            Region(1, 0x18),
            Region(2, 0xc),
            Set32(Member(1, 0x14), At(2)),
            Answer(0x00cb_3da0, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_81f0, methods::hkplinkedcollidable_get_offset(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), At(1)]),
                Region(0, 8),
                Region(1, 8),
                Region(2, 0x18),
                Region(3, 0x18),
                Set32(Member(0, 4), At(2)),
                Set32(Member(1, 4), At(3)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d0_83e0, methods::query_read_word_at_88(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x11),
                Set8(Member(0, 0x10), Zero),
                Answer(0x00cd_2a00, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d0_8400,
        methods::hkp_world_object_set_tree_data(Ptr, u16)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Zero]),
            Region(0, 0x11),
            Set8(Member(0, 0x10), Zero),
            Answer(0x00cd_29f0, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d0_b5d0, methods::hkpbroadphaseborder_get_offset(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[Arguments(&[At(0), At(1)]), Region(0, 0xd8), Region(1, 0xd8)]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_1620, methods::get_num_objects(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xa8)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d1_1630, methods::get_aabb_cache_size(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xd4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_2d70,
        methods::hk_display_capsule_build_geometry(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x8c),
            Answer(0x00da_16d0, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d2_bc10, methods::destruct_buffer_00d2bc10(Ptr)))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 4),
                Region(2, 0x14),
                Answer(0x00c8_5750, &[At(2)]),
                Answer(0x00c8_5660, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bd30, methods::hk_stdio_stream_reader_seek(Ptr, u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0x10),
                Answer(0x00ec_b65a, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d2_bf00, methods::hk_stdio_stream_writer_seek(Ptr, i32, i32) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2)]),
                Region(0, 0xc),
                Answer(0x00ec_b65a, &[Sample(4)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d2_ddf0,
        methods::hkp_bv_tree_stream_agent_warp_time(Ptr, f32, f32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x00da_35f0, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_6ee0, methods::hkclass_get_offset(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_6f80, methods::hk_class_get_declared_member(Ptr, i32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0x1c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d5_4200, methods::hkp_ball_and_socket_constraint_data_get_notified_body_index(Ptr) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[At(0)]), Region(0,0x43), Set8(Member(0,0x42),Zero)]], false).run().assert_same();
    Diff::new(entry!(
        0x00d5_52c0,
        methods::plane_shape_get_aabb_impl(Ptr, u32, f32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x00d2_6230, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_00d56040() {
    Diff::new(entry!(
        0x00d5_6040,
        methods::hkpextendedmeshshape_invoke_calc_aabb(Ptr, u32, f32, u32)
    ))
    .with_paths(
        &[&[
            Arguments(&[Sample(0), Sample(1), Sample(2), Sample(3)]),
            Answer(0x00d2_6230, &[Sample(4)]),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d5_e8a0, methods::hk_solver_allocator_can_alloc_single_block(Ptr, i32) -> bool),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 0xc)]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d6_1240, methods::hk_server_process_handler_query_factory_find_process(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Set32(Global(0x0126_9cd0),Sample(2)), Answer(0x00dd_9270, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(0x00d6_1250, methods::hk_server_process_handler_query_factory_process_name(Ptr, u32) -> u32)).with_paths(&[&[Arguments(&[Sample(0), Sample(1)]), Set32(Global(0x0126_9cd0),Sample(2)), Answer(0x00dd_9240, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(0x00d7_4e10, methods::hkgp_convex_hull_get_dimensions(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(1, 0x1ac),
                Set32(Member(0, 8), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d7_5050, methods::hkgpconvexhull_address_of_implementation(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(1, 0x2c),
                Set32(Member(0, 8), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d7_5060, methods::hkgpconvexhull_address_of_implementation_2(Ptr) -> Ptr))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(1, 0x28),
                Set32(Member(0, 8), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d7_5130, methods::hkgpconvexhull_get_implementation(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(1, 0x44),
                Set32(Member(0, 8), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d7_5140, methods::hkgpconvexhull_get_implementation_2(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(1, 0x40),
                Set32(Member(0, 8), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d8_68a0, methods::hk_class_member_get_class_member_type_properties(u32) -> u32),
    )
    .family(&HAVOK)
    .with_paths(&[&[Arguments(&[Sample(0)])]], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d8_6940, methods::hk_class_member_get_cstyle_array_size(Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Set16(Member(0, 0xe), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00d8_6b30, methods::hkclassmember_get_offset(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xe),
                Set8(Member(0, 0xd), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d9_27b0,
        methods::hkp_simple_contact_constraint_data_get_constraint_info(Ptr, Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0), Sample(1)]),
            Region(0, 0x2c),
            Region(2, 4),
            Set32(Member(0, 0x28), At(2)),
            Set16(Member(2, 2), Zero),
            Answer(0x00d2_1a60, &[Sample(4)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00d9_2820, methods::hkp_simple_contact_constraint_data_get_simple_constraint_contact_mgr(Ptr) -> Ptr)).family(&HAVOK).with_paths(&[&[Arguments(&[Sample(0)])]], false).run().assert_same();
    Diff::new(
        entry!(0x00d9_79e0, methods::hkp_kd_tree_collidable_raycaster_get_hit_fraction(Ptr) -> f32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x14),
            Region(1, 0x14),
            Set32(Member(0, 0x10), At(1)),
        ]],
        true,
    )
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00d9_8420, methods::hkp_kd_tree_world_linear_caster_get_hit_fraction(Ptr) -> f32),
    )
    .family(&HAVOK)
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x10),
            Region(1, 8),
            Set32(Member(0, 0xc), At(1)),
        ]],
        true,
    )
    .run()
    .assert_same();
}

#[test]
fn queries_from_00d9a4c0() {
    Diff::new(entry!(0x00d9_a4c0, methods::get_stride(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_a4d0, methods::get_mask(Ptr, u32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0, 4)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d9_e000, methods::hkp_collidable_mediator_get_num_primitives(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(1, 8),
                Set32(Member(0, 8), At(1)),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00da_2f90, methods::hk_bsd_socket_async_select(Ptr, u32, u32, u32) -> bool))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1), Sample(2), Sample(3)]),
                Region(0, 0x24),
                Answer(0x00ee_6d7a, &[Sample(5)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_7860, methods::hkcrc32streamwriter_get_offset(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_b920, methods::hk_data_class_native_get_name(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x00d4_6d40, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_b930, methods::hk_data_class_native_get_version(Ptr) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x00d4_7120, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00db_b9d0, methods::hk_data_class_native_get_num_declared_members(Ptr) -> i32),
    )
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x10),
            Answer(0x00d4_6f70, &[Sample(2)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00db_b9e0, methods::hk_data_class_native_get_declared_member_index_by_name(Ptr, u32) -> i32)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x10), Answer(0x00d4_7080, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(0x00db_b9f0, methods::hk_data_class_native_get_num_members(Ptr) -> i32))
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x10),
                Answer(0x00d4_6f00, &[Sample(2)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_ba00, methods::hk_data_class_native_get_member_index_by_name(Ptr, u32) -> i32)).with_paths(&[&[Arguments(&[At(0), Sample(1)]), Region(0,0x10), Answer(0x00d4_7030, &[Sample(3)])]], false).run().assert_same();
    Diff::new(entry!(0x00db_ba10, methods::hkdataobjectnative_get(Ptr, u32) -> f32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_bb20, methods::hk_data_object_native_is_valid(Ptr, i32) -> bool))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Answer(0x00d4_6f00, &[Sample(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_be30, methods::hk_data_object_native_get_member_name(Ptr, u32) -> u32))
        .with_paths(
            &[&[
                Arguments(&[At(0), Sample(1)]),
                Region(0, 0x14),
                Region(3, 4),
                Answer(0x00d4_6f20, &[At(3)]),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00db_d720, methods::section_array_bytes_00dbd720(u32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 8)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_9520, methods::hk_data_object_native_get_next_member(Ptr, i32) -> i32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
}

#[test]
fn queries_from_00dd13e0() {
    Diff::new(entry!(0x00dd_13e0, methods::get_stride_2(u32, u32) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00dd_a830, methods::get_offset_5(u32) -> i32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x14)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_6a30, methods::get_step_3(Ptr) -> f32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0xc),
                Region(1, 8),
                Set32(Member(0, 8), At(1)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_6af0, methods::query_query(Ptr, Ptr, u32) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1), Sample(2)]),
                Region(1, 6),
                Set8(Member(1, 5), Zero),
                Answer(0x00df_6a60, &[Sample(4)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_6b10, methods::query_query_2(Ptr, Ptr) -> f32))
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 0x10),
                Answer(0x00df_6a60, &[Sample(3)]),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_71c0, methods::get_offset_6(Ptr) -> f32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[At(0)]),
                Region(0, 0x14),
                Region(1, 8),
                Set32(Member(0, 0x10), At(1)),
            ]],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2a70, methods::hk_platform_object_writer_get_layout(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0xc)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_a0a0, methods::hkp_mopp_default_splitter_get_free_nodes(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x20)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_0f20, methods::hkasplinecompressedanimationctor_get_shift(u32, u32, u32) -> u32)).family(&HAVOK).with_paths(&[&[Arguments(&[Sample(0), Sample(1), Sample(2)])]], false).run().assert_same();
    Diff::new(entry!(0x00e3_3330, methods::hkasplinecompressedanimation_get_offset(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x7c)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e3_f970, methods::get_max_size_of_combined_data_chunks(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x18)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e4_1f00,
        methods::hkp_vehicle_ray_cast_wheel_collide_remove_from_world(Ptr)
    ))
    .with_paths(
        &[&[
            Arguments(&[At(0)]),
            Region(0, 0x14),
            Region(1, 0xc),
            Set32(Member(0, 0x10), At(1)),
            Answer(0x00c9_2c70, &[Sample(3)]),
        ]],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x00e4_63b0, methods::hkp_first_person_gun_get_name(Ptr) -> u32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[At(0)]), Region(0, 0x10)]], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e4_7410, methods::hkp_linear_parametric_curve_get_start(Ptr) -> f32))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[Sample(0)])]], true)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e5_1da0, methods::hk_calc_quantized_size(i32, Ptr) -> i32))
        .family(&HAVOK)
        .with_paths(
            &[&[
                Arguments(&[Sample(0), At(1)]),
                Region(1, 2),
                Set8(Member(1, 0), Zero),
                Set8(Member(1, 1), Zero),
            ]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x00e5_3590, methods::get_stride_3(Ptr, i32) -> Ptr))
        .family(&HAVOK)
        .with_paths(&[&[Arguments(&[Sample(0), Sample(1)])]], false)
        .run()
        .assert_same();
}
