//! Record allocation, vtable probes and the finish-loaded callbacks.
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{finish, HAVOK};

const TABLE: u32 = 0x01ab_2380;

fn write_table(e: &mut Engine, words: &[u32]) -> Ret {
    e.mem.set_u32(words[0], TABLE ^ words[1]);
    0x8300_0000u32.into_ret()
}

trait FinishDiff {
    fn with_finish(self, argc: usize, target: Option<u32>) -> Self;
    fn with_probe(self, constructor: Option<u32>) -> Self;
}

fn with_constructor(diff: Diff, target: Option<u32>) -> Diff {
    match target {
        Some(address) => diff.goes_by_address(&[address]),
        None => diff.family(&HAVOK),
    }
}
impl FinishDiff for Diff {
    fn with_finish(self, argc: usize, target: Option<u32>) -> Self {
        const OBJECT_SIZE: u32 = 0x350;
        with_constructor(self, target)
            .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x5371_ce81])])
            .setup(move |e, c| {
                if let Some(address) = target {
                    e.register(address, write_table);
                }
                let object = if c.word(0) == 0 {
                    0
                } else {
                    let object = e.mem.alloc(OBJECT_SIZE);
                    for i in (0..OBJECT_SIZE).step_by(4) {
                        e.mem.set_u32(object + i, 0xa37e_00f0 ^ i);
                    }
                    object
                };
                let mut words = vec![object];
                if argc == 2 {
                    words.push(c.word(1));
                }
                words
            })
    }

    fn with_probe(self, constructor: Option<u32>) -> Self {
        with_constructor(self, constructor)
            .inputs(&[Input::Of(&[TABLE, 0, 0x00ff_abcd])])
            .setup(move |e, c| {
                let value = c.word(0);
                if let Some(constructor) = constructor {
                    e.register_double(constructor, move |e, words| {
                        e.mem.set_u32(words[0], value);
                        0xa2a0_1370u32.into_ret()
                    });
                }
                vec![]
            })
    }
}

#[test]
fn finish_from_00cf69a0() {
    Diff::new(entry!(0x00cf_69a0, finish::hk_referenced_object_finish_loaded(Ptr, u32) -> u32))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d1_f180,
        finish::hkp_entity_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00c9_ce00))
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_7f40, finish::call_finish_loaded_1(Ptr, u32)))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_7f70, finish::call_finish_loaded_2(Ptr, u32)))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_8350,
        finish::hkp_physics_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_9530,
        finish::hkp_rigid_body_finish_loaded(u32, u32)
    ))
    .with_finish(2, Some(0x00c9_ce00))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_b170,
        finish::hkp_storage_extended_mesh_shape_mesh_subpart_storage_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_b1d0,
        finish::hkp_storage_extended_mesh_shape_shape_subpart_storage_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_b230,
        finish::hkp_storage_extended_mesh_shape_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00d4_a180))
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_b2d0, finish::finish_loaded_1(Ptr, u32)))
        .with_finish(2, Some(0x00d5_6470))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00d4_b300,
        finish::hkp_extended_mesh_shape_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00d5_6f10))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_be30,
        finish::hkp_storage_mesh_shape_subpart_storage_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_be90,
        finish::hkp_storage_mesh_shape_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00d4_ba30))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d4_bf10,
        finish::hkp_mesh_shape_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00dc_d380))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d6_ae90,
        finish::hkp_world_cinfo_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00c9_0e00))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00d9_f6d0,
        finish::hkp_simulation_finish_loaded(u32, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_0760,
        finish::hk_local_frame_group_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_07b0,
        finish::hk_simple_local_frame_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00da_0b10,
        finish::hkp_single_shape_container_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00db_7c20,
        finish::hkp_physics_system_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00dc_cae0, finish::call_finish_loaded_3(Ptr, u32)))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00dc_ed50,
        finish::hkp_breakable_constraint_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00d4_dfc0))
    .run()
    .assert_same();
    Diff::new(entry!(0x00de_81a0, finish::finish_loaded_2(Ptr, u32)))
        .with_finish(2, Some(0x00d2_1de0))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_6440,
        finish::hkp_world_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
}

#[test]
fn finish_from_00dfb390() {
    Diff::new(entry!(
        0x00df_b390,
        finish::hk_memory_resource_handle_external_link_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b3d0,
        finish::hk_memory_resource_handle_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_b430,
        finish::hk_memory_resource_container_finish_loaded_object(Ptr, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        let object = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x30) };
        vec![object, c.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_b950, finish::finish_loaded_3(Ptr, u32)))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_b9f0,
        finish::hka_skeleton_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ba50,
        finish::hka_mesh_binding_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_bbf0, finish::call_finish_loaded_4(Ptr, u32)))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_bc30, finish::call_finish_loaded_5(Ptr, u32)))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_bc80, finish::call_finish_loaded_6(Ptr, u32)))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_bf50,
        finish::hkp_vehicle_default_suspension_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_c060, finish::hkp_vehicle_default_brake_finish_loaded(Ptr, u32) -> u32),
    )
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_c130, finish::hkp_vehicle_data_finish_loaded(Ptr, u32) -> u32))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_c280,
        finish::hkp_tyremarks_wheel_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c2a0,
        finish::hkp_tyremarks_info_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c3e0,
        finish::hkp_serialized_agent_nn_entry_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00d2_1de0))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c470,
        finish::hkp_serialized_display_rb_transforms_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c520,
        finish::hkp_powered_chain_mapper_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c620,
        finish::hkp_mopp_code_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c6c0,
        finish::hkp_wheel_constraint_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c730,
        finish::hkp_stiff_spring_constraint_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c770,
        finish::hkp_stiff_spring_chain_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00e3_b060))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_c900,
        finish::hkp_rotational_constraint_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ca90,
        finish::hkp_pulley_constraint_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_cb00,
        finish::hkp_prismatic_constraint_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
}

#[test]
fn finish_from_00dfcb40() {
    Diff::new(entry!(
        0x00df_cb40,
        finish::hkp_powered_chain_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00e3_b960))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_cbf0,
        finish::hkp_point_to_plane_constraint_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_cc60,
        finish::hkp_limited_hinge_constraint_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ccd0,
        finish::hkp_hinge_limits_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_cd40,
        finish::hkp_hinge_constraint_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_cd80, finish::finish_loaded_4(Ptr, u32)))
        .with_finish(2, Some(0x00dd_0420))
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_cde0,
        finish::hkp_ball_socket_chain_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00d5_3df0))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ce90,
        finish::hkp_ball_and_socket_constraint_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_d1e0,
        finish::hkp_list_shape_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00cf_56f0))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_d260,
        finish::hkp_convex_vertices_shape_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00d5_9830))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_d300,
        finish::hkp_compressed_mesh_shape_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00e3_dbd0))
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_d570, finish::finish_loaded_5(Ptr, u32)))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_d600,
        finish::hkx_vertex_buffer_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00e3_e380))
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_d770, finish::finish_loaded_6(Ptr, u32)))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_d990,
        finish::hkx_material_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_da10, finish::finish_loaded_7(Ptr, u32)))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_da50,
        finish::hkx_environment_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_dad0, finish::finish_loaded_8(Ptr, u32)))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_db50,
        finish::hkx_sparsely_animated_enum_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_db70, finish::hkx_enum_finish_loaded(Ptr)))
        .with_finish(1, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_dd30,
        finish::hkx_attribute_group_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_dd60,
        finish::hkx_attribute_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_de30,
        finish::hk_trace_stream_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_dec0,
        finish::hk_monitor_stream_string_map_string_map_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
}

#[test]
fn finish_from_00dfdef0() {
    Diff::new(entry!(
        0x00df_def0,
        finish::hk_monitor_stream_string_map_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_df70,
        finish::hk_monitor_stream_color_table_color_pair_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_dfb0,
        finish::hk_monitor_stream_color_table_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e250,
        finish::hka_ragdoll_instance_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e2d0,
        finish::hka_skeleton_mapper_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e340,
        finish::hka_interleaved_uncompressed_animation_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e410,
        finish::hka_footstep_analysis_info_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e490,
        finish::hka_footstep_analysis_info_container_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e500,
        finish::hka_default_animated_reference_frame_finish_loaded(u32, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_e690,
        finish::hka_animation_preview_color_container_finish_loaded(u32, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_e700, finish::hka_animation_container_finish_loaded(Ptr, u32) -> u32))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00df_e990,
        finish::hka_animation_binding_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_eb60, finish::hkp_vehicle_ray_cast_batching_manager_finish_loaded(Ptr, u32) -> u32)).with_finish(2,
        None).run().assert_same();
    Diff::new(entry!(
        0x00df_ebd0,
        finish::hkp_vehicle_manager_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ec10,
        finish::hkp_vehicle_linear_cast_batching_manager_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ec70,
        finish::hkp_vehicle_driver_input_analog_status_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ec90,
        finish::hkp_vehicle_default_analog_driver_input_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ecd0,
        finish::hkp_vehicle_default_velocity_damper_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ed10,
        finish::hkp_vehicle_default_transmission_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00df_ee00, finish::hkp_vehicle_default_steering_finish_loaded(Ptr, u32) -> u32),
    )
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_eea0,
        finish::hkp_vehicle_default_engine_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_eee0,
        finish::hkp_vehicle_default_aerodynamics_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_eff0,
        finish::hkp_serialized_display_marker_list_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f0d0,
        finish::hkp_serialized_display_marker_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
}

#[test]
fn finish_from_00dff170() {
    Diff::new(entry!(
        0x00df_f170,
        finish::hkp_projectile_gun_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f2e0,
        finish::hkp_mounted_ball_gun_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00e4_5120))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f4c0,
        finish::hkp_gravity_gun_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00e4_6300))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f520,
        finish::hkp_first_person_gun_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00e4_66a0))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f5e0,
        finish::hkp_display_binding_data_rigid_body_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f600,
        finish::hkp_display_binding_data_physics_system_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f620,
        finish::hkp_display_binding_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_f890,
        finish::hkp_disable_entity_collision_filter_finish_loaded(u32, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_fa50,
        finish::hkp_constrained_system_filter_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_fb80,
        finish::hkp_ball_gun_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00e4_6f20))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_fc80,
        finish::hkp_convex_piece_stream_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_fda0,
        finish::hkp_velocity_constraint_motor_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_fe40,
        finish::hkp_spring_damper_constraint_motor_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_fee0,
        finish::hkp_position_constraint_motor_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ff80,
        finish::hkp_malleable_constraint_data_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, Some(0x00cd_f760))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00df_ffe0,
        finish::hkp_linear_parametric_curve_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_00c0,
        finish::hkp_generic_constraint_data_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00d5_0c00))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0180,
        finish::hkp_default_world_memory_watch_dog_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0350,
        finish::hkp_callback_constraint_motor_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0810,
        finish::hkp_shape_info_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0d10,
        finish::hkp_default_convex_list_filter_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0d50,
        finish::hkp_cylinder_shape_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, Some(0x00d5_7b20))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0db0,
        finish::hkp_convex_vertices_connectivity_finish_loaded_object(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_0f70,
        finish::hkp_convex_piece_mesh_shape_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, Some(0x00e0_0fb0))
    .run()
    .assert_same();
}

#[test]
fn finish_from_00e01530() {
    Diff::new(entry!(
        0x00e0_1530,
        finish::hkx_vertex_vector_data_channel_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_1570,
        finish::hkx_vertex_selection_channel_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_15b0,
        finish::hkx_vertex_int_data_channel_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_1660,
        finish::hkx_vertex_float_data_channel_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_16a0,
        finish::hkx_triangle_selection_channel_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00e0_18e0, finish::hkx_sparsely_animated_string_finish_loaded(Ptr, u32) -> u32),
    )
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_19f0,
        finish::hkx_sparsely_animated_int_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_1a30,
        finish::hkx_sparsely_animated_bool_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_1b10, finish::hkx_skin_binding_finish_loaded(Ptr, u32) -> u32))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_1cf0,
        finish::hkx_node_selection_set_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_1e20,
        finish::hkx_mesh_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_1f50, finish::hkx_mesh_section_finish_loaded(Ptr, u32) -> u32))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_20c0,
        finish::hkx_material_shader_set_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_2280,
        finish::hkx_material_effect_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_2360, finish::hkx_light_finish_loaded(Ptr, u32) -> u32))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_23a0, finish::hkx_index_buffer_finish_loaded(Ptr, u32) -> u32))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_2480,
        finish::hkx_edge_selection_channel_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_24c0, finish::hkx_camera_finish_loaded(Ptr)))
        .with_finish(1, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_2500,
        finish::hkx_attribute_holder_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_2540,
        finish::hkx_animated_vector_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_2580,
        finish::hkx_animated_quaternion_finish_loaded(Ptr)
    ))
    .with_finish(1, None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_2630, finish::hkx_animated_matrix_finish_loaded(Ptr, u32) -> u32))
        .with_finish(2, None)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e0_26e0,
        finish::hkx_animated_float_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e0_2700,
        finish::hk_align_scene_to_node_options_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
}

#[test]
fn finish_from_00e02780() {
    Diff::new(entry!(
        0x00e0_2780,
        finish::hk_ostream_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
}

#[test]
fn probe_from_00d1f1a0() {
    Diff::new(entry!(0x00d1_f1a0, finish::hkp_entity_probe_vtable() -> u32))
        .with_probe(Some(0x00c9_ce00))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_9550, finish::hkp_rigid_body_probe_vtable() -> u32))
        .with_probe(Some(0x00c9_ce00))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_b1a0, finish::hkp_storage_extended_mesh_shape_mesh_subpart_storage_probe_vtable() -> u32)).with_probe(None).run().assert_same();
    Diff::new(entry!(0x00d4_b200, finish::hkp_storage_extended_mesh_shape_shape_subpart_storage_probe_vtable() -> u32)).with_probe(None).run().assert_same();
    Diff::new(entry!(0x00d4_b260, finish::hkp_storage_extended_mesh_shape_probe_vtable() -> u32))
        .with_probe(Some(0x00d4_a180))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_b330, finish::hkp_extended_mesh_shape_probe_vtable() -> u32))
        .with_probe(Some(0x00d5_6f10))
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00d4_be60, finish::hkp_storage_mesh_shape_subpart_storage_probe_vtable() -> u32),
    )
    .with_probe(None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00d4_bec0, finish::hkp_storage_mesh_shape_probe_vtable() -> u32))
        .with_probe(Some(0x00d4_ba30))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d4_bf40, finish::hkp_mesh_shape_probe_vtable() -> u32))
        .with_probe(Some(0x00dc_d380))
        .run()
        .assert_same();
    Diff::new(entry!(0x00d6_aec0, finish::hkp_world_cinfo_probe_vtable() -> u32))
        .with_probe(Some(0x00c9_0e00))
        .run()
        .assert_same();
    Diff::new(entry!(0x00dc_ed70, finish::hkp_breakable_constraint_data_probe_vtable() -> u32))
        .with_probe(Some(0x00d4_dfc0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_6470, finish::hkp_world_probe_vtable() -> u32))
        .family(&HAVOK)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_b2b0, finish::hkp_mopp_bv_tree_shape_probe_vtable() -> u32))
        .with_probe(Some(0x00df_b2d0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_b400, finish::hk_memory_resource_handle_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_b460, finish::hk_memory_resource_container_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ba80, finish::hka_mesh_binding_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c7a0, finish::hkp_stiff_spring_chain_data_probe_vtable() -> u32))
        .with_probe(Some(0x00e3_b060))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_c830, finish::hkp_simple_shape_phantom_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cb70, finish::hkp_powered_chain_data_probe_vtable() -> u32))
        .with_probe(Some(0x00e3_b960))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ce10, finish::hkp_ball_socket_chain_data_probe_vtable() -> u32))
        .with_probe(Some(0x00d5_3df0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_cf40, finish::hkp_simple_mesh_shape_probe_vtable() -> u32))
        .with_probe(Some(0x00df_cf60))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d200, finish::hkp_list_shape_probe_vtable() -> u32))
        .with_probe(Some(0x00cf_56f0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d280, finish::hkp_convex_vertices_shape_probe_vtable() -> u32))
        .with_probe(Some(0x00d5_9830))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_d320, finish::hkp_compressed_mesh_shape_probe_vtable() -> u32))
        .with_probe(Some(0x00e3_dbd0))
        .run()
        .assert_same();
}

#[test]
fn probe_from_00dfd630() {
    Diff::new(entry!(0x00df_d630, finish::hkx_vertex_buffer_probe_vtable() -> u32))
        .with_probe(Some(0x00e3_e380))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_da80, finish::hkx_environment_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_e280, finish::hka_ragdoll_instance_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_e440, finish::hka_footstep_analysis_info_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_f1a0, finish::hkp_projectile_gun_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_f310, finish::hkp_mounted_ball_gun_probe_vtable() -> u32))
        .with_probe(Some(0x00e4_5120))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_f4f0, finish::hkp_gravity_gun_probe_vtable() -> u32))
        .with_probe(Some(0x00e4_6300))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_f550, finish::hkp_first_person_gun_probe_vtable() -> u32))
        .with_probe(Some(0x00e4_66a0))
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00df_f8b0, finish::hkp_disable_entity_collision_filter_probe_vtable() -> u32),
    )
    .with_probe(None)
    .run()
    .assert_same();
    Diff::new(entry!(0x00df_fa70, finish::hkp_constrained_system_filter_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_fbb0, finish::hkp_ball_gun_probe_vtable() -> u32))
        .with_probe(Some(0x00e4_6f20))
        .run()
        .assert_same();
    Diff::new(entry!(0x00df_ffa0, finish::hkp_malleable_constraint_data_probe_vtable() -> u32))
        .with_probe(Some(0x00cd_f760))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_00e0, finish::hkp_generic_constraint_data_probe_vtable() -> u32))
        .with_probe(Some(0x00d5_0c00))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_03b0, finish::hkp_caching_shape_phantom_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_04d0, finish::hkp_aabb_phantom_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00e0_05f0, finish::hkp_tri_sampled_height_field_collection_probe_vtable() -> u32),
    )
    .with_probe(Some(0x00e0_0610))
    .run()
    .assert_same();
    Diff::new(entry!(0x00e0_06b0, finish::hkp_tri_sampled_height_field_bv_tree_shape_probe_vtable() -> u32)).with_probe(Some(0x00e0_06d0)).run().assert_same();
    Diff::new(entry!(0x00e0_0a60, finish::hkp_null_collision_filter_probe_vtable() -> u32))
        .with_probe(Some(0x00e0_0a80))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0b80, finish::hkp_group_filter_probe_vtable() -> u32))
        .with_probe(Some(0x00e0_0ba0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0cd0, finish::hkp_fast_mesh_shape_probe_vtable() -> u32))
        .with_probe(Some(0x00dc_d380))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0d70, finish::hkp_cylinder_shape_probe_vtable() -> u32))
        .with_probe(Some(0x00d5_7b20))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_0f90, finish::hkp_convex_piece_mesh_shape_probe_vtable() -> u32))
        .with_probe(Some(0x00e0_0fb0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1230, finish::hkp_collision_filter_list_probe_vtable() -> u32))
        .with_probe(Some(0x00e0_1250))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_1e50, finish::hkx_mesh_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
}

#[test]
fn probe_from_00e020f0() {
    Diff::new(entry!(0x00e0_20f0, finish::hkx_material_shader_set_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e0_2730, finish::hk_align_scene_to_node_options_probe_vtable() -> u32))
        .with_probe(None)
        .run()
        .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov4() {
    Diff::new(entry!(
        0x00e0_0120,
        finish::restore_vtable_and_fields_ov4(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov5() {
    Diff::new(entry!(
        0x00e0_02f0,
        finish::restore_vtable_and_fields_ov5(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
}

#[test]
fn restore_vtable_and_fields_ov6() {
    Diff::new(entry!(
        0x00e0_0450,
        finish::restore_vtable_and_fields_ov6(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
}

#[test]
fn hkp_thin_box_motion_finish_loaded() {
    Diff::new(entry!(
        0x00df_fde0,
        finish::hkp_thin_box_motion_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
}

#[test]
fn hkp_sphere_motion_finish_loaded() {
    Diff::new(entry!(
        0x00df_fe80,
        finish::hkp_sphere_motion_finish_loaded(Ptr, u32)
    ))
    .with_finish(2, None)
    .run()
    .assert_same();
}
