//! Simulation jobs in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpcpuagentsectorjob_scene;
pub mod hkpcpubroadphasejob_broad_phase_job;
pub mod hkpcpubuildjacobiansjob_group;
pub mod hkpcpufirejacobiansetupcallbackjob_group;
pub mod hkpcpuintegratejob_solver_tasks;
pub mod hkpcpuintegratemotionjob_group;
pub mod hkpcpukdtreebuildjob_group;
pub mod hkpcpukdtreeraycastjob_agent;
pub mod hkpcpumoppaabbjob_group;
pub mod hkpcpupostcollidejob_scene;
pub mod hkpcpushaperaycastjob_group;
pub mod hkpcpusolveconstraintsjobs_group;
pub mod hkpcpuworldgetclosestpointsjob_world_queries;
pub mod hkpcpuworldlinearcastjob_world_queries;
pub mod hkpcpuworldraycastjob_agent;
pub mod hkpcpuworldraycastjob_geometry;
pub mod hkpcpuworldraycastjob_scene;
pub mod hkpcylindershape_dispatch;
pub mod hkpcylindershape_geometry;
pub mod hkpcylindershape_link;
pub mod hkpcylindershape_sdk;
pub mod hkpcylindershape_service;
pub mod hkpcylindershape_vector;
pub mod hkpdefaultworldmaintenancemgr_scene;
pub mod hkpdefaultworldmemorywatchdog_scene;
pub mod hkpdisableentitycollisionfilter_geometry;
pub mod hkpdisableentitycollisionfilterclass_utility;
pub mod hkpdisplaybindingdataclass_utility;
pub mod hkpendofstepcallbackutil_group;
pub mod hkpentityaabbutil_group;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00d0_b3e0,hkpdefaultworldmaintenancemgr_scene::hkp_default_world_maintenance_mgr_reset_world_time(Ptr, Ptr, Ptr)),
entry!(0x00d1_a330,hkpentityaabbutil_group::hkp_entity_aabb_util_entity_batch_recalc_aabb(Ptr, Ptr, i32)),
entry!(0x00d5_71d0,hkpcylindershape_dispatch::the_search_stops_at_the_first_step_that_rounds_to_one() -> f32),
entry!(0x00d5_7220,hkpcylindershape_link::directions_follow_the_axis(Ptr)),
entry!(0x00d5_7400,hkpcylindershape_vector::hkp_cylinder_shape_get_supporting_vertex_impl(Ptr, Ptr, Ptr)),
entry!(0x00d5_76d0,hkpcylindershape_sdk::hkp_cylinder_shape_convert_vertex_ids_to_vertices_impl(Ptr, Ptr, i32, Ptr)),
entry!(0x00d5_7890,hkpcylindershape_link::hkp_cylinder_shape_get_collision_spheres_impl(Ptr, Ptr) -> Ptr),
entry!(0x00d5_7aa0,hkpcylindershape_link::hkp_cylinder_shape_constructor(Ptr, u32, u32, f32, f32) -> Ptr),
entry!(0x00d5_7b20,hkpcylindershape_service::loaded_object_constructor_only_settles_the_constant_when_asked(Ptr, u32) -> Ptr),
entry!(0x00d5_7b70,hkpcylindershape_link::hkp_cylinder_shape_get_aabb_impl(Ptr, Ptr, f32, Ptr)),
entry!(0x00d5_7d50,hkpcylindershape_geometry::hkp_cylinder_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00d9_31a0,hkpcpupostcollidejob_scene::hk_cpu_post_collide_job(Ptr, u32, Ptr) -> u32),
entry!(0x00d9_3380,hkpcpuagentsectorjob_scene::hk_cpu_agent_sector_job(Ptr, u32, Ptr) -> u32),
entry!(0x00d9_3ba0,hkpcpubroadphasejob_broad_phase_job::hk_cpu_broad_phase_job(Ptr, u32, Ptr) -> u32),
entry!(0x00d9_43d0,hkpcpuintegratemotionjob_group::hk_cpu_integrate_motion_job(Ptr, u32, Ptr) -> u32),
entry!(0x00d9_4570,hkpcpusolveconstraintsjobs_group::zeroes_the_block_only_without_a_selector(Ptr, u32, Ptr) -> u32),
entry!(0x00d9_47e0,hkpcpusolveconstraintsjobs_group::hk_cpu_solve_constraints_job(Ptr, u32, Ptr) -> u32),
entry!(0x00d9_4a80,hkpcpubuildjacobiansjob_group::hk_cpu_build_jacobians_job(Ptr, u32, Ptr) -> u32),
entry!(0x00d9_4c40,hkpcpufirejacobiansetupcallbackjob_group::hk_cpu_fire_jacobian_setup_callback_job(Ptr, u32, Ptr) -> u32),
entry!(0x00d9_5130,hkpcpuintegratejob_solver_tasks::create_build_jacobian_and_solve_jacobian_task_collection(Ptr, u32, Ptr, Ptr, Ptr)),
entry!(0x00d9_5cf0,hkpcpuintegratejob_solver_tasks::integrate_job(Ptr, u32, Ptr) -> u32),
entry!(0x00d9_e2e0,hkpendofstepcallbackutil_group::calls_back_for_the_flagged_entries(Ptr, Ptr, u32)),
entry!(0x00d9_e4a0,hkpendofstepcallbackutil_group::drops_the_matching_16_byte_entries(Ptr, Ptr)),
entry!(0x00d9_e680,hkpendofstepcallbackutil_group::drops_the_matching_12_byte_entries(Ptr, Ptr)),
entry!(0x00d9_e8b0,hkpendofstepcallbackutil_group::merges_by_key(Ptr, Ptr)),
entry!(0x00d9_ea80,hkpendofstepcallbackutil_group::hkp_end_of_step_callback_util_post_simulation_callback(Ptr, u32)),
entry!(0x00df_6b50,hkpcpuworldgetclosestpointsjob_world_queries::hk_cpu_world_get_closest_points_job(u32, Ptr) -> u32),
entry!(0x00df_7010,hkpcpumoppaabbjob_group::hk_cpu_mopp_aabb_query_job(u32, Ptr) -> u32),
entry!(0x00df_7340,hkpcpuworldlinearcastjob_world_queries::hk_cpu_world_linear_cast_job(u32, Ptr) -> u32),
entry!(0x00df_7e20,hkpcpukdtreebuildjob_group::hk_cpu_kd_tree_build_fast_distributed_job(u32, Ptr) -> u32),
entry!(0x00df_8440,hkpcpukdtreebuildjob_group::hk_cpu_kd_tree_build_fast_distributed_sub_job(u32, Ptr) -> u32),
entry!(0x00df_8570,hkpcpukdtreebuildjob_group::hk_cpu_kd_tree_build_coordinator_job(u32, Ptr) -> u32),
entry!(0x00df_8990,hkpcpuworldraycastjob_scene::hkp_fixed_buffer_ray_hit_collector_add_ray_hit(u32, u32, u32) -> u32),
entry!(0x00df_8aa0,hkpcpuworldraycastjob_agent::a_null_object_only_clears_the_output_byte(Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00df_8df0,hkpcpuworldraycastjob_geometry::hk_cpu_world_ray_cast_job(u32, Ptr) -> u32),
entry!(0x00df_94b0,hkpcpushaperaycastjob_group::hk_cpu_shape_ray_cast_job(u32, Ptr) -> u32),
entry!(0x00df_f6a0,hkpdisplaybindingdataclass_utility::destructor_releases_the_reference_and_the_array(Ptr)),
entry!(0x00df_f730,hkpdisplaybindingdataclass_utility::destructor_empties_both_arrays_and_keeps_borrowed_storage(Ptr)),
entry!(0x00e4_67d0,hkpdisableentitycollisionfilter_geometry::entity_list_walk_disables_a_match_on_either_address(Ptr, Ptr, u32, u32) -> Ptr),
entry!(0x00e4_6900,hkpdisableentitycollisionfilterclass_utility::destructor_detaches_the_listener_and_frees_the_entity_array(Ptr)),
entry!(0x00e4_8290,hkpdefaultworldmemorywatchdog_scene::hkp_default_world_memory_watch_dog_remove_objects_from_island(Ptr, i32, u32, Ptr)),
entry!(0x00e4_8300,hkpdefaultworldmemorywatchdog_scene::hkp_default_world_memory_watch_dog_free_heap_memory_till_requested_amount_is_available(Ptr, Ptr)),
entry!(0x00e4_de10,hkpcpukdtreeraycastjob_agent::hkp_kd_tree_cpu_broadphase_bundle_cast_collector_add_mid_phase_hit(Ptr, Ptr, u32)),
]
}
