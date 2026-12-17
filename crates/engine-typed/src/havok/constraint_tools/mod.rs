//! Constraint tools in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod continuous_impact_havok;
pub mod hkpconstraintchaininstance_dispatch;
pub mod hkpconstraintchaininstance_sdk;
pub mod hkpconstraintchaininstanceaction_sdk;
pub mod hkpconstraintchainutil_conversion;
pub mod hkpconstraintdata_scene;
pub mod hkpconstraintdatacloningutil_geometry;
pub mod hkpconstraintdatacloningutil_link;
pub mod hkpconstraintdrawer_link;
pub mod hkpconstraintdrawer_sdk;
pub mod hkpconstraintinstance_constraint_frames;
pub mod hkpconstraintinstance_dispatch;
pub mod hkpconstraintinstance_query;
pub mod hkpconstraintinstance_sdk;
pub mod hkpconstraintsolversetup_constraint_frames;
pub mod hkpconstraintsolversetup_conversion;
pub mod hkpconstraintsolversetup_dispatch;
pub mod hkpconstraintsolversetup_sdk;
pub mod hkpconstraintsolversetup_service;
pub mod hkpconstraintutils_dispatch;
pub mod hkpconstraintutils_link;
pub mod hkpconstraintutils_sdk;
pub mod hkpconstraintutils_service;
pub mod hkpconstraintutils_state;
pub mod hkpconstraintviewer_dispatch;
pub mod hkpconstraintviewer_link;
pub mod hkpconstraintviewer_service;
pub mod hkpcontactpointviewer_link;
pub mod hkpcontinuousgsk_callback;
pub mod hkpcontinuousgsk_link;
pub mod hkpcontinuousgsk_traversal;
pub mod scalar_havok;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00cf_30f0,hkpconstraintinstance_constraint_frames::transform_instance(Ptr, Ptr)),
entry!(0x00cf_3d00,hkpconstraintinstance_sdk::set_modifier_vectors(Ptr, Ptr, Ptr)),
entry!(0x00cf_3dd0,scalar_havok::get_entity_value(Ptr) -> u32),
entry!(0x00cf_3e60,hkpconstraintinstance_dispatch::attaching_fills_a_missing_entity_with_the_fixed_body_of_the_other_world(Ptr)),
entry!(0x00cf_3fa0,hkpconstraintinstance_query::clone_instance(Ptr, u32, u32, u32) -> Ptr),
entry!(0x00d2_1a60,hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(Ptr, u32, Ptr)),
entry!(0x00d6_9260,hkpconstraintviewer_service::draw(Ptr, Ptr, Ptr, u32)),
entry!(0x00d6_9730,hkpconstraintviewer_link::post_simulation_callback(Ptr, Ptr)),
entry!(0x00d6_98b0,hkpconstraintviewer_dispatch::construct_viewer(Ptr, Ptr) -> Ptr),
entry!(0x00d6_9920,hkpconstraintviewer_dispatch::destruct_viewer(Ptr) -> u32),
entry!(0x00d8_5700,hkpconstraintdatacloningutil_link::a_point_to_path_copy_takes_the_original_path_and_releases_the_answer(Ptr) -> Ptr),
entry!(0x00d8_58f0,hkpconstraintdatacloningutil_geometry::hkp_constraint_data_cloning_util_clone_if_can_have_motors(Ptr) -> Ptr),
entry!(0x00d8_83c0,hkpconstraintsolversetup_dispatch::calc_buffer_offsets_for_solve(Ptr, u32, u32, Ptr) -> u32),
entry!(0x00d8_8470,hkpconstraintsolversetup_conversion::constraints_fit_buffers(Ptr, Ptr, Ptr, u32) -> Ptr),
entry!(0x00d8_8580,hkpconstraintsolversetup_sdk::one_step_integrate(u32, u32, u32, Ptr, i32)),
entry!(0x00d8_8670,hkpconstraintsolversetup_sdk::internal_add_accumulators(Ptr, Ptr, u32)),
entry!(0x00d8_8760,hkpconstraintsolversetup_sdk::internal_add_jacobian_schemas(Ptr, Ptr, u32, Ptr)),
entry!(0x00d8_89f0,hkpconstraintsolversetup_service::calc_buffer_size(Ptr) -> u32),
entry!(0x00d8_8aa0,hkpconstraintsolversetup_service::calc_buffer_size_answers_the_lane_offset_for_base_zero_without_freeing(Ptr) -> u32),
entry!(0x00d8_8b50,hkpconstraintsolversetup_constraint_frames::hkp_constraint_solver_setup_solve(u32, u32, Ptr, Ptr, u32, u32, Ptr, i32) -> u32),
entry!(0x00db_49b0,hkpcontinuousgsk_callback::calc_point_velocity_assuming_angular_velocity_error(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32) -> f32),
entry!(0x00db_4b50,hkpcontinuousgsk_traversal::collide_init_matrices(Ptr, u32, Ptr)),
entry!(0x00db_4ca0,hkpcontinuousgsk_link::collide_point_with_plane_final(Ptr, Ptr, Ptr, u32, u32, u32, u32, u32, Ptr) -> f32),
entry!(0x00db_4e40,continuous_impact_havok::sweep_points(Ptr, Ptr, Ptr) ),
entry!(0x00db_52c0,hkpcontinuousgsk_callback::calc_separating_normal(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00db_54b0,continuous_impact_havok::refine_impact(Ptr, Ptr, Ptr, u32, Ptr, Ptr, u32, u32, u32, u32, Ptr) ),
entry!(0x00db_60c0,continuous_impact_havok::find_impact(Ptr, u32, u32, u32, Ptr, Ptr, Ptr) ),
entry!(0x00dd_04d0,hkpconstraintchaininstance_sdk::adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short(Ptr, Ptr)),
entry!(0x00dd_05c0,hkpconstraintchaininstance_dispatch::hkp_constraint_chain_instance_destructor(Ptr)),
entry!(0x00de_2aa0,hkpcontactpointviewer_link::display_arrow(Ptr, Ptr, Ptr, u32, u32, u32)),
entry!(0x00de_2da0,hkpcontactpointviewer_link::draw_all_contact_points_in_island(Ptr, Ptr)),
entry!(0x00de_4530,hkpconstraintdrawer_link::draw_body_frames(Ptr, u32, u32)),
entry!(0x00de_47e0,hkpconstraintdrawer_sdk::update_common_parameters(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00e0_63f0,hkpconstraintchaininstanceaction_sdk::hkp_constraint_chain_instance_action_get_entities(Ptr, Ptr)),
entry!(0x00e5_a800,hkpconstraintutils_link::set_hinge_pivot_to_optimal_position(Ptr)),
entry!(0x00e5_aac0,hkpconstraintutils_state::convert_to_limits(Ptr) -> Ptr),
entry!(0x00e5_ad40,hkpconstraintutils_dispatch::get_constraint_pivots(Ptr, Ptr, Ptr) -> u32),
entry!(0x00e5_ae60,hkpconstraintutils_sdk::get_constraint_motors(Ptr, Ptr, Ptr, Ptr) -> u32),
entry!(0x00e5_af80,hkpconstraintutils_service::check_and_fix_constraint(Ptr, Ptr, u32, u32) -> Ptr),
entry!(0x00e5_b510,hkpconstraintchainutil_conversion::build_powered_chain(Ptr, u8) -> Ptr),
]
}
