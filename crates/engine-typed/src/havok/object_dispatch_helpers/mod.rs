//! Havok object dispatch helpers in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod support_98_a_lane_is_all_ones_only_when_the_product_is_negative_vector;
pub mod support_98_a_leading_sign_and_point_are_a_number_service;
pub mod support_98_a_record_of_two_vectors_is_appended_and_its_first_word_tagged_sdk;
pub mod support_98_a_second_list_query_meets_the_first_lists_groups_geometry;
pub mod support_98_a_segment_entry_that_passes_writes_its_output_record_dispatch;
pub mod support_98_box_corners_become_sortable_integers_sdk;
pub mod support_98_closest_segment_points_vertex_match;
pub mod support_98_drop_index_callback;
pub mod support_98_each_output_takes_the_new_value_only_in_the_masked_lanes_vector;
pub mod support_98_every_object_with_a_word_is_told_its_value_object;
pub mod support_98_lists_the_indices_whose_bits_are_set_traversal;
pub mod support_98_mode_six_frees_the_welding_array_sdk;
pub mod support_98_read_boolean_callback;
pub mod support_98_run_group_36_callback;
pub mod support_98_runs_the_callee_unless_the_object_is_null_group;
pub mod support_98_the_constructor_initializes_both_sub_records_and_sets_the_defaults_sdk;
pub mod support_98_the_constructors_and_the_destructor_keep_the_reader_referenced_dispatch;
pub mod support_98_the_destructor_chain_ends_with_the_mesh_vtables_dispatch;
pub mod support_98_the_first_entry_is_written_with_its_vertices_in_the_tables_geometry;
pub mod support_98_the_next_good_triangle_skips_degenerate_ones_and_changes_subpart_agent;
pub mod support_98_the_size_uses_the_object_count_and_the_fixed_capacity_flag_sdk;
pub mod support_98_the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored_vector;
pub mod support_98_triangle_from_first_vertex_utility;
pub mod support_98_two_blocks_carry_the_coupling_into_the_second_vector;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00da_6eb0,support_98_lists_the_indices_whose_bits_are_set_traversal::lists_the_indices_whose_bits_are_set(Ptr, u32, u32, u32, u32) -> u32),
entry!(0x00da_cf10,support_98_triangle_from_first_vertex_utility::triangle_from_first_vertex(u32, u32, u32) -> u32),
entry!(0x00da_d110,support_98_triangle_from_first_vertex_utility::triangle_from_fourth_vertex(u32, u32, u32) -> u32),
entry!(0x00da_d340,support_98_closest_segment_points_vertex_match::closest_segment_points(u32, u32, u32) -> u32),
entry!(0x00da_d4d0,support_98_closest_segment_points_vertex_match::match_vertex_key(u32, u32) -> bool),
entry!(0x00da_e3a0,support_98_a_segment_entry_that_passes_writes_its_output_record_dispatch::a_segment_entry_that_passes_writes_its_output_record(u32, u32, u32, u32, u32)),
entry!(0x00da_ee00,support_98_drop_index_callback::drop_index(u32) -> u32),
entry!(0x00da_f1e0,support_98_the_first_entry_is_written_with_its_vertices_in_the_tables_geometry::the_first_entry_is_written_with_its_vertices_in_the_tables(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
entry!(0x00db_00f0,support_98_a_second_list_query_meets_the_first_lists_groups_geometry::a_second_list_query_meets_the_first_lists_groups(u32, i32, u32, i32, u32, i32, u32) -> i32),
entry!(0x00db_06c0,support_98_box_corners_become_sortable_integers_sdk::records_are_sorted_by_their_first_word_through_temporary_blocks(u32, u32)),
entry!(0x00db_47a0,support_98_the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored_vector::the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored(u32, u32, u32, u32, u32, u32, u32)),
entry!(0x00db_48a0,support_98_the_sum_adds_the_two_scaled_lengths_and_the_dot_is_stored_vector::the_triple_product_of_the_two_offsets_is_weighted_and_summed(u32, u32, u32, u32, u32, u32, f32) -> f32),
entry!(0x00db_78a0,support_98_every_object_with_a_word_is_told_its_value_object::every_object_with_a_word_is_told_its_value(u32, u32, u32)),
entry!(0x00dc_c1b0,support_98_the_constructors_and_the_destructor_keep_the_reader_referenced_dispatch::leading_white_space_is_skipped_up_to_the_first_other_byte(u32)),
entry!(0x00dc_c3b0,support_98_a_leading_sign_and_point_are_a_number_service::a_leading_sign_and_point_are_a_number(u32) -> f32),
entry!(0x00dc_c4a0,support_98_read_boolean_callback::read_boolean(u32, u32) -> u32),
entry!(0x00dc_c600,support_98_read_boolean_callback::read_until(u32, u32, i32, u32) -> i32),
entry!(0x00dc_cb70,support_98_runs_the_callee_unless_the_object_is_null_group::a_welding_value_is_stored_at_the_triangles_slot(u32, u32, u32)),
entry!(0x00dc_cbc0,support_98_runs_the_callee_unless_the_object_is_null_group::the_first_triangle_is_checked_only_when_there_are_subparts(u32) -> u32),
entry!(0x00dc_cc30,support_98_the_next_good_triangle_skips_degenerate_ones_and_changes_subpart_agent::the_next_good_triangle_skips_degenerate_ones_and_changes_subpart(u32, u32) -> u32),
entry!(0x00dc_cd00,support_98_runs_the_callee_unless_the_object_is_null_group::a_table_word_is_answered_through_the_interface(u32, u32) -> u32),
entry!(0x00dc_cd50,support_98_runs_the_callee_unless_the_object_is_null_group::a_vertex_is_scaled_transformed_and_merged_into_the_bounds(u32, u32, u32, u32)),
entry!(0x00dc_cdd0,support_98_runs_the_callee_unless_the_object_is_null_group::the_bounding_box_covers_every_triangle_and_the_margin(u32, u32, f32, u32)),
entry!(0x00dc_cf60,support_98_runs_the_callee_unless_the_object_is_null_group::the_child_shape_answers_the_buffer(u32, u32, u32) -> u32),
entry!(0x00dc_d1b0,support_98_mode_six_frees_the_welding_array_sdk::mode_six_frees_the_welding_array(u32, u32)),
entry!(0x00dc_d270,support_98_mode_six_frees_the_welding_array_sdk::a_subpart_is_appended_with_room_made_when_full(u32, u32)),
entry!(0x00dc_d380,support_98_the_destructor_chain_ends_with_the_mesh_vtables_dispatch::the_destructor_chain_ends_with_the_mesh_vtables(u32, u32) -> u32),
entry!(0x00dc_d410,support_98_mode_six_frees_the_welding_array_sdk::a_material_is_read_as_a_byte_or_a_halfword(u32, u32) -> u32),
entry!(0x00dc_ed90,support_98_a_record_of_two_vectors_is_appended_and_its_first_word_tagged_sdk::a_record_of_two_vectors_is_appended_and_its_first_word_tagged(u32, u32, u32)),
entry!(0x00dc_fec0,support_98_run_group_36_callback::run(u32, u32, u32, u32, u32, u32)),
entry!(0x00dd_0ff0,support_98_two_blocks_carry_the_coupling_into_the_second_vector::two_blocks_carry_the_coupling_into_the_second(u32, u32, i32, f32, u32, u32)),
entry!(0x00dd_1180,support_98_two_blocks_carry_the_coupling_into_the_second_vector::a_record_is_built_with_its_header_copied_words_and_first_block(u32, f32, f32, f32, u32, u32, u32, u32, u32)),
entry!(0x00dd_3020,support_98_each_output_takes_the_new_value_only_in_the_masked_lanes_vector::each_output_takes_the_new_value_only_in_the_masked_lanes(u32, u32, u32, u32, u32, u32, u32, u32)),
entry!(0x00dd_31b0,support_98_a_lane_is_all_ones_only_when_the_product_is_negative_vector::a_lane_is_all_ones_only_when_the_product_is_negative(u32, u32, u32)),
entry!(0x00dd_4b80,support_98_the_size_uses_the_object_count_and_the_fixed_capacity_flag_sdk::the_size_uses_the_object_count_and_the_fixed_capacity_flag(u32, u32) -> i32),
entry!(0x00dd_4bf0,support_98_the_constructor_initializes_both_sub_records_and_sets_the_defaults_sdk::the_constructor_initializes_both_sub_records_and_sets_the_defaults(u32, u32) -> u32),
]
}
