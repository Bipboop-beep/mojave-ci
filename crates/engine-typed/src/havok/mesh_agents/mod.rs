//! Mesh agents, welding and shape collections in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkplistagent_link;
pub mod hkplistagent_scene;
pub mod hkplistshape_link;
pub mod hkplistshape_list_bounds;
pub mod hkplistshape_record;
pub mod hkpmalleableconstraintdata_sdk;
pub mod hkpmeshweldingutility_convex_pairs;
pub mod hkpmeshweldingutility_dispatch;
pub mod hkpmeshweldingutility_geometry;
pub mod hkpmeshweldingutility_link;
pub mod hkpmidphaseviewer_agent;
pub mod hkpmidphaseviewer_dispatch;
pub mod hkpmoppaabbcastvirtualmachine_box_casts;
pub mod hkpmoppaabbcastvirtualmachine_dispatch;
pub mod hkpmoppagent_sdk;
pub mod hkpmoppagent_state;
pub mod hkpmoppagent_vector;
pub mod hkpmoppbvtreeshape_object;
pub mod hkpmoppbvtreeshape_sdk;
pub mod hkpmoppcachedshapemediator_scene;
pub mod hkpmoppcachedshapemediator_shape_bounds;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00cd_f7c0,hkpmalleableconstraintdata_sdk::hkp_malleable_constraint_data_build_jacobian(Ptr, Ptr, u32)),
entry!(0x00cf_4fb0,hkplistshape_list_bounds::merge_child_bounds(Ptr<HkpListShape>, Ptr)),
entry!(0x00cf_5440,hkplistshape_record::hkp_list_shape_calc_content_statistics(Ptr<HkpListShape>, Ptr, u32)),
entry!(0x00cf_54d0,hkplistshape_link::hkp_list_shape_set_shapes(Ptr<HkpListShape>, Ptr, i32, Ptr, u32)),
entry!(0x00cf_5590,hkplistshape_list_bounds::hkp_list_shape_get_aabb_impl(Ptr<HkpListShape>, Ptr, f32, Ptr)),
entry!(0x00cf_5640,hkplistshape_link::hkp_list_shape_constructor(Ptr<HkpListShape>, Ptr, i32, u32) -> Ptr<HkpListShape>),
entry!(0x00d2_f0d0,hkpmoppagent_vector::hkp_mopp_agent_static_linear_cast(Ptr, Ptr, Ptr, u32, u32)),
entry!(0x00d2_f2c0,hkpmoppagent_sdk::three_entries_are_registered_with_their_types(Ptr)),
entry!(0x00d3_1610,hkpmoppagent_state::hkp_symmetric_agent_linear_cast_mopp_agent_process_collision(u32, u32, u32, u32, Ptr)),
entry!(0x00d3_69a0,hkplistagent_scene::hkp_list_agent_process_collision(Ptr, u32, Ptr, Ptr, u32)),
entry!(0x00d3_6d60,hkplistagent_scene::hkp_symmetric_agent_linear_cast_hkp_list_agent_process_collision(Ptr, u32, u32, u32, Ptr)),
entry!(0x00d3_6e80,hkplistagent_link::hkp_symmetric_agent_hkp_list_agent_linear_cast(Ptr, u32, u32, Ptr, u32, u32)),
entry!(0x00d5_4380,hkpmoppbvtreeshape_object::query_aabb(Ptr<HkpMoppBvTreeShape>, Ptr, u32)),
entry!(0x00d5_4440,hkpmoppbvtreeshape_sdk::hkp_mopp_bv_tree_shape_calc_size_for_spu(Ptr, u32, u32) -> u32),
entry!(0x00d5_4520,hkpmoppbvtreeshape_object::cast_ray_impl(Ptr<HkpMoppBvTreeShape>, Ptr, u32, Ptr) -> Ptr),
entry!(0x00d5_4610,hkpmoppbvtreeshape_object::cast_ray_bundle_impl(Ptr<HkpMoppBvTreeShape>, Ptr, u32, Ptr, u32) -> Ptr),
entry!(0x00d6_a2f0,hkpmidphaseviewer_agent::hkp_midphase_viewer_post_simulation_callback(Ptr, Ptr)),
entry!(0x00d6_a750,hkpmidphaseviewer_dispatch::the_destructor_drops_the_listener_and_the_displays_and_resets_the_list(Ptr)),
entry!(0x00da_7180,hkpmoppaabbcastvirtualmachine_dispatch::the_record_copy_moves_vectors_floats_and_words(Ptr, Ptr)),
entry!(0x00da_71c0,hkpmoppaabbcastvirtualmachine_box_casts::hkp_mopp_aabb_cast_virtual_machine_query_ray_on_tree(Ptr, Ptr, Ptr, Ptr, u32)),
entry!(0x00da_8180,hkpmoppaabbcastvirtualmachine_box_casts::hkp_mopp_aabb_cast_virtual_machine_aabb_cast(Ptr, Ptr, u32, u32)),
entry!(0x00dd_5670,hkpmoppcachedshapemediator_shape_bounds::hkp_mopp_cached_shape_mediator_project_primitives(Ptr, u32, i32, Ptr, i32, Ptr, Ptr)),
entry!(0x00dd_58d0,hkpmoppcachedshapemediator_shape_bounds::hkp_mopp_cached_shape_mediator_find_extents(Ptr, u32, i32, Ptr, i32, Ptr, Ptr)),
entry!(0x00dd_5b00,hkpmoppcachedshapemediator_scene::hkp_mopp_cached_shape_mediator_add_convex_shape(Ptr, Ptr, u32, Ptr, i32)),
entry!(0x00dd_ce10,hkpmeshweldingutility_dispatch::the_angle_quantizer_finds_the_first_index_not_below_the_value(f32) -> u32),
entry!(0x00dd_ced0,hkpmeshweldingutility_dispatch::same_triangle_compares_the_three_vertices_within_a_tolerance(Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00dd_cf60,hkpmeshweldingutility_link::both_points_on_a_vertex_needs_each_to_match_one(Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00dd_d040,hkpmeshweldingutility_dispatch::nearly_perpendicular_is_an_absolute_dot_below_the_limit(Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00dd_d0b0,hkpmeshweldingutility_geometry::run_clip(Ptr, Ptr, Ptr, i32, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00dd_d5a0,hkpmeshweldingutility_dispatch::the_angle_helper_passes_the_two_dot_products_to_the_atan2_approximation(Ptr, Ptr, Ptr) -> f32),
entry!(0x00dd_d940,hkpmeshweldingutility_link::the_prism_has_the_triangle_planes_and_three_side_planes(Ptr, Ptr, f32) -> Ptr),
entry!(0x00dd_dcd0,hkpmeshweldingutility_convex_pairs::hkp_mesh_welding_utility_compute_welding_info_multi_shape(Ptr, Ptr, u32, Ptr, u32)),
entry!(0x00dd_ecf0,hkpmeshweldingutility_dispatch::insertion_index_is_one_past_the_first_smaller_first_float(Ptr, f32, f32, f32)),
entry!(0x00dd_ed60,hkpmeshweldingutility_convex_pairs::default_welding_angle(Ptr) -> f32),
]
}

crate::image! {
    pub struct HkpListShape / HkpListShapeImage: 0x70 {
        0x0 reserved_0: [u8; 24],
        0x18 m_childInfo: Ptr = u32,
        0x1c m_childInfoSize: i32,
        0x20 m_childInfoCapacityAndFlags: u32,
        0x24 reserved_24: [u8; 12],
        0x30 m_aabbHalfExtents: Inline<[f32; 4]> = [u8; 16],
        0x40 m_aabbCenter: Inline<[f32; 4]> = [u8; 16],
        0x50 reserved_50: [u8; 32],
    }
}

crate::image! {
    pub struct HkpMoppBvTreeShape / HkpMoppBvTreeShapeImage: 0x40 {
        0x0 reserved_0: [u8; 20],
        0x14 m_code: Ptr = u32,
        0x18 m_moppData: u32,
        0x1c m_moppDataSize: u32,
        0x20 reserved_20: [u8; 20],
        0x34 m_childShape: Ptr = u32,
        0x38 reserved_38: [u8; 8],
    }
}
