//! Box contacts, motion and constraints in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
crate::image! {
    pub struct HkArrayBase / HkArrayBaseImage: 0xC {
        0x00 m_data: Ptr = u32,
        0x04 m_size: i32,
        0x08 m_capacityAndFlags: u32,
    }
}
crate::image! {
    pub struct HkpAllCdPointCollector / HkpAllCdPointCollectorImage: 0x3A0 {
        0x0 reserved_0: [u8; 16],
        0x10 m_hits: Inline<HkArrayBase> = [u8; 12],
        0x1c reserved_1c: [u8; 900],
    }
}
pub mod hkpagentmachineutil_sdk;
pub mod hkpagentregisterutil_dispatch;
pub mod hkpagentregisterutil_service;
pub mod hkpallcdbodypaircollector_state;
pub mod hkpallcdpointcollector_object;
pub mod hkpallrayhitcollector_sdk;
pub mod hkpangulardashpotaction_sdk;
pub mod hkpballandsocketconstraintdata_query;
pub mod hkpballandsocketconstraintdata_sdk;
pub mod hkpballgun_geometry;
pub mod hkpballgun_object;
pub mod hkpballgun_service;
pub mod hkpballsocketchaindata_chain_jacobian;
pub mod hkpballsocketchaindata_dispatch;
pub mod hkpboxboxagent3_vector;
pub mod hkpboxboxagent_collection;
pub mod hkpboxboxagent_link;
pub mod hkpboxboxcollisiondetection_box_axes;
pub mod hkpboxboxcollisiondetection_box_query;
pub mod hkpboxboxcollisiondetection_box_refresh;
pub mod hkpboxboxcollisiondetection_sweep;
pub mod hkpboxboxmanifold_dispatch;
pub mod hkpboxboxmanifold_sdk;
pub mod hkpboxmotion_contact;
pub mod hkpboxmotion_vector;
pub mod scalar_havok;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c8_5520, hkpallrayhitcollector_sdk::hkp_all_ray_hit_collector_add_ray_hit(Ptr, u32, u32)),
        entry!(0x00ca_b970, hkpallcdpointcollector_object::hkp_all_cd_point_collector_add_cd_point(Ptr<HkpAllCdPointCollector>, Ptr)),
        entry!(0x00cb_7550, hkpallcdbodypaircollector_state::hkp_all_cd_body_pair_collector_add_cd_body_pair(u32, u32, u32)),
        entry!(0x00cb_fc10, hkpagentregisterutil_dispatch::first_group_clears_the_flag_around_the_registrations(u32)),
        entry!(0x00cb_fc60, hkpagentregisterutil_dispatch::second_group_sets_the_flag_around_two_registrations(u32)),
        entry!(0x00cb_fcb0, hkpagentregisterutil_dispatch::third_group_passes_the_two_extra_words_to_the_second_registration(u32)),
        entry!(0x00cb_fd20, hkpagentregisterutil_service::hkp_agent_register_util_register_all_agents(u32)),
        entry!(0x00d1_e6f0, hkpboxmotion_vector::hkp_box_motion_get_inertia_local(Ptr, Ptr)),
        entry!(0x00d1_e7b0, hkpboxmotion_vector::hkp_box_motion_get_inertia_inv_local(Ptr, Ptr)),
        entry!(0x00d1_e850, hkpboxmotion_vector::hkp_box_motion_get_inertia_inv_world(Ptr, Ptr)),
        entry!(0x00d1_e8c0, hkpboxmotion_vector::hkp_box_motion_get_inertia_world(Ptr, Ptr)),
        entry!(0x00d1_e970, hkpboxmotion_vector::hkp_box_motion_apply_force_ov2(Ptr, f32, Ptr, Ptr)),
        entry!(0x00d1_e9b0, hkpboxmotion_vector::hkp_box_motion_apply_torque(Ptr, f32, Ptr)),
        entry!(0x00d1_eba0, hkpboxmotion_contact::hkp_box_motion_get_projected_point_velocity(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00d3_fe90, hkpboxboxagent3_vector::hk_box_box_agent3_process(Ptr, Ptr, Ptr, u32, Ptr) -> Ptr),
        entry!(0x00d4_01d0, hkpboxboxagent_collection::builds_the_agent_when_both_scaled_radii_exceed_the_tolerance(u32, u32, u32, u32) -> u32),
        entry!(0x00d4_0280, hkpboxboxagent_link::hkp_box_box_agent_process_collision(Ptr, u32, u32, u32, u32)),
        entry!(0x00d4_0470, hkpboxboxagent_link::hkp_box_box_agent_static_get_closest_points(u32, u32, u32, u32)),
        entry!(0x00d4_06c0, hkpboxboxagent_link::hkp_box_box_agent_static_get_penetrations(u32, u32, u32, u32)),
        entry!(0x00d4_dcb0, hkpangulardashpotaction_sdk::hkp_angular_dashpot_action_apply_action(Ptr, u32)),
        entry!(0x00d5_3d30, hkpballsocketchaindata_dispatch::push_pair_copies_both_vectors_after_the_last_element(Ptr, Ptr, Ptr)),
        entry!(0x00d5_3df0, hkpballsocketchaindata_dispatch::loaded_constructor_runs_the_atom_init_twice_only_with_the_flag(Ptr, u32) -> Ptr),
        entry!(0x00d5_3e80, hkpballsocketchaindata_chain_jacobian::hkp_ball_socket_chain_data_build_jacobian(Ptr, Ptr, Ptr)),
        entry!(0x00d5_41f0, scalar_havok::hkp_ball_and_socket_constraint_data_set_body_to_notify(Ptr, u32)),
        entry!(0x00d5_4230, hkpballandsocketconstraintdata_query::hkp_ball_and_socket_constraint_data_get_runtime_info(Ptr, u8, Ptr)),
        entry!(0x00d5_4290, hkpballandsocketconstraintdata_sdk::hkp_ball_and_socket_constraint_data_construct(Ptr) -> Ptr),
        entry!(0x00d9_7130, hkpagentmachineutil_sdk::hkp_agent_machine_util_calc_nn_statistics(u32, u32, u32)),
        entry!(0x00d9_7250, hkpagentmachineutil_sdk::hkp_agent_machine_util_calc_1n_statistics(u32, u32, u32)),
        entry!(0x00d9_7360, hkpagentmachineutil_sdk::hkp_agent_machine_util_calc_nn_statistics_contact_mgrs_only(u32, u32)),
        entry!(0x00db_0900, hkpboxboxmanifold_sdk::hkp_box_box_manifold_remove_point(Ptr, u32)),
        entry!(0x00db_09b0, hkpboxboxmanifold_dispatch::hkp_box_box_manifold_find_in_manifold(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00db_0b00, hkpboxboxcollisiondetection_box_query::check_completeness(Ptr, u32, u32)),
        entry!(0x00db_0ec0, hkpboxboxcollisiondetection_box_axes::check_intersection(Ptr, Ptr) -> u32),
        entry!(0x00db_15a0, hkpboxboxcollisiondetection_box_axes::is_valid_edge_edge(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00db_1990, hkpboxboxcollisiondetection_box_axes::add_additional_edge_helper(Ptr, Ptr, Ptr, f32)),
        entry!(0x00db_1d90, hkpboxboxcollisiondetection_sweep::runs_the_helper_for_the_four_side_combinations(Ptr, Ptr, u32, u32, u32, u32, Ptr, Ptr, f32)),
        entry!(0x00db_1ed0, hkpboxboxcollisiondetection_box_axes::find_closest_point(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00db_2750, hkpboxboxcollisiondetection_box_axes::calculate_closest_point(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00db_2960, hkpboxboxcollisiondetection_box_refresh::calc_manifold(Ptr, Ptr)),
        entry!(0x00e4_6ea0, hkpballgun_object::hkp_ball_gun_reset(Ptr, u32)),
        entry!(0x00e4_7020, hkpballgun_service::hkp_ball_gun_destruct(Ptr)),
        entry!(0x00e4_70d0, hkpballgun_geometry::hkp_ball_gun_fire_gun(Ptr, u32, Ptr)),
]
}
