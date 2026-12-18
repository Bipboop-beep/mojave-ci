//! Havok contact and simulation functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpshapephantom_sdk;
pub mod hkpsimpleclosestcontactcollector_sdk;
pub mod hkpsimplecollisionresponse_agent;
pub mod hkpsimpleconstraintcontactmgr_contact_event;
pub mod hkpsimpleconstraintcontactmgr_group;
pub mod hkpsimpleconstraintutil_dispatch;
pub mod hkpsimpleconstraintutil_service;
pub mod hkpsimpleconstraintutil_vector;
pub mod hkpsimplecontactconstraintdata_contact_callbacks;
pub mod hkpsimplecontactconstraintdata_dispatch;
pub mod hkpsimplecontactconstraintdata_sdk;
pub mod hkpsimplecontactconstraintdata_service;
pub mod hkpsimplecontactconstraintinfo_link;
pub mod hkpsimplemeshshape_sdk;
pub mod hkpsimpleshapephantom_dispatch;
pub mod hkpsimpleshapephantom_sdk;
pub mod hkpsimpleshapephantom_service;
pub mod hkpsimpleshapephantom_state;
pub mod hkpsimpleshapephantom_vector;
pub mod hkpsimpleworldraycaster_dispatch;
pub mod hkpsimpleworldraycaster_link;
pub mod hkpsimpleworldraycaster_service;
pub mod hkpsimpleworldraycaster_vector;
pub mod hkpsimulation_callback;
pub mod hkpsimulation_dispatch;
pub mod hkpsimulation_link;
pub mod hkpsimulation_query;
pub mod hkpsimulation_scene;
pub mod hkpsimulation_service;
pub mod hkpsimulation_simulation_steps;
pub mod hkpsimulation_vector;
pub mod scalar_havok;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c9_e830,hkpshapephantom_sdk::hkp_shape_phantom_set_shape(Ptr, u32) -> bool),
entry!(0x00cf_2ed0,hkpsimpleshapephantom_dispatch::hk_algorithm_quick_sort_recursive_collision_detail_order_by_uid(Ptr, i32, i32, u32)),
entry!(0x00cf_8820,hkpsimulation_dispatch::hkp_simulation_re_collide_after_step_failure(Ptr) -> u32),
entry!(0x00cf_89c0,hkpsimulation_callback::hkp_simulation_snap_simulate_time_and_get_time_to_advance_to(Ptr) -> f32),
entry!(0x00cf_8a40,hkpsimulation_link::hkp_simulation_advance_time(Ptr) -> u32),
entry!(0x00cf_8b00,hkpsimulation_dispatch::island_entities_are_each_asked_with_the_world_step_info(Ptr)),
entry!(0x00cf_8bc0,hkpsimulation_scene::hkp_simulation_collide(Ptr) -> u32),
entry!(0x00cf_8da0,hkpsimulation_simulation_steps::hkp_simulation_integrate_internal(Ptr, Ptr) -> u32),
entry!(0x00cf_92c0,hkpsimulation_callback::process_entry(u32, u32, u32, u32)),
entry!(0x00cf_9340,hkpsimulation_query::hkp_simulation_integrate(Ptr, f32) -> u32),
entry!(0x00cf_9480,hkpsimulation_vector::collision_pass_calls_the_callback_for_unseen_entries_and_releases_its_storage(u32, u32, i32, u32, u32, u32)),
entry!(0x00cf_9c60,hkpsimulation_simulation_steps::hkp_simulation_collide_entities_broad_phase_discrete(u32, i32, u32)),
entry!(0x00cf_a080,hkpsimulation_vector::hkp_simulation_collide_internal(Ptr, Ptr)),
entry!(0x00cf_a470,hkpsimulation_service::hkp_simulation_reintegrate_and_recollide_entities(Ptr, u32, i32, u32, u32)),
entry!(0x00cf_a5f0,hkpsimulation_service::hkp_simulation_collide_entities_discrete(Ptr, u32, i32, u32, Ptr, u32)),
entry!(0x00cf_a6e0,hkpsimulation_link::hkp_constraint_query_in_set(Ptr, Ptr, Ptr, u32)),
entry!(0x00cf_a890,hkpsimpleworldraycaster_link::hkp_simple_world_ray_caster_add_broad_phase_handle(Ptr, Ptr, u32) -> f32),
entry!(0x00cf_aa40,hkpsimpleworldraycaster_vector::hkp_simple_world_ray_caster_cast_ray(Ptr, Ptr, Ptr, u32, u32)),
entry!(0x00cf_ab30,hkpsimpleworldraycaster_dispatch::hkp_simple_world_ray_caster_cast_ray_ov2(Ptr, Ptr, Ptr, u32, u32, u32)),
entry!(0x00cf_ac20,hkpsimpleworldraycaster_service::hkp_simple_world_ray_caster_cast_ray_group(Ptr, Ptr, Ptr, i32, u32, u32)),
entry!(0x00cf_ad60,hkpsimpleworldraycaster_vector::hkp_simple_world_ray_caster_cast_rays_from_single_point(Ptr, Ptr, Ptr, u32, u32, u32, u32)),
entry!(0x00cf_ce80,hkpsimpleconstraintcontactmgr_group::hkp_simple_constraint_contact_mgr_add_toi_impl(Ptr, u32, u32, u32, u32, f32, u32, u32, Ptr, u32) -> u32),
entry!(0x00cf_cf80,hkpsimpleconstraintcontactmgr_contact_event::hkp_simple_constraint_contact_mgr_add_contact_point_impl(Ptr, u32, u32, Ptr, Ptr, u32, Ptr) -> u16),
entry!(0x00cf_d320,hkpsimpleconstraintcontactmgr_contact_event::hkp_simple_constraint_contact_mgr_remove_contact_point_impl(Ptr, u16, Ptr)),
entry!(0x00cf_d410,hkpsimpleconstraintcontactmgr_group::hkp_simple_constraint_contact_mgr_get_contact_point_properties(Ptr, u16) -> u32),
entry!(0x00cf_d470,hkpsimpleconstraintcontactmgr_contact_event::hkp_simple_constraint_contact_mgr_process_contact_impl(Ptr, Ptr, Ptr, u32, Ptr)),
entry!(0x00cf_d9f0,hkpsimpleconstraintcontactmgr_contact_event::hkp_dynamics_cp_id_mgr_get_all_used_ids(Ptr, Ptr)),
entry!(0x00d1_f230,hkpsimpleshapephantom_sdk::hkp_simple_shape_phantom_is_overlapping_collidable_added(Ptr, Ptr, u32) -> Ptr),
entry!(0x00d1_f270,hkpsimpleshapephantom_dispatch::hkp_simple_shape_phantom_set_position_and_linear_cast(Ptr, Ptr, Ptr, u32, u32)),
entry!(0x00d1_f4a0,hkpsimpleshapephantom_vector::hkp_simple_shape_phantom_get_closest_points(Ptr, u32, u32)),
entry!(0x00d1_f520,hkpsimpleshapephantom_state::hkp_simple_shape_phantom_get_penetrations(Ptr, u32, u32)),
entry!(0x00d1_f5a0,hkpsimpleshapephantom_sdk::hkp_simple_shape_phantom_remove_overlapping_collidable(Ptr, u32)),
entry!(0x00d1_f690,hkpsimpleshapephantom_sdk::hkp_simple_shape_phantom_add_overlapping_collidable(Ptr, u32)),
entry!(0x00d1_f7e0,hkpsimpleshapephantom_service::hkp_simple_shape_phantom_clone(Ptr) -> Ptr),
entry!(0x00d4_64f0,scalar_havok::hk_get_shape_type_name(u32) -> u32),
entry!(0x00d7_2190,hkpsimplecontactconstraintinfo_link::hk_simple_contact_constraint_data_build_jacobian(Ptr, Ptr, u8, Ptr)),
entry!(0x00d9_2830,hkpsimplecontactconstraintdata_sdk::hkp_simple_contact_constraint_data_collision_response_begin_callback(Ptr, u32, u32, u32, u32, u32)),
entry!(0x00d9_2900,hkpsimplecontactconstraintdata_contact_callbacks::hk_simple_contact_constraint_data_fire_callbacks(Ptr, Ptr, Ptr, u32)),
entry!(0x00d9_2df0,hkpsimplecontactconstraintdata_service::hkp_simple_contact_constraint_data_allocate_contact_point(Ptr, Ptr, Ptr, Ptr) -> i32),
entry!(0x00d9_2f20,hkpsimplecontactconstraintdata_sdk::the_constructor_allocates_the_atom_and_sizes_it_from_the_bodies(Ptr, u32, u32, u32) -> Ptr),
entry!(0x00d9_2fd0,hkpsimplecontactconstraintdata_sdk::hkp_simple_contact_constraint_data_collision_response_end_callback(Ptr, u32, f32, u32, u32, u32, u32)),
entry!(0x00d9_3140,hkpsimplecontactconstraintdata_dispatch::hkp_dynamics_cp_id_mgr_new_id(Ptr, u8) -> i32),
entry!(0x00d9_ee50,hkpsimplecollisionresponse_agent::hk_simple_collision_response_solve_single_contact2(u32, u32, u32, u32, u32, u32, u32, u32)),
entry!(0x00d9_f250,hkpsimplecollisionresponse_agent::hk_simple_collision_response_solve_single_contact(u32, f32, u32, u32, u32, u32, u32)),
entry!(0x00da_fc90,hkpsimpleclosestcontactcollector_sdk::hkp_simple_closest_contact_collector_add_cd_point(Ptr, Ptr)),
entry!(0x00df_5950,hkpsimpleconstraintutil_vector::hk_simple_constraint_util_init_info(u32, u32, u32, u32)),
entry!(0x00df_5d20,hkpsimpleconstraintutil_dispatch::apply_impulse_moves_both_records_and_clears_the_fourth_lanes(u32, u32, u32, u32)),
entry!(0x00df_5e80,hkpsimpleconstraintutil_dispatch::hk_simple_constraint_util_get_point_velocity(u32, u32, u32, u32)),
entry!(0x00df_5f80,hkpsimpleconstraintutil_service::hk_simple_constraint_util_collide(u32, u32, u32, u32) -> f32),
entry!(0x00e3_c4e0,hkpsimplemeshshape_sdk::hkp_simple_mesh_shape_calc_content_statistics(Ptr, Ptr, u32)),
]
}
