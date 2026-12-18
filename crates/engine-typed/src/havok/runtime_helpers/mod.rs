//! Havok runtime helpers functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod class_name_dispatch_sdk;
pub mod foot_placement;
pub mod scalar;
pub mod support_90_a_count_of_zero_changes_nothing_link;
pub mod support_90_a_count_of_zero_moves_nothing_object;
pub mod support_90_a_missing_modifier_is_made_and_filled_on_either_side_2_forward;
pub mod support_90_an_existing_modifier_is_updated_in_place_scene;
pub mod support_90_calc_size_for_spu_fills_the_entries_vector;
pub mod support_90_cast_ray_with_collector_builds_the_body_record_state;
pub mod support_90_constructor_writes_every_default_and_nothing_else_sdk;
pub mod support_90_constructor_writes_the_final_tables_and_numbers_dispatch;
pub mod support_90_copying_the_words_recounts_the_clear_bits_sdk;
pub mod support_90_initialiser_writes_the_defaults_sdk;
pub mod support_90_line_triangle_intersection_contact;
pub mod support_90_listeners_are_notified_inside_the_section_1_forward;
pub mod support_90_masks_the_first_vector_and_copies_the_second_sdk;
pub mod support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word_object;
pub mod support_90_min_returns_a_only_when_b_is_greater_sdk;
pub mod support_90_multiplies_two_quaternions_link;
pub mod support_90_own_records_are_copied_where_flagged_object;
pub mod support_90_quaternion_identity_and_half_turn_link;
pub mod support_90_report_map_error_job_results;
pub mod support_90_right_angle_triangle_factors_contact;
pub mod support_90_run_callback;
pub mod support_90_scales_the_named_vectors_of_both_record_arrays_vector;
pub mod support_90_sets_every_word_to_one_and_flags_the_object_sdk;
pub mod support_90_single_cast_places_the_position_dispatch;
pub mod support_90_small_magnitudes_call_the_library_and_large_ones_clamp_object;
pub mod support_90_the_one_vector_function_handles_new_and_existing_modifiers_query;
pub mod support_90_the_record_takes_the_vector_the_unit_float_and_a_zero_vector_sdk;
pub mod support_90_weights_numeric;
pub mod support_90_without_the_lock_the_objects_are_released_directly_traversal;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c9_0740,support_90_without_the_lock_the_objects_are_released_directly_traversal::without_the_lock_the_objects_are_released_directly(Ptr, i32, u32)),
entry!(0x00c9_0b80,support_90_constructor_writes_every_default_and_nothing_else_sdk::constructor_writes_every_default_and_nothing_else(Ptr) -> Ptr),
entry!(0x00c9_83e0,support_90_listeners_are_notified_inside_the_section_1_forward::listeners_are_notified_inside_the_section_1(Ptr, u32, u32, u32, u32, u32)),
entry!(0x00c9_8440,support_90_listeners_are_notified_inside_the_section_1_forward::listeners_are_notified_inside_the_section_2(Ptr, u32, u32, u32, u32, u32)),
entry!(0x00c9_e120,support_90_min_returns_a_only_when_b_is_greater_sdk::aabb_of_a_transformed_box_spreads_around_the_translation(Ptr, Ptr, f32, Ptr)),
entry!(0x00cb_1750,support_90_report_map_error_job_results::report_map_error(u32)),
entry!(0x00cb_2050,support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word_object::matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word(Ptr, Ptr)),
entry!(0x00cb_20b0,support_90_matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word_object::matrix_copy_in_the_other_direction_is_the_same_copy(Ptr, Ptr)),
entry!(0x00cc_0820,class_name_dispatch_sdk::dispatch_class_name(Ptr)),
entry!(0x00cd_7160,support_90_right_angle_triangle_factors_contact::right_angle_triangle_factors(Ptr, Ptr)),
entry!(0x00cd_72a0,support_90_right_angle_triangle_factors_contact::edge_lengths_and_normal_length_are_inverted(Ptr, Ptr)),
entry!(0x00cd_73e0,support_90_right_angle_triangle_factors_contact::frame_matrix_and_normal_follow_the_formulas(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00cd_7530,support_90_weights_numeric::weights(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00cd_8a50,support_90_single_cast_places_the_position_dispatch::single_cast_places_the_position(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool),
entry!(0x00cd_8d90,foot_placement::place(Ptr, Ptr, Ptr, Ptr) ),
entry!(0x00cd_9d10,support_90_quaternion_identity_and_half_turn_link::quaternion_identity_and_half_turn(Ptr, Ptr, Ptr)),
entry!(0x00cd_9fe0,support_90_sets_every_word_to_one_and_flags_the_object_sdk::sets_every_word_to_one_and_flags_the_object(Ptr) -> u32),
entry!(0x00cd_d2d0,support_90_own_records_are_copied_where_flagged_object::own_records_are_copied_where_flagged(Ptr, Ptr)),
entry!(0x00cd_d320,support_90_own_records_are_copied_where_flagged_object::explicit_source_records_are_copied_where_flagged(Ptr, Ptr, Ptr)),
entry!(0x00cd_f850,support_90_an_existing_modifier_is_updated_in_place_scene::an_existing_modifier_is_updated_in_place(u32, u32, u32, u32, Ptr, Ptr)),
entry!(0x00cd_f960,support_90_the_one_vector_function_handles_new_and_existing_modifiers_query::the_one_vector_function_handles_new_and_existing_modifiers(u32, u32, u32, Ptr)),
entry!(0x00cd_fac0,support_90_a_missing_modifier_is_made_and_filled_on_either_side_2_forward::a_missing_modifier_is_made_and_filled_on_either_side_2(u32, u32, u32, u32, Ptr, Ptr)),
entry!(0x00ce_0c40,support_90_small_magnitudes_call_the_library_and_large_ones_clamp_object::small_magnitudes_call_the_library_and_large_ones_clamp(f32) -> f32),
entry!(0x00ce_0ca0,support_90_multiplies_two_quaternions_link::multiplies_two_quaternions(u32, u32)),
entry!(0x00ce_1560,support_90_a_count_of_zero_moves_nothing_object::a_count_of_zero_moves_nothing(Ptr, Ptr)),
entry!(0x00ce_4e20,support_90_a_count_of_zero_changes_nothing_link::a_count_of_zero_changes_nothing(Ptr, Ptr, u32)),
entry!(0x00ce_5370,support_90_initialiser_writes_the_defaults_sdk::destructor_frees_owned_arrays_and_releases_the_pointers(Ptr)),
entry!(0x00ce_54c0,support_90_scales_the_named_vectors_of_both_record_arrays_vector::scales_the_named_vectors_of_both_record_arrays(Ptr, f32)),
entry!(0x00ce_5560,support_90_scales_the_named_vectors_of_both_record_arrays_vector::bounds_are_folded_lane_by_lane(Ptr, i32, Ptr, Ptr)),
entry!(0x00ce_b6f0,support_90_line_triangle_intersection_contact::line_triangle_intersection(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u8)),
entry!(0x00cf_2180,support_90_run_callback::run(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00cf_2280,support_90_masks_the_first_vector_and_copies_the_second_sdk::masks_the_first_vector_and_copies_the_second(Ptr, Ptr, Ptr)),
entry!(0x00cf_2410,support_90_the_record_takes_the_vector_the_unit_float_and_a_zero_vector_sdk::the_record_takes_the_vector_the_unit_float_and_a_zero_vector(Ptr, Ptr, Ptr)),
entry!(0x00cf_4f00,scalar::clear_collision_bit(Ptr, u32)),
entry!(0x00cf_4f30,scalar::set_collision_bit(Ptr, u32)),
entry!(0x00cf_4f70,support_90_copying_the_words_recounts_the_clear_bits_sdk::copying_the_words_recounts_the_clear_bits(Ptr, Ptr)),
entry!(0x00cf_5080,scalar::read_key_second(Ptr, u32) -> u32),
entry!(0x00cf_50a0,scalar::store_indexed_word(Ptr, u32, u32)),
entry!(0x00cf_50c0,support_90_calc_size_for_spu_fills_the_entries_vector::calc_size_for_spu_fills_the_entries(Ptr, Ptr, u32) -> i32),
entry!(0x00cf_5140,support_90_calc_size_for_spu_fills_the_entries_vector::cast_ray_reports_the_last_child_that_hits(Ptr, Ptr, Ptr, Ptr) -> Ptr),
entry!(0x00cf_52c0,support_90_cast_ray_with_collector_builds_the_body_record_state::cast_ray_with_collector_builds_the_body_record(Ptr, Ptr, Ptr, u32)),
entry!(0x00cf_5750,support_90_constructor_writes_the_final_tables_and_numbers_dispatch::destructor_releases_children_and_frees_the_array(Ptr)),
entry!(0x00cf_5840,support_90_constructor_writes_the_final_tables_and_numbers_dispatch::next_set_bit_walks_up_to_the_count(Ptr, i32) -> i32),
]
}
