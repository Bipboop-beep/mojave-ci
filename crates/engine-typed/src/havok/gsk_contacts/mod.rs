//! Collision detection, contacts and shape queries in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpgsk_callback;
pub mod hkpgsk_dispatch;
pub mod hkpgsk_geometry;
pub mod hkpgsk_link;
pub mod hkpgsk_numeric;
pub mod hkpgsk_service;
pub mod hkpgskagentutil_contact_queries;
pub mod hkpgskbaseagent_contact_queries;
pub mod hkpgskbaseagent_link;
pub mod hkpgskbaseagent_sdk;
pub mod hkpgskcache_link;
pub mod hkpgskfagent_scene;
pub mod hkpgskfagent_sdk;
pub mod hkpgskmanifoldutil_contact_features;
pub mod hkpgskmanifoldutil_manifold;
pub mod hkphavoksnapshot_geometry;
pub mod hkphavoksnapshot_snapshot_encoding;
pub mod hkpheightfieldagent_agent;
pub mod hkpheightfieldagent_conversion;
pub mod hkpheightfieldagent_utility;
pub mod hkphingeconstraintdata_scene;
pub mod hkphingeconstraintdata_utility;
pub mod hkpiterativelinearcastagent_linear_queries;
pub mod hkpkdtreecollidableraycaster_scene;
pub mod scalar_havok;
// Each FSUB rounds at the current thread precision before the zero comparison.
fn surface_gap(distance: f32, radius_a: f32, radius_b: f32) -> f32 {
    let first = x87_sub(x87_load32(distance.to_bits()), x87_m32(radius_a.to_bits()));
    f32::from_bits(x87_store32(x87_sub(first, x87_m32(radius_b.to_bits()))))
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00cb_e1b0,scalar_havok::hkp_hinge_constraint_data_set_body_to_notify(Ptr, u32) -> Ptr),
entry!(0x00cb_e1e0,scalar_havok::hkp_hinge_constraint_data_get_runtime_info(Ptr, u8, Ptr)),
entry!(0x00cb_e240,hkphingeconstraintdata_utility::the_unnamed_setter_rotates_the_axis_and_the_two_built(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00cb_e400,hkphingeconstraintdata_scene::hkp_hinge_constraint_data_set_in_body_space(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00cc_0ae0,hkphavoksnapshot_geometry::the_list_destructor_destroys_its_items_and_frees_an_owned_block(Ptr)),
entry!(0x00cc_0bc0,hkphavoksnapshot_snapshot_encoding::hkp_havok_snapshot_save_under_root_level(Ptr, u32, u32, u32, u32, u32) -> Ptr),
entry!(0x00d3_1770,hkpheightfieldagent_agent::hkp_height_field_agent_cleanup(Ptr, u32)),
entry!(0x00d3_17d0,hkpheightfieldagent_conversion::hkp_height_field_agent_static_get_penetrations(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_19e0,hkpheightfieldagent_conversion::hkp_height_field_agent_static_get_closest_points(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d3_1d30,hkpheightfieldagent_conversion::hkp_height_field_agent_static_linear_cast(Ptr, Ptr, Ptr, u32, u32)),
entry!(0x00d3_2060,hkpheightfieldagent_conversion::constructor_sizes_the_id_array_for_the_spheres(Ptr, Ptr, u32, u32, u32) -> Ptr),
entry!(0x00d3_21e0,hkpheightfieldagent_utility::registration_builds_the_agent_entries_for_the_height_field_pair(Ptr)),
entry!(0x00d3_2270,hkpheightfieldagent_agent::hk_height_field_ray_forwarding_collector_add_ray_hit(Ptr, Ptr, Ptr)),
entry!(0x00d3_24e0,hkpheightfieldagent_agent::hkp_height_field_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d9_7a40,hkpkdtreecollidableraycaster_scene::hkp_kd_tree_collidable_raycaster_add_mid_phase_hit(Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00d9_7c90,hkpkdtreecollidableraycaster_scene::hk_kd_tree_collidable_ray_bundle_caster_add_mid_phase_hit(Ptr, Ptr, Ptr)),
entry!(0x00da_8390,hkpgsk_dispatch::find_closest_triangle_backup(Ptr, Ptr, Ptr) -> i32),
entry!(0x00da_8500,hkpgsk_dispatch::hkp_gsk_check_triangle_boundaries(Ptr, Ptr, Ptr, i32) -> u32),
entry!(0x00da_8700,hkpgsk_link::the_plane_helper_faces_the_normal_toward_the_reference_and_measures_the_point(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00da_8820,hkpgsk_link::the_segment_helper_uses_the_reference_for_a_small_cross_product(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00da_8a00,hkpgsk_geometry::hk_gsk_recalc_contact_internal(Ptr, Ptr, u32, u32, Ptr, Ptr, Ptr)),
entry!(0x00da_8fb0,hkpgsk_service::find_closest_triangle(Ptr, Ptr, f32) -> i32),
entry!(0x00da_9210,hkpgsk_link::segment_reduction_builds_a_perpendicular_when_the_point_is_between_the_ends(Ptr, Ptr, u32, Ptr, Ptr)),
entry!(0x00da_9340,hkpgsk_link::hkp_gsk_process_edge_triangle(Ptr, Ptr, Ptr, Ptr, Ptr, u8, u32) -> u32),
entry!(0x00da_98f0,hkpgsk_link::hkp_gsk_reduce_dimension_extended(Ptr)),
entry!(0x00da_9b30,hkpgsk_geometry::hkp_gsk_linear_cast(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00da_a7e0,hkpgsk_link::hkp_gsk_handle_penetration(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00da_ac40,hkpgsk_callback::hkp_gsk_cast_ray(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00da_ad40,hkpgsk_numeric::hkp_gsk_get_closest_feature(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
entry!(0x00da_beb0,hkpgskbaseagent_sdk::stores_the_constant_and_clears_sixteen_bytes(u32, u32)),
entry!(0x00da_bed0,hkpgskbaseagent_sdk::hkp_gsk_base_agent_warp_time(Ptr, f32, f32, u32)),
entry!(0x00da_bf10,hkpgskbaseagent_sdk::hkp_gsk_base_agent_hkp_gsk_base_agent(Ptr, Ptr, Ptr, u32) -> Ptr),
entry!(0x00da_c020,hkpgskbaseagent_link::hkp_gsk_base_agent_calc_separating_normal(Ptr, Ptr, u32, Ptr, Ptr)),
entry!(0x00da_c0b0,hkpgskbaseagent_link::hkp_gsk_base_agent_get_penetrations(Ptr, Ptr, Ptr, u32, Ptr)),
entry!(0x00da_c2b0,hkpgskbaseagent_link::hkp_gsk_base_agent_static_get_penetrations(Ptr, Ptr, u32, Ptr)),
entry!(0x00da_c450,hkpgskbaseagent_link::hkp_gsk_base_agent_static_get_closest_points(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00da_c7f0,hkpgskbaseagent_contact_queries::hkp_gsk_base_agent_get_closest_point(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00da_cb20,hkpgskfagent_sdk::answers_the_count_when_the_id_is_missing(Ptr, u32) -> u32),
entry!(0x00da_cb60,hkpgskfagent_sdk::stores_the_id_in_the_first_free_entry(Ptr, u32) -> u32),
entry!(0x00da_cba0,hkpgskfagent_sdk::clears_the_two_bytes_of_the_entry_with_the_id(Ptr, u32) -> u32),
entry!(0x00da_cd50,hkpgskfagent_scene::hkp_gskf_agent_process_collision(Ptr, u32, u32, u32, u32)),
entry!(0x00da_d640,hkpgskmanifoldutil_manifold::hkgsk_manifold_cleanup(Ptr, Ptr, u32)),
entry!(0x00da_d6a0,hkpgskmanifoldutil_manifold::vertex_against_vertex(Ptr, Ptr, Ptr) -> u32),
entry!(0x00da_d720,hkpgskmanifoldutil_manifold::vertex_against_edge(Ptr, Ptr, Ptr) -> u64),
entry!(0x00da_d860,hkpgskmanifoldutil_manifold::edge_against_vertex(Ptr, Ptr, Ptr) -> u64),
entry!(0x00da_d990,hkpgskmanifoldutil_manifold::dispatch_simplex_by_vertex_counts(Ptr, Ptr, Ptr) -> u32),
entry!(0x00da_e220,hkpgskmanifoldutil_contact_features::hkgsk_manifold_remove_point(Ptr)),
entry!(0x00da_e340,hkpgskfagent_scene::hkp_gskf_agent_remove_point(Ptr, u32)),
entry!(0x00da_f540,hkpiterativelinearcastagent_linear_queries::hkp_iterative_linear_cast_agent_linear_cast(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00da_f8e0,hkpiterativelinearcastagent_linear_queries::hkp_iterative_linear_cast_agent_static_linear_cast(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00da_fcd0,hkpgskcache_link::hkp_gsk_cache_init(Ptr<HkpGskCache>, Ptr, Ptr, Ptr)),
entry!(0x00db_4180,hkpgskagentutil_contact_queries::hkgsk_agent_util_process_collision_no_tim(Ptr, u32, Ptr, Ptr, Ptr, Ptr, Ptr)),
]
}

crate::image! {
    pub struct HkpGskCache / HkpGskCacheImage: 0xc {
        0x00 m_vertices_0: u16,
        0x02 m_vertices_1: u16,
        0x04 m_vertices_2: u16,
        0x06 m_vertices_3: u16,
        0x08 m_dimA: u8,
        0x09 m_dimB: u8,
        0x0a m_maxDims: u8,
        0x0b m_gskFlags: u8,
    }
}
