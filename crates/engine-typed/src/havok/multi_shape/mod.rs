//! Havok shape and simulation functions in FalloutNV.exe 1.4.0.525.
use crate::havok::records::HkpMultiSphereShape;
use engine_core::prelude::*;
pub mod hkpmultirayconvexagent_geometry;
pub mod hkpmultirayconvexagent_ray_contacts;
pub mod hkpmultirayconvexagent_request;
pub mod hkpmultirayconvexagent_scene;
pub mod hkpmultirayshape_ray_contacts;
pub mod hkpmultirayshape_scene;
pub mod hkpmultisphereagent_geometry;
pub mod hkpmultisphereshape_callback;
pub mod hkpmultisphereshape_geometry;
pub mod hkpmultisphereshape_object;
pub mod hkpmultisphereshape_record;
pub mod hkpmultispheretriangleagent_ray_contacts;
pub mod hkpmultispheretriangleagent_scene;
pub mod hkpmultispheretriangleagent_sdk;
pub mod hkpmultispheretriangleagent_traversal;
pub mod hkpmultithreadedsimulation_dispatch;
pub mod hkpmultithreadedsimulation_geometry;
pub mod hkpmultithreadedsimulation_scene;
pub mod hkpmultithreadedsimulation_threaded_steps;
pub mod hkppaircollisionfilter_query;
pub mod hkppaircollisionfilter_sdk;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00d0_22b0,hkpmultithreadedsimulation_threaded_steps::step_begin_st(Ptr, u32, u32) -> u32),
entry!(0x00d0_26e0,hkpmultithreadedsimulation_scene::mt_entity_entity_broad_phase_listener_add_collision_pair(Ptr, u32)),
entry!(0x00d0_27c0,hkpmultithreadedsimulation_scene::mt_entity_entity_broad_phase_listener_remove_collision_pair(Ptr, u32)),
entry!(0x00d0_2930,hkpmultithreadedsimulation_geometry::process_agent_nn_entries_from_multiple_islands(Ptr, u32, i32, u32, i32, u32, u32)),
entry!(0x00d0_2c80,hkpmultithreadedsimulation_dispatch::hkp_multi_threaded_simulation_construct(Ptr, u32) -> Ptr),
entry!(0x00d0_2e70,hkpmultithreadedsimulation_scene::add_toi_event_with_critical_section_lock(Ptr, u32, u32, u32)),
entry!(0x00d0_3030,hkpmultithreadedsimulation_geometry::process_agent_nn_entries(Ptr, u32, i32, u32, u32, u32)),
entry!(0x00d0_3290,hkpmultithreadedsimulation_threaded_steps::finish_mt_step(Ptr, u32, u32) -> u32),
entry!(0x00d0_3970,hkpmultithreadedsimulation_scene::collide_entities_of_one_island_narrow_phase_continuous_toi_only(Ptr, u32, i32, u32, u32)),
entry!(0x00d0_3c20,hkpmultithreadedsimulation_geometry::collide_entities_needing_psi_collision_detection_narrow_phase_toi_only(Ptr, u32, u32)),
entry!(0x00d0_4200,hkpmultithreadedsimulation_scene::hk_algorithm_quick_sort_recursive_hkp_typed_broad_phase_handle_pair(Ptr, i32, i32, u32)),
entry!(0x00d2_a610,hkpmultisphereshape_callback::best_hit_picks_the_smallest_fraction_below_the_output(Ptr, Ptr, Ptr, Ptr, i32, Ptr) -> i32),
entry!(0x00d2_a7c0,hkpmultisphereshape_record::hkp_multi_sphere_shape_get_aabb_impl(Ptr<HkpMultiSphereShape>, Ptr, f32, Ptr)),
entry!(0x00d2_a960,hkpmultisphereshape_geometry::internal_records_the_hit_spheres_with_their_fractions(Ptr, Ptr, Ptr, i32, Ptr) -> i32),
entry!(0x00d2_abe0,hkpmultisphereshape_object::hkp_multi_sphere_shape_cast_ray_with_collector_impl(Ptr<HkpMultiSphereShape>, Ptr, Ptr, Ptr)),
entry!(0x00d3_7010,hkpmultirayconvexagent_scene::hkp_multi_ray_convex_agent_get_closest_points(Ptr, Ptr, Ptr, u32, Ptr)),
entry!(0x00d3_7280,hkpmultirayconvexagent_request::check_closest_points(Ptr, Ptr, u32, Ptr)),
entry!(0x00d3_74f0,hkpmultirayconvexagent_scene::hkp_multi_ray_convex_agent_static_get_penetrations(Ptr, Ptr, u32, Ptr)),
entry!(0x00d3_76b0,hkpmultirayconvexagent_geometry::the_constructor_makes_an_id_per_ray_and_grows_the_array_when_needed(Ptr, Ptr, u32, u32, u32) -> Ptr),
entry!(0x00d3_77d0,hkpmultirayconvexagent_scene::the_registration_hands_over_two_records(Ptr)),
entry!(0x00d3_78e0,hkpmultirayconvexagent_ray_contacts::hkp_multi_ray_convex_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_7c10,hkpmultirayconvexagent_ray_contacts::hkp_symmetric_agent_linear_cast_multi_ray_convex_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_7e10,hkpmultispheretriangleagent_scene::hkp_multi_sphere_triangle_agent_cleanup(Ptr, u32)),
entry!(0x00d3_7ed0,hkpmultispheretriangleagent_scene::hkp_multi_sphere_triangle_agent_get_penetrations(Ptr, u32, u32, u32, u32)),
entry!(0x00d3_8130,hkpmultispheretriangleagent_scene::static_get_penetrations_builds_its_own_cache(u32, u32, u32, u32)),
entry!(0x00d3_8390,hkpmultispheretriangleagent_traversal::hkp_multi_sphere_triangle_agent_get_closest_points(Ptr, u32, u32, u32, u32)),
entry!(0x00d3_86c0,hkpmultispheretriangleagent_traversal::static_get_closest_points_does_the_same_with_its_own_cache(u32, u32, u32, u32)),
entry!(0x00d3_89f0,hkpmultispheretriangleagent_sdk::registration_makes_two_records(u32)),
entry!(0x00d3_8b00,hkpmultispheretriangleagent_ray_contacts::hkp_multi_sphere_triangle_agent_process_collision(Ptr, u32, u32, u32, u32)),
entry!(0x00d3_8f10,hkpmultispheretriangleagent_traversal::hkp_symmetric_agent_linear_cast_multi_sphere_triangle_process_collision(Ptr, u32, u32, u32, u32)),
entry!(0x00d4_4b00,hkpmultisphereagent_geometry::hkp_multi_sphere_agent_construct(Ptr, u32, u32, u32, u32) -> Ptr),
entry!(0x00de_f1e0,hkppaircollisionfilter_sdk::counters_keep_their_high_half(Ptr, u32, u32) -> u32),
entry!(0x00de_f2b0,hkppaircollisionfilter_sdk::counting_a_pair_up_and_down_uses_the_symmetric_key(Ptr, u32, u32) -> u32),
entry!(0x00de_f3d0,hkppaircollisionfilter_query::looking_up_a_pair_compares_the_index_with_the_highest_one(Ptr, u32, u32, u32) -> u32),
entry!(0x00e3_c680,hkpmultirayshape_ray_contacts::initialize_ray_shape(Ptr, Ptr, i32, f32) -> Ptr),
entry!(0x00e3_c800,hkpmultirayshape_scene::hkp_multi_ray_shape_get_aabb_impl(Ptr, Ptr, u32, Ptr)),
]
}
