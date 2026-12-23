//! Havok pair sorting helpers in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod forwarded_words_streaming;
use forwarded_words_streaming::forward_inner_arguments;
pub mod support_92_adds_the_scaled_square_lengths_link;
pub mod support_92_answers_the_slot_count_when_the_value_is_not_there_sdk;
pub mod support_92_asks_the_inner_object_for_a_length_group;
pub mod support_92_builds_the_height_field_constants_query;
pub mod support_92_builds_the_records_and_calls_utility;
pub mod support_92_closest_line_points_plane_intersections;
pub mod support_92_constructor_makes_every_node_a_root_collection;
pub mod support_92_copies_the_float_through_the_x87_stack_sdk;
pub mod support_92_copies_the_source_and_fills_the_array_with_ones_object;
pub mod support_92_dispatch_integration_job_job_queue;
pub mod support_92_entries_are_sorted_by_key_then_by_length_group;
pub mod support_92_fills_the_array_with_ones_and_clears_the_flag_group;
pub mod support_92_fills_the_table_for_both_signs_of_the_angle_link;
pub mod support_92_grows_and_frees_a_deep_stack_link;
pub mod support_92_is_the_depth_of_the_hierarchy_dispatch;
pub mod support_92_is_true_for_an_empty_array_and_quiet_motions_geometry;
pub mod support_92_is_zero_inside_and_the_squared_distance_outside_sdk;
pub mod support_92_keeps_the_constructed_object_when_the_holder_word_is_set_vector;
pub mod support_92_registers_the_three_groups_sdk;
pub mod support_92_run_callback;
pub mod support_92_sorts_the_pairs_by_both_words_link;
pub mod support_92_sorts_the_pairs_by_unsigned_first_word_link;
pub mod support_92_subtracts_the_products_and_the_torques_sdk;
pub mod support_92_transposes_and_takes_reciprocals_of_the_differences_vector;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00d0_1e50,support_92_dispatch_integration_job_job_queue::dispatch_integration_job(u32, Ptr) -> u32),
entry!(0x00d1_0890,support_92_fills_the_table_for_both_signs_of_the_angle_link::fills_the_table_for_both_signs_of_the_angle(f32, f32)),
entry!(0x00d1_b1d0,support_92_sorts_the_pairs_by_unsigned_first_word_link::sorts_the_pairs_by_unsigned_first_word(Ptr, i32, i32, u32)),
entry!(0x00d1_b290,support_92_sorts_the_pairs_by_unsigned_first_word_link::grows_a_full_array(u32, u32, u32, u32, u32, u32, u32)),
entry!(0x00d1_b4d0,support_92_sorts_the_pairs_by_unsigned_first_word_link::gives_hits_to_the_callback_until_it_answers_nonzero(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
entry!(0x00d1_b7f0,support_92_sorts_the_pairs_by_unsigned_first_word_link::queries_with_the_trees_vectors(u32, u32, u32)),
entry!(0x00d1_b850,support_92_sorts_the_pairs_by_unsigned_first_word_link::queries_between_two_profiling_records(u32, u32, u32)),
entry!(0x00d1_b930,support_92_sorts_the_pairs_by_unsigned_first_word_link::queries_into_the_cursor(u32, u32, u32, u32) -> u32),
entry!(0x00d1_b9b0,support_92_sorts_the_pairs_by_unsigned_first_word_link::queries_through_the_callback_between_two_records(u32, u32, u32)),
entry!(0x00d1_bad0,support_92_is_zero_inside_and_the_squared_distance_outside_sdk::is_zero_inside_and_the_squared_distance_outside(u32, u32) -> f32),
entry!(0x00d1_bb50,support_92_transposes_and_takes_reciprocals_of_the_differences_vector::transposes_and_takes_reciprocals_of_the_differences(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)),
entry!(0x00d1_dbb0,support_92_grows_and_frees_a_deep_stack_link::grows_and_frees_a_deep_stack(Ptr, u32, u32)),
entry!(0x00d1_fa20,support_92_fills_the_array_with_ones_and_clears_the_flag_group::fills_the_array_with_ones_and_clears_the_flag(Ptr)),
entry!(0x00d1_fa50,support_92_copies_the_source_and_fills_the_array_with_ones_object::copies_the_source_and_fills_the_array_with_ones(Ptr, Ptr) -> Ptr),
entry!(0x00d2_1960,support_92_is_the_depth_of_the_hierarchy_dispatch::is_the_depth_of_the_hierarchy(Ptr) -> u32),
entry!(0x00d2_2160,support_92_subtracts_the_products_and_the_torques_sdk::subtracts_the_products_and_the_torques(Ptr, u32, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d2_2260,support_92_subtracts_the_products_and_the_torques_sdk::adds_the_torques_and_leaves_the_bodies(Ptr, u32, u32, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d2_31b0,support_92_closest_line_points_plane_intersections::closest_line_points(Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
entry!(0x00d2_3380,support_92_entries_are_sorted_by_key_then_by_length_group::entries_are_sorted_by_key_then_by_length(Ptr)),
entry!(0x00d2_34e0,support_92_closest_line_points_plane_intersections::project_onto_plane(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d2_3850,support_92_entries_are_sorted_by_key_then_by_length_group::two_planes_meet_in_a_line_and_the_point_is_moved_along_it(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d2_3ca0,support_92_closest_line_points_plane_intersections::intersect_three_planes(Ptr, Ptr, Ptr, Ptr, u32, Ptr, Ptr)),
entry!(0x00d2_3f50,support_92_entries_are_sorted_by_key_then_by_length_group::simplex_of_one_projects_onto_its_plane(Ptr)),
entry!(0x00d2_4360,support_92_entries_are_sorted_by_key_then_by_length_group::the_search_state_sits_at_0x30_of_the_aligned_frame(Ptr, Ptr)),
entry!(0x00d2_4670,support_92_entries_are_sorted_by_key_then_by_length_group::query(Ptr, u32, u32, f32, f32, Ptr, Ptr, Ptr)),
entry!(0x00d2_48a0,support_92_builds_the_height_field_constants_query::builds_the_height_field_constants(Ptr, Ptr, u8) -> Ptr),
entry!(0x00d2_63f0,support_92_asks_the_inner_object_for_a_length_group::asks_the_inner_object_for_a_length(Ptr, u32, u32) -> i32),
(0x00d2_7200, forward_inner_arguments as AbiFn),
entry!(0x00d2_7f70,support_92_constructor_makes_every_node_a_root_collection::constructor_makes_every_node_a_root(Ptr<HkUnionFind>, Ptr, i32)),
entry!(0x00d2_8030,support_92_constructor_makes_every_node_a_root_collection::join_merges_into_the_smaller_root_and_compresses_paths(Ptr<HkUnionFind>, i32, i32)),
entry!(0x00d2_80e0,support_92_constructor_makes_every_node_a_root_collection::flatten_points_every_node_at_its_root(Ptr<HkUnionFind>)),
entry!(0x00d2_8120,support_92_constructor_makes_every_node_a_root_collection::numbering_groups_collects_their_sizes(Ptr<HkUnionFind>, Ptr)),
entry!(0x00d2_81b0,support_92_constructor_makes_every_node_a_root_collection::moving_the_biggest_group_to_the_front_renumbers_the_nodes(Ptr<HkUnionFind>, Ptr) -> i32),
entry!(0x00d2_84f0,support_92_adds_the_scaled_square_lengths_link::adds_the_scaled_square_lengths(Ptr, f32) -> f32),
entry!(0x00d2_8560,support_92_is_true_for_an_empty_array_and_quiet_motions_geometry::is_true_for_an_empty_array_and_quiet_motions(u32, Ptr, i32, u32) -> bool),
entry!(0x00d2_daf0,support_92_builds_the_records_and_calls_utility::builds_the_records_and_calls(u32, u32, Ptr, u32, u32)),
entry!(0x00d2_dc70,support_92_registers_the_three_groups_sdk::registers_the_three_groups(Ptr)),
entry!(0x00d2_f460,support_92_copies_the_float_through_the_x87_stack_sdk::copies_the_float_through_the_x87_stack(Ptr, u32, u32, Ptr, u32, u32)),
entry!(0x00d3_6520,support_92_sorts_the_pairs_by_both_words_link::sorts_the_pairs_by_both_words(Ptr, i32, i32, u32)),
entry!(0x00d3_65d0,support_92_keeps_the_constructed_object_when_the_holder_word_is_set_vector::keeps_the_constructed_object_when_the_holder_word_is_set(Ptr, u32, u32, u32, u32) -> u32),
entry!(0x00d3_9150,support_92_run_callback::run(Ptr, u32, u32, u32)),
entry!(0x00d3_fd60,support_92_answers_the_slot_count_when_the_value_is_not_there_sdk::answers_the_slot_count_when_the_value_is_not_there(Ptr, Ptr, u32) -> u32),
entry!(0x00d3_fda0,support_92_answers_the_slot_count_when_the_value_is_not_there_sdk::stores_into_the_first_free_slot(u32, Ptr, u32) -> u32),
]
}

crate::image! {
    pub struct HkUnionFind / HkUnionFindImage: 0x8 {
        0x00 m_parents: Ptr = u32,
        0x04 m_numNodes: i32,
    }
}
