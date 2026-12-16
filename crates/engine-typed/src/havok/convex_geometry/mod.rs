//! Convex geometry in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpconvexlistagent3_convex_pairs;
pub mod hkpconvexlistagent3_dispatch;
pub mod hkpconvexlistagent3_sdk;
pub mod hkpconvexlistshape_conversion;
pub mod hkpconvexlistshape_object;
pub mod hkpconvexpenetrationutil_convex_pairs;
pub mod hkpconvexpenetrationutil_dispatch;
pub mod hkpconvexpiecemeshshape_object;
pub mod hkpconvexradiusbuilder_agent;
pub mod hkpconvexradiusbuilder_display_shapes;
pub mod hkpconvexradiusviewer_group;
pub mod hkpconvexradiusviewer_utility;
pub mod hkpconvexshape_sdk;
pub mod hkpconvexverticesshape_dispatch;
pub mod hkpconvexverticesshape_geometry;
pub mod hkpconvexverticesshape_sdk;
pub mod hkpconvexverticesshape_service;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c9_e1f0,hkpconvexshape_sdk::hkp_convex_shape_get_maximum_projection(Ptr, Ptr) -> f32),
entry!(0x00c9_e250,hkpconvexshape_sdk::hkp_convex_shape_get_centre_impl(Ptr, Ptr)),
entry!(0x00d3_2c40,hkpconvexlistagent3_sdk::update_shape_collection_filter(u32, Ptr, u32, Ptr, u32, u32, u32)),
entry!(0x00d3_2cd0,hkpconvexlistagent3_convex_pairs::process(Ptr, u32, Ptr, Ptr, Ptr) -> u32),
entry!(0x00d3_3260,hkpconvexlistagent3_dispatch::copy_record(Ptr, Ptr) -> Ptr),
entry!(0x00d3_3390,hkpconvexlistagent3_sdk::add_contact_point(Ptr, Ptr, Ptr, u32, u32, Ptr, u32) -> u32),
entry!(0x00d3_34c0,hkpconvexlistagent3_sdk::add_toi(Ptr, Ptr, Ptr, u32, u32, u32, u32, Ptr, u32, u32) -> u32),
entry!(0x00d5_8d60,hkpconvexverticesshape_sdk::hkp_convex_vertices_shape_get_first_vertex(Ptr, Ptr)),
entry!(0x00d5_8d80,hkpconvexverticesshape_sdk::hkp_convex_vertices_shape_get_collision_spheres_impl(Ptr, Ptr) -> Ptr),
entry!(0x00d5_9200,hkpconvexverticesshape_dispatch::hkp_convex_vertices_shape_get_original_vertices(Ptr, Ptr)),
entry!(0x00d5_92a0,hkpconvexverticesshape_geometry::hkp_convex_vertices_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00d5_9760,hkpconvexverticesshape_sdk::borrows_the_blocks_and_derives_the_box(Ptr, Ptr, i32, Ptr, u32, Ptr, f32) -> Ptr),
entry!(0x00d5_9900,hkpconvexverticesshape_dispatch::hkp_convex_vertices_shape_copy_vertex_data(Ptr, Ptr, u32, i32)),
entry!(0x00d5_9bd0,hkpconvexverticesshape_service::hkp_convex_vertices_shape_ctor(Ptr, Ptr, Ptr, f32) -> Ptr),
entry!(0x00d5_9cc0,hkpconvexverticesshape_service::hkp_convex_vertices_shape_transform_vertices_and_plane_equations(Ptr, Ptr)),
entry!(0x00d5_e480,hkpconvexlistshape_object::calc_content_statistics(Ptr, Ptr, u32)),
entry!(0x00d5_e500,hkpconvexlistshape_conversion::hkp_convex_list_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00d6_8970,hkpconvexradiusviewer_group::hkp_convex_radius_viewer_post_simulation_callback(Ptr, Ptr)),
entry!(0x00d6_8aa0,hkpconvexradiusviewer_utility::removing_an_entity_takes_its_id_out_of_the_entry(Ptr, Ptr)),
entry!(0x00d6_8b20,hkpconvexradiusviewer_utility::clearing_an_entry_removes_all_its_geometries(Ptr, u32)),
entry!(0x00d6_8c00,hkpconvexradiusviewer_group::hkp_convex_radius_viewer_entity_added_callback(Ptr, Ptr)),
entry!(0x00de_3110,hkpconvexradiusbuilder_agent::get_plane_to_surface_distance(Ptr) -> f32),
entry!(0x00de_3200,hkpconvexradiusbuilder_agent::add_bounding_planes(Ptr, Ptr, f32)),
entry!(0x00de_3360,hkpconvexradiusbuilder_agent::create_convex_display_from_planes(Ptr, Ptr) -> u32),
entry!(0x00de_3520,hkpconvexradiusbuilder_display_shapes::hkp_convex_radius_builder_build_shape_display(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00df_a940,hkpconvexpenetrationutil_dispatch::a_decided_step_other_than_three_is_the_answer(Ptr<PenetrationState>, u32) -> i32),
entry!(0x00df_aba0,hkpconvexpenetrationutil_convex_pairs::hk_calc_multi_penetration_depth(Ptr, Ptr, Ptr, i32, Ptr, Ptr) -> u32),
entry!(0x00df_b1e0,hkpconvexpenetrationutil_dispatch::state_is_built_from_the_arguments(Ptr<PenetrationState>, u32, u32, Ptr, f32, u32, u32, u32, u32)),
entry!(0x00e4_9410,hkpconvexpiecemeshshape_object::calc_content_statistics(Ptr, Ptr, u32)),
]
}

crate::image! {
    pub struct PenetrationState / PenetrationStateImage: 0x70 {
        0x0 reserved_0: [u8; 48],
        0x30 m_perturbed: Inline<[f32; 4]> = [u8; 16],
        0x40 m_radius: Inline<[f32; 4]> = [u8; 16],
        0x50 m_radiusSquared: f32,
        0x54 m_field54: u32,
        0x58 m_field58: u32,
        0x5c m_attempts: i32,
        0x60 m_field60: u32,
        0x64 m_field64: u32,
        0x68 m_field68: u32,
        0x6c m_firstAttempt: u32,
    }
}
