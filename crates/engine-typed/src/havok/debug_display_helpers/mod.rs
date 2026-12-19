//! Havok debug display helpers in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod forwarded_words_streaming;
use forwarded_words_streaming::forward_handler_arguments;
use forwarded_words_streaming::forward_handler_slot_seventeen;
use forwarded_words_streaming::forward_handler_slot_sixteen;
use forwarded_words_streaming::forward_with_process_id;
pub mod scalar_havok;
pub mod support_99_a_block_with_all_its_elements_free_is_taken_whole_dispatch;
pub mod support_99_a_difference_exactly_at_the_limit_counts_as_different_vector;
pub mod support_99_entries_are_found_by_text_with_null_matching_the_empty_one_conversion;
pub mod support_99_every_byte_is_added_in_order_sdk;
pub mod support_99_forward_process_coordinates_dispatch_memory;
pub mod support_99_hk_server_debug_display_handler_add_geometry_instance_movement;
pub mod support_99_hk_server_debug_display_handler_update_geometry_utility;
pub mod support_99_run_numeric;
pub mod support_99_the_angle_routine_gets_the_points_and_two_adjacent_float_slots_vector;
pub mod support_99_the_archive_destructor_releases_its_reader_dispatch;
pub mod support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it_group;
pub mod support_99_the_normal_of_a_triangle_has_unit_length_group;
pub mod support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group;
pub mod support_99_the_two_lists_are_written_as_vectors_then_as_three_words_group;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00dd_62e0,support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side(u32, i32, i32, i32, u32)),
entry!(0x00dd_6380,support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::three_planes_meet_in_a_point_and_parallel_ones_do_not(u32, i32, i32, i32, u32) -> u32),
entry!(0x00dd_6510,support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::the_two_ends_of_an_edge_are_found_along_the_direction(u32, u32, i32, i32, u32, u32) -> u32),
entry!(0x00dd_66d0,support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::the_nearest_plane_along_the_direction_gives_the_vertex_record(u32, u32, u32, i32, i32, u32, u32) -> u32),
entry!(0x00dd_68d0,support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::vertices_within_the_tolerance_of_a_kept_one_are_dropped(f32, u32, u32)),
entry!(0x00dd_6a10,support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::a_known_edge_ends_the_walk_at_once(u32, u32, u32, u32)),
entry!(0x00dd_6c10,support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::the_first_edge_of_the_cube_is_found_from_the_planes(u32, u32, u32, u32, u32) -> u32),
entry!(0x00dd_6f20,support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::keys_and_records_are_sorted_together(u32)),
entry!(0x00dd_7090,support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::keys_found_in_the_other_object_are_cleared_after_sorting_both(u32, u32)),
entry!(0x00dd_7140,support_99_the_plane_cross_product_is_flipped_when_the_third_plane_is_on_its_side_group::a_chain_of_aligned_elements_in_a_block_is_accepted(u32, u32) -> u32),
entry!(0x00dd_7b40,support_99_a_block_with_all_its_elements_free_is_taken_whole_dispatch::a_block_with_all_its_elements_free_is_taken_whole(u32, u32) -> u32),
entry!(0x00dd_9270,support_99_entries_are_found_by_text_with_null_matching_the_empty_one_conversion::entries_are_found_by_text_with_null_matching_the_empty_one(u32, u32) -> i32),
entry!(0x00dd_92f0,support_99_the_archive_destructor_releases_its_reader_dispatch::the_function_of_an_entry_is_called_with_the_argument(u32, u32, u32) -> u32),
entry!(0x00dd_95b0,support_99_every_byte_is_added_in_order_sdk::every_byte_is_added_in_order(u32, u32)),
entry!(0x00dd_9600,support_99_every_byte_is_added_in_order_sdk::the_allocator_form_passes_the_allocator_and_the_source(u32, u32)),
entry!(0x00dd_9830,support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_set_geometry_color(u32, u32, u32, u32) -> u32),
entry!(0x00dd_98c0,support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_update_geometry(u32, u32, u32, u32) -> u32),
entry!(0x00dd_9950,support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_remove_geometry(u32, u32, u32, u32) -> u32),
entry!(0x00dd_99d0,support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_update_camera(u32, u32, u32, u32, f32, f32, f32, u32) -> u32),
entry!(0x00dd_9ab0,support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_display_point(u32, u32, u32, u32, u32) -> u32),
entry!(0x00dd_9b40,support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_display_line(u32, u32, u32, u32, u32, u32) -> u32),
entry!(0x00dd_9be0,support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_send_mem_stats_dump(u32, u32, u32) -> u32),
entry!(0x00dd_9c60,support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_hold_immediate(u32) -> u32),
entry!(0x00dd_9d70,support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it_group::the_geometry_array_size_is_four_plus_the_element_sizes_and_empty_arrays_count_four(u32) -> i32),
entry!(0x00dd_9da0,support_99_the_constructor_builds_the_section_and_the_destructor_deletes_it_group::the_geometry_array_is_written_inside_its_own_section_visit(u32, u32)),
entry!(0x00dd_9df0,support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_add_geometry(u32, u32, u32, u32, u32, u32) -> u32),
entry!(0x00dd_9e90,support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_display_geometry_ov2(u32, u32, u32, u32, u32, u32) -> u32),
entry!(0x00dd_9f40,support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_display_geometry(u32, u32, u32, u32, u32) -> u32),
entry!(0x00dd_9fe0,support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_display_triangle(u32, u32, u32, u32, u32, u32, u32) -> u32),
entry!(0x00dd_a0e0,support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_display_text(u32, u32, u32, u32, u32) -> u32),
entry!(0x00dd_a1a0,support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_display3d_text(u32, u32, u32, u32, u32, u32) -> u32),
entry!(0x00dd_a290,support_99_hk_server_debug_display_handler_update_geometry_utility::hk_server_debug_display_handler_display_annotation(u32, u32, u32, u32) -> u32),
entry!(0x00dd_a340,support_99_hk_server_debug_display_handler_add_geometry_instance_movement::hk_server_debug_display_handler_update_behavior(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
entry!(0x00dd_a8c0,support_99_the_two_lists_are_written_as_vectors_then_as_three_words_group::the_first_types_write_their_transform_and_vectors(u32, u32)),
entry!(0x00dd_c9c0,support_99_forward_process_coordinates_dispatch_memory::forward_process_coordinates(Ptr, u32, u32, u32, f32, f32, f32, u32) -> u32),
(0x00dd_ca00, forward_handler_arguments as AbiFn),
(0x00dd_cab0, forward_with_process_id as AbiFn),
(0x00dd_cad0, forward_handler_slot_sixteen as AbiFn),
(0x00dd_cae0, forward_handler_slot_seventeen as AbiFn),
entry!(0x00dd_cdd0,scalar_havok::set_packed_field(u32, u32, u32) -> u32),
entry!(0x00dd_cdf0,scalar_havok::read_packed_field(u32, u32) -> u32),
entry!(0x00dd_ce80,support_99_a_difference_exactly_at_the_limit_counts_as_different_vector::a_difference_exactly_at_the_limit_counts_as_different(u32, u32, u32) -> u32),
entry!(0x00dd_d2c0,support_99_run_numeric::run(u32, u32, u32, u32, u32) -> u32),
entry!(0x00dd_d6f0,support_99_the_normal_of_a_triangle_has_unit_length_group::matching_corners_are_noted_and_new_ones_appended(u32, u32, i32, u32, u32) -> u32),
entry!(0x00dd_d7e0,support_99_the_normal_of_a_triangle_has_unit_length_group::the_angle_comes_from_the_atan_approximation_of_the_two_dot_products(u32, u32, u32) -> f64),
entry!(0x00dd_dc40,support_99_the_angle_routine_gets_the_points_and_two_adjacent_float_slots_vector::the_angle_routine_gets_the_points_and_two_adjacent_float_slots(u32) -> u32),
]
}
