//! Collision utilities in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
crate::image! {
    pub struct HkpCharacterMotion / HkpCharacterMotionImage: 0x120 {
        0x00 vtable: u32,
        0x4 reserved_4: [u8; 284],
    }
}
pub mod hkpcharactermotion_state;
pub mod hkpcharactermotion_streaming;
pub mod hkpcharactermovementutil_link;
pub mod hkpclosestcdpointcollector_scene;
pub mod hkpcollectioncollectionagent3_collection_pairs;
pub mod hkpcollectioncollectionagent3_contact_features;
pub mod hkpcollectioncollectionagent3_numeric;
pub mod hkpcollectioncollectionagent3_scene;
pub mod hkpcollectioncollectionagent3_utility;
pub mod hkpcollidablemediator_scene;
pub mod hkpcollidecapsuleutil_callback;
pub mod hkpcollidecapsuleutil_link;
pub mod hkpcollidecapsuleutil_utility;
pub mod hkpcollidetriangleutil_contact_features;
pub mod hkpcollisioncallbackutil_agent;
pub mod hkpcompressedmeshshape_geometry;
pub mod hkpcompressedsampledheightfieldshape_scene;
pub mod hkpcompressedsampledheightfieldshape_utility;
pub mod hkpconstrainedsystemfilterclass_contact_features;
pub mod hkpconstraintatom_contact;
pub mod hkpconstraintatom_dispatch;
pub mod hkpconstraintatom_query;
pub mod hkpconstraintatom_sdk;
pub mod hkpconstraintatomutil_dispatch;
pub mod hkpconstraintatomutil_link;
pub mod hkpconstraintchaindrawer_constraint_frames;
pub mod scalar_havok;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00cb_fb90, scalar_havok::hkp_collision_filter_num_shape_key_hits_limit_breached(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00cd_3b20, hkpclosestcdpointcollector_scene::hkp_closest_cd_point_collector_add_cd_point(Ptr, Ptr)),
        entry!(0x00cd_58b0, hkpcollidecapsuleutil_link::hk_collide_capsule_util_manifold_caps_vs_caps(Ptr, f32, Ptr, f32, Ptr) -> u32),
        entry!(0x00cd_6120, hkpcollidecapsuleutil_utility::the_triangle_helper_makes_the_normal_and_the_transposed_matrix(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00cd_6260, hkpcollidecapsuleutil_callback::hk_collide_capsule_util_clostest_point_caps_vs_caps(Ptr, f32, Ptr, f32, f32, Ptr) -> u32),
        entry!(0x00cd_6520, hkpcollidecapsuleutil_callback::hk_collide_capsule_util_caps_vs_tri(Ptr, f32, Ptr, f32, Ptr, f32, u32, Ptr, Ptr)),
        entry!(0x00cd_7850, hkpcollidetriangleutil_contact_features::hkp_collide_triangle_util_closest_point_triangle(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d0_ae80, hkpcollisioncallbackutil_agent::hkp_collision_callback_util_constraint_added_callback(u32, Ptr)),
        entry!(0x00d0_af60, hkpcollisioncallbackutil_agent::hkp_collision_callback_util_constraint_removed_callback(u32, Ptr)),
        entry!(0x00d1_ecc0, hkpcharactermotion_streaming::hkp_character_motion_get_inertia_local(Ptr<HkpCharacterMotion>, Ptr)),
        entry!(0x00d1_ed00, hkpcharactermotion_streaming::hkp_character_motion_get_inertia_world(Ptr<HkpCharacterMotion>, Ptr)),
        entry!(0x00d1_ee40, hkpcharactermotion_state::hkp_character_motion_get_inertia_inv_local(Ptr<HkpCharacterMotion>, Ptr)),
        entry!(0x00d1_ee80, hkpcharactermotion_streaming::hkp_character_motion_get_inertia_inv_world(Ptr<HkpCharacterMotion>, Ptr)),
        entry!(0x00d2_1d10, hkpconstraintatom_contact::soft_contact_saves_the_vectors_and_blends_with_them(Ptr, u32, u32, u32, Ptr, u32, Ptr)),
        entry!(0x00d2_1e00, hkpconstraintatom_sdk::hkp_mass_changer_modifier_constraint_atom_collision_response_begin_callback(Ptr, u32, Ptr, u32, Ptr, u32)),
        entry!(0x00d2_1f10, hkpconstraintatom_sdk::soft_contact_saves_the_vectors_and_blends_with_them(Ptr, u32, u32, Ptr, u32, Ptr)),
        entry!(0x00d2_1f50, hkpconstraintatom_contact::moving_surface_adds_and_removes_the_same_term(Ptr, Ptr, u32, u32, u32, Ptr)),
        entry!(0x00d2_1fc0, hkpconstraintatom_contact::moving_surface_adds_and_removes_the_same_term_ov2(Ptr, Ptr, u32, u32, u32, u32, Ptr)),
        entry!(0x00d2_2030, hkpconstraintatom_dispatch::the_ignore_modifier_subtracts_the_sizes_of_the_atom_it_ends_on(Ptr, Ptr) -> u32),
        entry!(0x00d2_2090, hkpconstraintatom_query::hkp_modifier_constraint_atom_add_modifier_data_to_constraint_info(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d3_4db0, hkpcollectioncollectionagent3_utility::the_visit_block_holds_the_words_and_the_two_answers(u32, u32, Ptr, Ptr, u32, u32, u32)),
        entry!(0x00d3_4e10, hkpcollectioncollectionagent3_numeric::writes_scaled_rounded_and_clamped_boxes(Ptr, Ptr, Ptr, Ptr, i32, Ptr)),
        entry!(0x00d3_51c0, hkpcollectioncollectionagent3_contact_features::hk_collection_bv_tree_agent3_extract_cached_aabbs_or_recalculate(Ptr, u32, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d3_5770, hkpcollectioncollectionagent3_collection_pairs::hkp_collection_collection_agent3_process(Ptr, u32, Ptr, u32, u32) -> Ptr),
        entry!(0x00d3_6360, hkpcollectioncollectionagent3_scene::hk_algorithm_quick_sort_recursive_hk1_axis_sweep_aabb_int_hk_algorithm_less_hk1_axis_sweep_aabb_int(Ptr, i32, i32, u32)),
        entry!(0x00d6_aef0, hkpcharactermovementutil_link::hkp_character_movement_util_calculate_movement(Ptr, Ptr)),
        entry!(0x00d9_2440, hkpconstraintatomutil_dispatch::atom_size_round_up(i32) -> i32),
        entry!(0x00d9_25b0, hkpconstraintatomutil_dispatch::hkp_simple_contact_constraint_atom_util_copy_contents(Ptr, Ptr)),
        entry!(0x00d9_2690, hkpconstraintatomutil_link::hkp_simple_contact_constraint_atom_util_expand_one(Ptr, Ptr) -> Ptr),
        entry!(0x00d9_df50, hkpcollidablemediator_scene::hkp_collidable_mediator_ctor(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00d9_e020, hkpcollidablemediator_scene::hkp_collidable_mediator_project_primitive(Ptr, Ptr, Ptr)),
        entry!(0x00d9_fca0, scalar_havok::hkp_collision_agent_invalidate_tim(Ptr, u32)),
        entry!(0x00d9_fcb0, scalar_havok::hkp_collision_agent_warp_time(Ptr, u32, u32, u32)),
        entry!(0x00d9_fcc0, scalar_havok::hkp_collision_agent_remove_point(Ptr, u32)),
        entry!(0x00d9_fcd0, scalar_havok::hkp_collision_agent_commit_potential(Ptr, u32)),
        entry!(0x00d9_fce0, scalar_havok::hkp_collision_agent_create_zombie(Ptr, u32)),
        entry!(0x00de_6390, hkpconstraintchaindrawer_constraint_frames::hkp_constraint_chain_drawer_draw_constraint(Ptr, Ptr, Ptr, u32, u32)),
        entry!(0x00e3_d9d0, hkpcompressedmeshshape_geometry::hkp_compressed_mesh_shape_convex_piece_get_vertices(Ptr, f32, Ptr, Ptr)),
        entry!(0x00e4_6bf0, hkpconstrainedsystemfilterclass_contact_features::non_entity_collidable(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e4_9510, hkpcompressedsampledheightfieldshape_scene::hkp_compressed_sampled_height_field_shape_calc_size_for_spu(Ptr, u32, i32) -> u32),
        entry!(0x00e4_9530, hkpcompressedsampledheightfieldshape_utility::collide_points_outside_the_grid_keep_the_default_vector(Ptr, Ptr, Ptr)),
]
}
