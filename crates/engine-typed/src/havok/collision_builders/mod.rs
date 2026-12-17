//! Collision agents, broad phase and constraint builders in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
crate::image! {
    pub struct HkpBoxShape / HkpBoxShapeImage: 0x30 {
        0x00 vtable: u32,
        0x04 m_memSizeAndFlags: u16,
        0x06 m_referenceCount: i16,
        0x08 m_userData: u32,
        0x0C m_type: u32,
        0x10 m_radius: f32,
        0x14 reserved_14: [u8; 28],
    }
}
pub mod hkpboxshape_agent;
pub mod hkpboxshape_geometry;
pub mod hkpboxshape_record;
pub mod hkpbreakableconstraintdata_group;
pub mod hkpbroadphaseborder_group;
pub mod hkpbroadphaseviewer_dispatch;
pub mod hkpbroadphaseviewer_scene;
pub mod hkpbuildjacobianfromatoms_link;
pub mod hkpbuildjacobianfromatoms_manifold;
pub mod hkpbuildjacobianfromatoms_spatial;
pub mod hkpbuildjacobianfromatoms_sweep;
pub mod hkpbvagent_agent;
pub mod hkpbvagent_forward;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c9_dc40, hkpboxshape_agent::hkp_box_shape_get_supporting_vertex_impl(Ptr<HkpBoxShape>, Ptr, Ptr)),
        entry!(0x00c9_dcd0, hkpboxshape_record::hkp_box_shape_convert_vertex_ids_to_vertices_impl(Ptr<HkpBoxShape>, Ptr, i32, Ptr)),
        entry!(0x00c9_dd30, hkpboxshape_record::hkp_box_shape_get_collision_spheres_impl(Ptr<HkpBoxShape>, Ptr) -> Ptr),
        entry!(0x00c9_de40, hkpboxshape_geometry::hkp_box_shape_cast_ray_impl(Ptr<HkpBoxShape>, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00d0_b630, hkpbroadphaseborder_group::collected_entities_are_sorted_handled_and_freed(Ptr, u32)),
        entry!(0x00d0_b6a0, hkpbroadphaseborder_group::an_overlap_of_a_non_body_collidable_is_ignored(Ptr, Ptr)),
        entry!(0x00d0_b710, hkpbroadphaseborder_group::hkp_broad_phase_border_construct(Ptr, u32, u32, u8) -> Ptr),
        entry!(0x00d4_53d0, hkpbvagent_agent::constructor_makes_the_first_agent_for_the_bounding_volume(Ptr, Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(0x00d4_54c0, hkpbvagent_agent::hkp_bv_agent_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d4_5660, hkpbvagent_agent::hkp_bv_agent_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)),
        entry!(0x00d4_5800, hkpbvagent_agent::static_linear_cast_goes_through_the_static_table(Ptr, Ptr, Ptr, u32, u32)),
        entry!(0x00d4_5970, hkpbvagent_forward::hkp_bv_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, u32)),
        entry!(0x00d4_5af0, hkpbvagent_forward::static_point_queries_use_their_table_slots_1(Ptr, Ptr, Ptr, u32)),
        entry!(0x00d4_5c50, hkpbvagent_forward::hkp_bv_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, u32)),
        entry!(0x00d4_5dd0, hkpbvagent_forward::static_point_queries_use_their_table_slots_2(Ptr, Ptr, Ptr, u32)),
        entry!(0x00d4_5f80, hkpbvagent_agent::registration_hands_the_dispatcher_both_entries(Ptr)),
        entry!(0x00d4_e0f0, hkpbreakableconstraintdata_group::hkp_breakable_constraint_data_build_jacobian(Ptr, Ptr, u32)),
        entry!(0x00d4_e1e0, hkpbreakableconstraintdata_group::hkp_breakable_constraint_data_build_jacobian_callback(Ptr, Ptr)),
        entry!(0x00d6_a9b0, hkpbroadphaseviewer_scene::hkp_broadphase_viewer_post_simulation_callback(Ptr, Ptr)),
        entry!(0x00d6_ac40, hkpbroadphaseviewer_dispatch::the_destructor_unregisters_destroys_and_frees(Ptr)),
        entry!(0x00d6_c630, hkpbuildjacobianfromatoms_sweep::limit_records_add_the_rotation_error_and_tag_the_limit(Ptr, Ptr, Ptr, Ptr, f32, f32)),
        entry!(0x00d6_c970, hkpbuildjacobianfromatoms_sweep::plain_axis_records_carry_the_axis_the_angular_terms_and_the_mass(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d6_cb30, hkpbuildjacobianfromatoms_sweep::the_angular_record_scales_the_motor_terms(Ptr, Ptr, Ptr)),
        entry!(0x00d6_cc80, hkpbuildjacobianfromatoms_manifold::begin_angular_motor(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d6_cd70, hkpbuildjacobianfromatoms_manifold::hk1d_angular_velocity_motor_begin_jacobian(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d6_ce70, hkpbuildjacobianfromatoms_sweep::hk1d_angular_velocity_motor_commit_jacobian(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d6_ced0, hkpbuildjacobianfromatoms_link::the_atom_supplies_the_limit_and_the_scale_of_three_records(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d6_d220, hkpbuildjacobianfromatoms_manifold::build_linear_bilateral_input(Ptr, Ptr, u32, Ptr, u32)),
        entry!(0x00d6_d280, hkpbuildjacobianfromatoms_manifold::build_linear_limit_input(Ptr, Ptr, u32, Ptr, u32)),
        entry!(0x00d6_d2e0, hkpbuildjacobianfromatoms_sweep::the_angular_limit_record_wraps_the_angle_into_the_limit(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d6_d450, hkpbuildjacobianfromatoms_sweep::the_summed_axis_record_normalises_the_sum_or_keeps_the_second_axis(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d6_d5d0, hkpbuildjacobianfromatoms_sweep::the_two_axis_record_scales_the_angle_and_signs_the_axis(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d6_d720, hkpbuildjacobianfromatoms_sweep::the_limit_variant_lowers_the_bound_by_the_angle_overshoot(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d6_d990, hkpbuildjacobianfromatoms_sweep::friction_calls_the_builder_for_a_nonzero_value_and_otherwise_writes_a_record(Ptr, Ptr, Ptr, u32)),
        entry!(0x00d6_da00, hkpbuildjacobianfromatoms_sweep::build_jacobian_from_ang_motor_atom(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d6_dd60, hkpbuildjacobianfromatoms_sweep::build_jacobian_from_ragdoll_motor_atom(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d6_e280, hkpbuildjacobianfromatoms_sweep::the_friction_atom_passes_a_block_or_appends_the_placeholder(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d6_e300, hkpbuildjacobianfromatoms_sweep::the_length_record_holds_the_directions_arms_and_the_stretch(Ptr, Ptr, Ptr)),
        entry!(0x00d6_e6b0, hkpbuildjacobianfromatoms_spatial::the_length_record_of_three_blocks_matches_the_one_block_form(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d6_ea30, hkpbuildjacobianfromatoms_spatial::both_header_records_hold_the_ids_the_value_and_the_flag(Ptr, Ptr, f32, u8)),
        entry!(0x00d6_ea70, hkpbuildjacobianfromatoms_sweep::the_lowering_modifier_scales_the_info_copy_and_caps_the_node_entries(Ptr, Ptr, Ptr)),
        entry!(0x00d6_ecb0, hkpbuildjacobianfromatoms_sweep::the_scaling_modifier_wraps_the_jacobian_between_two_vector_records(Ptr, Ptr, Ptr)),
        entry!(0x00d6_edf0, hkpbuildjacobianfromatoms_sweep::build_jacobian_from_center_of_mass_changer_modifier(Ptr, Ptr, Ptr)),
        entry!(0x00d6_f0c0, hkpbuildjacobianfromatoms_sweep::build_jacobian_from_moving_surface_modifier(Ptr, Ptr, Ptr)),
        entry!(0x00d6_f2b0, hkpbuildjacobianfromatoms_sweep::both_header_records_hold_the_ids_the_value_and_the_flag(Ptr, Ptr, f32, u8)),
        entry!(0x00d6_f300, hkpbuildjacobianfromatoms_sweep::build_jacobian_from_lin_motor_atom(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d6_f460, hkpbuildjacobianfromatoms_link::hk_solver_build_jacobian_from_atoms_not_contact(Ptr, u32, Ptr, Ptr)),
        entry!(0x00e1_0760, hkpbroadphaseborder_group::quick_sort_recursive_entities(u32, i32, i32, u32)),
]
}
