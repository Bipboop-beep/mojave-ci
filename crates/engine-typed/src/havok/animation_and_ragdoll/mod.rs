//! Havok animation and ragdoll in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkaposematchingutility_group;
pub mod hkaprocessflyingcolors_geometry;
pub mod hkaragdollinstance_link;
pub mod hkaragdollinstance_sdk;
pub mod hkaragdollinstance_state;
pub mod hkaragdollinstance_vector;
pub mod hkaragdollrigidbodycontroller_link;
pub mod hkaragdollrigidbodycontroller_object;
pub mod hkaragdollrigidbodycontroller_simulation_records;
pub mod hkaragdollutils_agent;
pub mod hkaragdollutils_group;
pub mod hkarraystreamwriter_dispatch;
pub mod hkarraystreamwriter_state;
pub mod hkarrayutil_group;
pub mod hkaskeletonmapper_numeric;
pub mod hkaskeletonmapper_state;
pub mod hkaskeletonmapperutils_dispatch;
pub mod hkaskeletonmapperutils_link;
pub mod hkaskeletonmapperutils_skeleton_map;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c9_09d0,hkarrayutil_group::hk_array_util_reduce(Ptr, Ptr<HkArrayBase>, i32, Ptr, i32)),
entry!(0x00cd_b360,hkaragdollrigidbodycontroller_link::the_default_record_is_built_from_the_exe_constants(Ptr) -> Ptr),
entry!(0x00cd_b400,hkaragdollrigidbodycontroller_link::hka_ragdoll_rigid_body_controller_constructor(Ptr, Ptr) -> Ptr),
entry!(0x00cd_b6f0,hkaragdollrigidbodycontroller_simulation_records::release_ragdoll_arrays(Ptr)),
entry!(0x00cd_b7c0,hkaragdollrigidbodycontroller_object::hka_ragdoll_rigid_body_controller_drive_to_pose(Ptr, f32, Ptr, Ptr, Ptr)),
entry!(0x00ce_0d30,hkaposematchingutility_group::hka_pose_matching_utility_compute_orientation(Ptr, Ptr, Ptr)),
entry!(0x00ce_0ff0,hkaposematchingutility_group::hk_remove_twist(Ptr, Ptr)),
entry!(0x00ce_11f0,hkaposematchingutility_group::hka_pose_matching_utility_find_best_candidate_pose_index(Ptr, Ptr, Ptr) -> i32),
entry!(0x00ce_12a0,hkaposematchingutility_group::hka_pose_matching_utility_compute_reference_frame(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00ce_1420,hkaposematchingutility_group::hka_pose_matching_utility_add_candidate_pose(Ptr, Ptr, u32, f32) -> i32),
entry!(0x00ce_1680,hkaragdollinstance_vector::hka_ragdoll_instance_add_to_world(Ptr, Ptr, u8) -> u32),
entry!(0x00ce_1760,hkaragdollinstance_vector::the_pose_takes_bodies_where_there_are_and_composes_the_rest_from_the_parent(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00ce_18f0,hkaragdollinstance_state::hka_ragdoll_instance_get_pose_model_space(Ptr, Ptr, Ptr)),
entry!(0x00ce_1ad0,hkaragdollinstance_vector::placing_the_bodies_sets_their_transform_and_stops_the_ones_that_move(Ptr, Ptr, Ptr)),
entry!(0x00ce_1ca0,hkaragdollinstance_link::placing_the_bodies_between_two_poses_gives_them_the_velocities_that_lead_there(Ptr, Ptr, Ptr, Ptr, Ptr, f32)),
entry!(0x00ce_2000,hkaragdollinstance_vector::a_bone_pose_comes_from_its_body_or_from_the_parent_by_recursion(Ptr, i32, Ptr)),
entry!(0x00ce_2150,hkaragdollinstance_vector::a_bone_pose_at_a_time_asks_the_motion_for_the_transform_then(Ptr, i32, f32, Ptr)),
entry!(0x00ce_22c0,hkaragdollinstance_sdk::assigning_bodies_and_constraints_grows_the_arrays_and_takes_references(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00ce_2510,hkaragdollinstance_sdk::hka_ragdoll_instance_constructor(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00ce_2600,hkaragdollinstance_link::the_destructor_gives_up_references_and_frees_what_it_owns(Ptr)),
entry!(0x00ce_2730,hkaragdollinstance_vector::hka_ragdoll_instance_clone(Ptr, Ptr) -> Ptr),
entry!(0x00ce_2ae0,hkaskeletonmapper_numeric::hka_skeleton_mapper_check_mapping(Ptr)),
entry!(0x00ce_2ca0,hkaskeletonmapper_state::a_bone_is_placed_on_the_translation_of_the_other_with_the_scale_of_the_other(u32, Ptr, Ptr, Ptr)),
entry!(0x00ce_2d10,hkaskeletonmapper_state::without_parents_every_transform_is_put_on_the_one_of_the_same_index(Ptr, Ptr, Ptr, i32, Ptr)),
entry!(0x00ce_2f40,hkaskeletonmapper_state::the_inverse_variant_builds_the_inverses_in_the_arena_and_gives_it_back(Ptr, Ptr, Ptr, i32, Ptr)),
entry!(0x00ce_3090,hkaskeletonmapper_state::hka_skeleton_mapper_map_pose_local_space(Ptr, Ptr, Ptr, Ptr, Ptr, u8)),
entry!(0x00ce_35f0,hkaskeletonmapper_state::hka_skeleton_mapper_initialize_binding_maps(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00ce_3a00,hkaskeletonmapper_numeric::hka_skeleton_mapper_map_pose(Ptr, Ptr, Ptr, Ptr, u32)),
entry!(0x00ce_4a50,hkaskeletonmapper_state::a_chain_mapping_is_copied_except_the_dwords_at_eight(Ptr, Ptr) -> Ptr),
entry!(0x00ce_4ae0,hkaskeletonmapper_numeric::assigning_to_empty_data_takes_the_skeletons_makes_room_and_copies_everything(Ptr, Ptr) -> Ptr),
entry!(0x00ce_55d0,hkaskeletonmapperutils_skeleton_map::scale_mapping_by_bone_length(Ptr, u32, Ptr, u32, Ptr, u32, Ptr, Ptr)),
entry!(0x00ce_5a70,hkaskeletonmapperutils_dispatch::hka_skeleton_mapper_utils_compute_mapping_transform(u32, Ptr, Ptr, Ptr, f32, f32)),
entry!(0x00ce_5e60,hkaskeletonmapperutils_dispatch::sums_the_chain_up_to_the_stop_bone(Ptr, Ptr, i16, i16, Ptr, Ptr)),
entry!(0x00ce_5fe0,hkaskeletonmapperutils_link::fills_a_chain_mapping(u32, Ptr, Ptr, u32, u32, Ptr, Ptr, u32, u32, Ptr)),
entry!(0x00ce_61c0,hkaskeletonmapperutils_skeleton_map::hka_skeleton_mapper_utils_create_mapping(Ptr, Ptr, Ptr)),
entry!(0x00ce_9580,hkaskeletonmapperutils_dispatch::hka_skeleton_mapper_utils_params_params(Ptr, Ptr) -> Ptr),
entry!(0x00ce_9880,hkaragdollutils_group::an_identity_pivot_leaves_the_body_alone(Ptr, Ptr) -> u32),
entry!(0x00ce_9ba0,hkaragdollutils_agent::an_unsupported_constraint_type_is_reported_when_asked(Ptr, u8) -> bool),
entry!(0x00ce_9c40,hkaragdollutils_agent::the_pivots_sit_at_a_type_dependent_offset_of_the_data(Ptr) -> u32),
entry!(0x00ce_9cf0,hkaragdollutils_agent::the_pivots_sit_at_a_type_dependent_offset_of_the_data_ov2(Ptr) -> u32),
entry!(0x00ce_9db0,hkaragdollutils_group::pivots_above_the_threshold_are_moved_and_unsupported_constraints_counted(Ptr) -> u32),
entry!(0x00ce_9e90,hkaragdollutils_agent::aligning_a_constraint_clears_pivot_a_and_moves_pivot_b_into_the_second_bodys_space(Ptr) -> u32),
entry!(0x00ce_a030,hkaragdollutils_group::hka_ragdoll_utils_reorder_for_ragdoll(Ptr, Ptr) -> u32),
entry!(0x00ce_a810,hkaragdollutils_agent::hka_ragdoll_utils_create_ragdoll_instance_from_skeleton(Ptr, Ptr, Ptr) -> u32),
entry!(0x00ce_af60,hkaragdollutils_group::the_two_marked_groups_of_bones_each_make_an_instance(Ptr, u32, u32, u32)),
entry!(0x00ce_b2c0,hkaragdollutils_group::hka_ragdoll_utils_construct_skeleton_for_ragdoll(Ptr, Ptr) -> u32),
entry!(0x00d4_6660,hkarraystreamwriter_dispatch::memory_track_read(Ptr, u32, i32, i32)),
entry!(0x00d4_67c0,hkarraystreamwriter_dispatch::memory_track_write(Ptr, u32, i32)),
entry!(0x00d4_68c0,hkarraystreamwriter_state::array_stream_writer_clear(Ptr)),
entry!(0x00d4_69e0,hkarraystreamwriter_dispatch::memory_track_clear(Ptr)),
entry!(0x00e6_3c60,hkaprocessflyingcolors_geometry::hka_process_flying_colors(Ptr) -> u32),
]
}

crate::image! {
    pub struct HkArrayBase / HkArrayBaseImage: 0xC {
        0x00 m_data: Ptr = u32,
        0x04 m_size: i32,
        0x08 m_capacityAndFlags: u32,
    }
}
