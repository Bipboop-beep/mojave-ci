//! Havok sweep record helpers in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod support_102_appending_a_point_fills_the_three_arrays_callback;
pub mod support_102_copies_the_job_and_splits_it_query;
pub mod support_102_fill_copies_the_columns_to_their_slots_object;
pub mod support_102_finish_job_by_kind_job_results;
pub mod support_102_more_than_four_points_end_the_round_with_status_three_link;
pub mod support_102_null_record_returns_the_float_only_scene;
pub mod support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job_traversal;
pub mod support_102_the_completion_adds_one_and_releases_the_semaphore_group_257_sdk;
pub mod support_102_the_handler_gets_the_records_and_both_result_sets_are_copied_scene;
pub mod support_102_the_handler_gets_the_two_records_and_the_results_are_copied_scene;
pub mod support_102_the_support_point_of_the_difference_uses_both_shapes_vector;
pub mod support_102_wrap_job_array_job_results;
pub mod support_102_wraps_the_worker_call_in_timer_records_traversal;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00df_6e00,support_102_the_handler_gets_the_two_records_and_the_results_are_copied_scene::the_handler_gets_the_two_records_and_the_results_are_copied(Ptr, Ptr, Ptr, i32)),
entry!(0x00df_6f80,support_102_wraps_the_worker_call_in_timer_records_traversal::wraps_the_worker_call_in_timer_records(u32, u32) -> u32),
entry!(0x00df_7230,support_102_null_record_returns_the_float_only_scene::null_record_returns_the_float_only(Ptr, Ptr) -> f32),
entry!(0x00df_7760,support_102_the_handler_gets_the_records_and_both_result_sets_are_copied_scene::the_handler_gets_the_records_and_both_result_sets_are_copied(Ptr, Ptr, Ptr, i32)),
entry!(0x00df_79d0,support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job_traversal::runs_the_sweep_between_two_records_and_asks_for_the_next_job(Ptr, Ptr) -> u32),
entry!(0x00df_7ad0,support_102_copies_the_job_and_splits_it_query::copies_the_job_and_splits_it(u32, u32, Ptr, Ptr) -> u32),
entry!(0x00df_7c00,support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job_traversal::with_a_selector_calls_with_twelve_words(Ptr, Ptr) -> u32),
entry!(0x00df_7d60,support_102_runs_the_sweep_between_two_records_and_asks_for_the_next_job_traversal::stores_the_helpers_first_output_where_the_job_says(Ptr, Ptr) -> u32),
entry!(0x00df_8800,support_102_wrap_job_array_job_results::wrap_job_array(u32, u32) -> u32),
entry!(0x00df_9880,support_102_the_completion_adds_one_and_releases_the_semaphore_group_257_sdk::splits_a_kind_zero_job_by_eighty_byte_entries(u32, u32, u32, u32) -> u32),
entry!(0x00df_9920,support_102_finish_job_by_kind_job_results::finish_job_by_kind(u32, u32, Ptr, Ptr) -> u32),
entry!(0x00df_9b50,support_102_the_support_point_of_the_difference_uses_both_shapes_vector::the_support_point_of_the_difference_uses_both_shapes(Ptr, Ptr, Ptr)),
entry!(0x00df_9c40,support_102_appending_a_point_fills_the_three_arrays_callback::appending_a_point_fills_the_three_arrays(Ptr, Ptr)),
entry!(0x00df_9d90,support_102_the_completion_adds_one_and_releases_the_semaphore_group_257_sdk::the_closest_face_is_found_without_walking(Ptr, Ptr, Ptr, Ptr)),
entry!(0x00df_9ef0,support_102_appending_a_point_fills_the_three_arrays_callback::the_better_of_two_directions_is_kept(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00df_9fe0,support_102_more_than_four_points_end_the_round_with_status_three_link::more_than_four_points_end_the_round_with_status_three(Ptr, Ptr, Ptr) -> bool),
entry!(0x00df_af80,support_102_fill_copies_the_columns_to_their_slots_object::fill_copies_the_columns_to_their_slots(Ptr, Ptr, Ptr, Ptr)),
]
}
