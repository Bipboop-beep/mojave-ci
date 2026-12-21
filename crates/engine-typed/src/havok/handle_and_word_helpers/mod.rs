//! Havok handle and word helpers in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod handle_pairs_link;
pub mod support_91_a_row_and_a_column_are_replaced_dispatch;
pub mod support_91_adjusts_the_pointers_and_removes_the_reference_group;
pub mod support_91_compares_the_second_words_when_the_first_words_match_group;
pub mod support_91_initialiser_fills_the_pointer_table_and_the_tables_dispatch;
pub mod support_91_query_builds_the_records_and_runs_both_casts_object;
pub mod support_91_record_is_filled_from_the_stack_words_query;
pub mod support_91_releasing_marks_clears_the_owner_at_zero_1_forward;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00cf_6c60,support_91_releasing_marks_clears_the_owner_at_zero_1_forward::releasing_marks_clears_the_owner_at_zero_1(Ptr)),
entry!(0x00cf_6cb0,support_91_releasing_marks_clears_the_owner_at_zero_1_forward::releasing_marks_clears_the_owner_at_zero_2(Ptr)),
entry!(0x00cf_6de0,handle_pairs_link::add_phantom_pair(Ptr,Ptr)),
entry!(0x00cf_6e40,handle_pairs_link::remove_phantom_pair(Ptr,Ptr)),
entry!(0x00cf_6ea0,handle_pairs_link::add_border_pair(Ptr,Ptr)),
entry!(0x00cf_6f10,handle_pairs_link::remove_border_pair(Ptr,Ptr)),
entry!(0x00cf_6f90,support_91_initialiser_fills_the_pointer_table_and_the_tables_dispatch::initialiser_fills_the_pointer_table_and_the_tables(Ptr) -> Ptr),
entry!(0x00cf_7540,support_91_compares_the_second_words_when_the_first_words_match_group::a_pair_is_queued_under_the_lock(Ptr, u32, u32, u32, u32)),
entry!(0x00cf_7690,support_91_compares_the_second_words_when_the_first_words_match_group::execute_object_calls_collision_updates_and_activation(Ptr, Ptr)),
entry!(0x00cf_7ae0,support_91_compares_the_second_words_when_the_first_words_match_group::flush_pairs_sorts_calls_the_listeners_and_releases(Ptr)),
entry!(0x00cf_7c10,support_91_compares_the_second_words_when_the_first_words_match_group::execute_runs_entity_operations_and_releases_their_objects(Ptr)),
entry!(0x00cf_83c0,support_91_compares_the_second_words_when_the_first_words_match_group::sort_16_orders_ascending_and_moves_whole_elements(u32, i32, i32, u32)),
entry!(0x00cf_8510,support_91_compares_the_second_words_when_the_first_words_match_group::sort_20_orders_ascending_through_the_hidden_result(u32, i32, i32, u32)),
entry!(0x00cf_b240,support_91_a_row_and_a_column_are_replaced_dispatch::a_row_and_a_column_are_replaced(Ptr, u32, u32)),
entry!(0x00cf_cba0,support_91_record_is_filled_from_the_stack_words_query::record_is_filled_from_the_stack_words(Ptr, u16, Ptr, u32, u32, u32, u32, u32, u32, u32, f32) -> Ptr),
entry!(0x00d0_8420,support_91_query_builds_the_records_and_runs_both_casts_object::query_builds_the_records_and_runs_both_casts(Ptr, u32, u32, u32)),
entry!(0x00d0_b530,support_91_adjusts_the_pointers_and_removes_the_reference_group::adjusts_the_pointers_and_removes_the_reference(Ptr, u32)),
]
}
