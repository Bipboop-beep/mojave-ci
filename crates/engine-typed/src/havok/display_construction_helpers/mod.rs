//! Havok display construction helpers in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod display_constraint_drawers;
pub mod quantized_rays_havok;
pub mod support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats_scene;
pub mod support_101_a_degenerate_triangle_clears_the_word_and_answers_true_link;
pub mod support_101_a_small_divisor_is_raised_to_the_floor_first_conversion;
pub mod support_101_a_vector_is_stored_at_the_indexed_slot_vector;
pub mod support_101_a_vetted_slot_runs_the_handler_the_table_selects_scene;
pub mod support_101_check_winding_contact_queries;
pub mod support_101_run_callback;
pub mod support_101_select_limit_axis_chain_limits;
pub mod support_101_the_callback_draws_every_island_between_two_records_vector;
pub mod support_101_the_default_constructor_zeroes_the_parameters_group_244_sdk;
pub mod support_101_the_default_constructor_zeroes_the_parameters_sdk;
pub mod support_101_the_destructor_removes_the_listener_from_every_world_service;
pub mod support_101_the_drift_along_the_normal_is_a_difference_of_two_cross_products_contact;
pub mod support_101_the_first_block_marks_each_axis_with_a_unit_entry_sdk;
pub mod support_101_the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction_agent;
pub mod support_101_the_owners_pointers_move_into_the_scene_array_and_the_list_is_freed_scene;
pub mod support_101_the_pulley_constructor_stores_the_defaults_sdk;
pub mod support_101_the_record_copy_moves_seventeen_words_and_returns_this_dispatch;
pub mod support_101_the_setter_copies_the_vectors_and_the_parameters_group_49_vector;
pub mod support_101_the_setter_copies_the_vectors_and_the_parameters_vector;
pub mod support_101_the_vector_clearer_takes_the_axes_of_the_flag_byte_vector;
pub mod support_101_the_winding_check_switches_the_assertion_off_and_back_on_agent;
pub mod support_101_walk_callback;
pub mod support_101_walks_the_entries_and_accumulates_traversal;
pub mod support_101_welding_with_a_record_builds_the_array_and_gives_the_cursor_back_service;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00dd_e4c0,support_101_check_winding_contact_queries::check_winding(Ptr, u32, u32, i32, u32, Ptr) -> bool),
entry!(0x00dd_e760,support_101_welding_with_a_record_builds_the_array_and_gives_the_cursor_back_service::welding_with_a_record_builds_the_array_and_gives_the_cursor_back(u32, u32, u32, u32)),
entry!(0x00dd_e880,support_101_a_degenerate_triangle_clears_the_word_and_answers_true_link::a_degenerate_triangle_clears_the_word_and_answers_true(u32, Ptr, u32, Ptr) -> bool),
entry!(0x00dd_e930,support_101_the_winding_check_switches_the_assertion_off_and_back_on_agent::the_winding_check_switches_the_assertion_off_and_back_on(Ptr, u32, Ptr) -> Ptr),
entry!(0x00dd_ea00,support_101_the_record_copy_moves_seventeen_words_and_returns_this_dispatch::the_record_copy_moves_seventeen_words_and_returns_this(Ptr, Ptr) -> Ptr),
entry!(0x00dd_eab0,support_101_the_record_copy_moves_seventeen_words_and_returns_this_dispatch::splicing_replaces_elements_and_moves_the_tail(Ptr, u32, i32, i32, u32, i32)),
entry!(0x00dd_eb70,support_101_a_degenerate_triangle_clears_the_word_and_answers_true_link::the_quicksort_orders_records_by_their_third_float(u32, i32, i32, u32)),
entry!(0x00de_0fe0,support_101_run_callback::run(u32, u32, u32)),
entry!(0x00de_2a40,support_101_the_destructor_removes_the_listener_from_every_world_service::the_destructor_removes_the_listener_from_every_world(Ptr)),
entry!(0x00de_2fa0,support_101_the_callback_draws_every_island_between_two_records_vector::the_callback_draws_every_island_between_two_records(Ptr, u32)),
entry!(0x00de_49b0,support_101_the_setter_copies_the_vectors_and_the_parameters_vector::the_parameter_constructor_builds_the_block_and_copies_the_vectors(Ptr, Ptr, Ptr, Ptr, f32, f32, f32, u32) -> Ptr),
entry!(0x00de_4a80,support_101_the_default_constructor_zeroes_the_parameters_sdk::the_default_constructor_zeroes_the_parameters(Ptr) -> Ptr),
entry!(0x00de_53b0,support_101_the_setter_copies_the_vectors_and_the_parameters_group_49_vector::the_parameter_constructor_builds_the_block_and_copies_the_vectors(Ptr, f32, f32, u32, Ptr, Ptr) -> Ptr),
entry!(0x00de_5450,support_101_the_default_constructor_zeroes_the_parameters_group_244_sdk::the_default_constructor_zeroes_the_parameters(Ptr) -> Ptr),
entry!(0x00de_59f0,display_constraint_drawers::draw_cone_plane(Ptr, u32, u32, u32, u32)),
entry!(0x00de_5fe0,display_constraint_drawers::draw_limit_fan(Ptr, u32, u32, u32, u32)),
entry!(0x00de_6550,display_constraint_drawers::draw_row(Ptr, u32, u32, u32, u32)),
entry!(0x00de_6730,display_constraint_drawers::draw_packed_cone(Ptr, u32, u32, u32, u32)),
entry!(0x00de_6d80,display_constraint_drawers::draw_frame_limits(Ptr, u32, u32, u32, u32)),
entry!(0x00de_71d0,display_constraint_drawers::draw_axis_marks(Ptr, u32, u32, u32, u32)),
entry!(0x00de_7730,display_constraint_drawers::draw_hinge(Ptr, u32, u32, u32, u32)),
entry!(0x00de_7a70,display_constraint_drawers::draw_range(Ptr, u32, u32, u32, u32)),
entry!(0x00de_7f20,display_constraint_drawers::draw_hinge_axis(Ptr, u32, u32, u32, u32)),
entry!(0x00de_f020,support_101_the_pulley_constructor_stores_the_defaults_sdk::the_five_word_query_allows_without_a_child(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr),
entry!(0x00de_f070,support_101_the_pulley_constructor_stores_the_defaults_sdk::the_seven_word_query_forwards_to_slot_zero_of_the_child(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
entry!(0x00de_f0d0,support_101_the_pulley_constructor_stores_the_defaults_sdk::the_four_word_query_forwards_to_the_sub_object_at_0x10(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
entry!(0x00df_06a0,support_101_the_first_block_marks_each_axis_with_a_unit_entry_sdk::the_first_block_marks_each_axis_with_a_unit_entry(Ptr, u32, Ptr, Ptr)),
entry!(0x00df_07c0,support_101_the_vector_clearer_takes_the_axes_of_the_flag_byte_vector::the_vector_clearer_takes_the_axes_of_the_flag_byte(Ptr, Ptr)),
entry!(0x00df_0810,support_101_the_first_block_marks_each_axis_with_a_unit_entry_sdk::the_flag_entry_copy_picks_its_float_by_the_mode(u32, u32, Ptr, Ptr)),
entry!(0x00df_0870,support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats_scene::a_block_step_runs_the_helpers_in_order_and_clamps_six_floats(u32, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00df_0d30,support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats_scene::the_two_rows_of_every_axis_follow_the_formulas(Ptr, Ptr)),
entry!(0x00df_1060,support_101_a_block_step_runs_the_helpers_in_order_and_clamps_six_floats_scene::a_single_row_value_matches_the_second_row_of_the_full_pass(u32, u32, Ptr, Ptr)),
entry!(0x00df_11a0,support_101_the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction_agent::the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction(Ptr, Ptr)),
entry!(0x00df_1260,support_101_select_limit_axis_chain_limits::select_limit_axis(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00df_1430,support_101_select_limit_axis_chain_limits::select_error_axis(Ptr, Ptr, Ptr)),
entry!(0x00df_19e0,support_101_select_limit_axis_chain_limits::prepare_link_matrices(i32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32)),
entry!(0x00df_2040,support_101_walk_callback::walk(i32, i32, Ptr, Ptr)),
entry!(0x00df_21c0,support_101_the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction_agent::a_chain_block_is_written_into_the_output_buffer(Ptr, u32, Ptr)),
entry!(0x00df_2510,support_101_the_drift_along_the_normal_is_a_difference_of_two_cross_products_contact::the_drift_along_the_normal_is_a_difference_of_two_cross_products(Ptr, Ptr, Ptr, Ptr, Ptr) -> f32),
entry!(0x00df_2640,support_101_the_owners_pointers_move_into_the_scene_array_and_the_list_is_freed_scene::the_owners_pointers_move_into_the_scene_array_and_the_list_is_freed(Ptr, Ptr, Ptr) -> u32),
entry!(0x00df_2750,quantized_rays_havok::sweep(Ptr, Ptr, Ptr, Ptr, f32) ->Ptr),
entry!(0x00df_30f0,support_101_a_vector_is_stored_at_the_indexed_slot_vector::a_vector_is_stored_at_the_indexed_slot(Ptr, u32, Ptr)),
entry!(0x00df_6380,support_101_a_small_divisor_is_raised_to_the_floor_first_conversion::a_small_divisor_is_raised_to_the_floor_first(Ptr, Ptr) -> f32),
entry!(0x00df_6850,support_101_walks_the_entries_and_accumulates_traversal::walks_the_entries_and_accumulates(u32, u32) -> u32),
entry!(0x00df_6950,support_101_walks_the_entries_and_accumulates_traversal::calls_the_helper_for_each_pointer_of_each_entry(u32, u32) -> u32),
entry!(0x00df_6a60,support_101_a_vetted_slot_runs_the_handler_the_table_selects_scene::a_vetted_slot_runs_the_handler_the_table_selects(Ptr, Ptr) -> f32),
]
}

fn quiet_bits(bits: u32) -> u32 {
    if f32::from_bits(bits).is_nan() {
        bits | 0x0040_0000
    } else {
        bits
    }
}

fn quiet(value: f32) -> f32 {
    f32::from_bits(quiet_bits(value.to_bits()))
}
