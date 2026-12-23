//! Packfiles, agent tracks and constraint rows in FalloutNV.exe 1.4.0.525.
use self::forwarded_words_streaming::print_formatted_arguments;
use engine_core::prelude::*;
pub mod forwarded_words_streaming;
pub mod hkp1dbilateralconstraintbuildjacobian_collection;
pub mod hkp1dbilateralconstraintbuildjacobian_dispatch;
pub mod hkp1dbilateralconstraintbuildjacobian_group;
pub mod hkp1dbilateralconstraintbuildjacobian_object;
pub mod hkp1dbilateralconstraintbuildjacobian_state;
pub mod hkpaabbphantom_sdk;
pub mod hkpaabbphantom_service;
pub mod hkpackfiledata_dispatch;
pub mod hkpackfiledata_sdk;
pub mod hkpackfiledata_service;
pub mod hkpackfilewriter_agent;
pub mod hkpackfilewriter_dispatch;
pub mod hkpackfilewriter_link;
pub mod hkpackfilewriter_state;
pub mod hkpagent1nmachine_agent_tracks;
pub mod hkpagent1nmachine_contact;
pub mod hkpagent1nmachine_link;
pub mod hkpagent1nmachineprocess_agent_tracks;
pub mod hkpagent1nmachineprocess_dispatch;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        (0x00cc_0410, print_formatted_arguments as AbiFn),
        entry!(0x00cf_24d0, hkpaabbphantom_sdk::hkp_aabb_phantom_is_overlapping_collidable_added(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00cf_26b0, hkpaabbphantom_sdk::hkp_aabb_phantom_cast_ray(Ptr, Ptr, Ptr)),
        entry!(0x00cf_2880, hkpaabbphantom_sdk::hkp_aabb_phantom_linear_cast(Ptr, u32, Ptr, u32, u32)),
        entry!(0x00cf_2a60, hkpaabbphantom_sdk::hkp_aabb_phantom_remove_overlapping_collidable(Ptr, u32)),
        entry!(0x00cf_2d50, hkpaabbphantom_service::hkp_aabb_phantom_clone(Ptr) -> Ptr),
        entry!(0x00da_3510, hkpagent1nmachine_contact::hk_agent1n_machine_invalidate_tim(Ptr, Ptr)),
        entry!(0x00da_35f0, hkpagent1nmachine_contact::hk_agent1n_machine_warp_time(Ptr, f32, f32, Ptr)),
        entry!(0x00da_37d0, hkpagent1nmachine_link::contact_comparison_returns_two_for_a_conflict(Ptr, Ptr, f32, Ptr, f32) -> u32),
        entry!(0x00da_3930, hkpagent1nmachine_agent_tracks::hk_agent1n_machine_weld(Ptr, Ptr, Ptr)),
        entry!(0x00da_3f90, hkpagent1nmachine_contact::destroys_the_agent_when_the_flag_is_clear(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00da_40e0, hkpagent1nmachine_contact::destroys_the_agent_when_the_flag_is_clear_ov2(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00da_42b0, hkpagent1nmachine_contact::hk_agent1n_machine_destroy(Ptr, Ptr, u32, u32)),
        entry!(0x00da_4430, hkpagent1nmachine_contact::makes_a_track_with_one_end_sector(Ptr)),
        entry!(0x00da_44d0, hkpagent1nmachine_contact::hk_agent1n_machine_visit_all_agents(Ptr, Ptr, u32)),
        entry!(0x00da_4920, hkpagent1nmachineprocess_dispatch::hk_agent1n_machine_flip_input(Ptr, Ptr)),
        entry!(0x00da_49b0, hkpagent1nmachineprocess_dispatch::hk_agent1n_machine_init_input_at_time(Ptr, Ptr, Ptr)),
        entry!(0x00da_4aa0, hkpagent1nmachineprocess_agent_tracks::hk_agent1n_machine_process(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00da_5b80, hkpagent1nmachineprocess_agent_tracks::hk_agent_nm_machine_process(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00db_d9f0, hkpackfilewriter_dispatch::get_exact_class(u32, u32, u32) -> u32),
        entry!(0x00db_da50, hkpackfilewriter_state::hkp_packfile_writer_set_contents(Ptr, u32, u32, u32)),
        entry!(0x00db_db70, hkpackfilewriter_agent::hkp_packfile_writer_not_duplicate_meta_data(Ptr, u32, u32) -> u32),
        entry!(0x00db_dd40, hkpackfilewriter_agent::hkp_packfile_writer_section_tag_to_index(Ptr, u32) -> u32),
        entry!(0x00db_ddc0, hkpackfilewriter_link::hkp_packfile_writer_find_section_for(Ptr, u32, u32, u32) -> u32),
        entry!(0x00db_de40, hkpackfilewriter_agent::hkp_packfile_writer_add_pending_write(Ptr, u32, u32, u32, u32, u32)),
        entry!(0x00db_df60, hkpackfilewriter_dispatch::destruct_tears_down_every_member_in_order(Ptr)),
        entry!(0x00db_e150, hkpackfilewriter_agent::hkp_packfile_writer_add_object(Ptr, u32, u32, u32, u32, u32)),
        entry!(0x00db_e680, hkpackfilewriter_link::hkp_packfile_writer_set_contents_with_registry(Ptr, u32, u32, u32, u32)),
        entry!(0x00dc_edd0, hkp1dbilateralconstraintbuildjacobian_state::hk_add_velocity_build_jacobian(u32, u32, u32)),
        entry!(0x00dc_ee10, hkp1dbilateralconstraintbuildjacobian_state::hk_set_center_of_mass_build_jacobian(u32, u32, u32)),
        entry!(0x00dc_ee80, hkp1dbilateralconstraintbuildjacobian_dispatch::the_one_row_angular_record_negates_the_axis_for_the_second_body(u32, u32, u32)),
        entry!(0x00dc_efb0, hkp1dbilateralconstraintbuildjacobian_object::hk1d_angular_friction_build_jacobian(u32, u32, u32)),
        entry!(0x00dc_f100, hkp1dbilateralconstraintbuildjacobian_group::hk1d_linear_friction_build_jacobian(u32, u32, u32)),
        entry!(0x00dc_f280, hkp1dbilateralconstraintbuildjacobian_dispatch::hk1d_linear_bilateral_constraint_build_jacobian(u32, u32, u32)),
        entry!(0x00dc_f460, hkp1dbilateralconstraintbuildjacobian_state::scaled_records_agree_and_differ_in_the_header_and_cursor(u32, u32, u32, f32)),
        entry!(0x00dc_f5b0, hkp1dbilateralconstraintbuildjacobian_state::scaled_records_agree_and_differ_in_the_header_and_cursor_ov2(u32, u32, u32, f32)),
        entry!(0x00dc_f720, hkp1dbilateralconstraintbuildjacobian_state::scaled_records_agree_and_differ_in_the_header_and_cursor_ov3(u32, u32, u32, f32)),
        entry!(0x00dc_f880, hkp1dbilateralconstraintbuildjacobian_state::hk1d_linear_bilateral_constraint_user_tau_build_jacobian(u32, u32, u32)),
        entry!(0x00dc_fa30, hkp1dbilateralconstraintbuildjacobian_state::hk1d_linear_limit_build_jacobian(u32, u32, u32)),
        entry!(0x00dc_fc00, hkp1dbilateralconstraintbuildjacobian_collection::hk_stabilized_ball_socket_constraint_build_jacobian_no_schema(u32, u32, f32, u32, u32)),
        entry!(0x00e0_5250, hkpackfiledata_sdk::hkp_packfile_data_calc_content_statistics(Ptr, u32, u32)),
        entry!(0x00e0_5370, hkpackfiledata_dispatch::hkp_packfile_data_call_destructors(Ptr)),
        entry!(0x00e0_5410, hkpackfiledata_sdk::hkp_packfile_data_get_imports_exports(Ptr, Ptr, Ptr)),
        entry!(0x00e0_5700, hkpackfiledata_sdk::hkp_packfile_data_construct(Ptr) -> Ptr),
        entry!(0x00e0_57c0, hkpackfiledata_service::hkp_packfile_data_destruct(Ptr)),
        entry!(0x00e0_5950, hkpackfiledata_dispatch::finds_the_first_used_entry(Ptr) -> i32),
    ]
}
