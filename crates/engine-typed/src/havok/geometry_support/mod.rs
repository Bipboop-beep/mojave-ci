//! Havok geometry and solver functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod adjusted_thunks;
pub mod array_copy;
pub mod array_insert;
pub mod block_insert;
pub mod bounds_list;
pub mod byte_unpack;
pub mod chain_root;
pub mod constraint_pivots;
pub mod constraint_step;
pub mod corner_weights;
pub mod edge_lengths;
pub mod filter_bits;
pub mod frame_offsets;
pub mod group_filter;
pub mod height_samples;
pub mod iterator_bounds;
pub mod matrix_inverse;
pub mod owned_arrays;
pub mod pack_nibbles;
pub mod pair_acceptors;
pub mod paired_rows;
pub mod plane_clip;
pub mod polygon_mask;
pub mod primitive_indices;
pub mod random_sample;
pub mod record_arrays;
pub mod referenced_arrays;
pub(super) mod shared;
pub mod simplex_search;
pub mod support_direction;
pub mod support_matrix;
pub mod track_analysis;
pub mod track_arrays;
pub mod transform_path;
pub mod triangle_edges;
pub mod triangle_features;
pub mod wavelet_analysis;
pub mod word_acceptors;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00e4_84a0,
            byte_unpack::bytes_move_into_the_low_byte_of_each_word(Ptr, u32)
        ),
        entry!(0x00e4_8510,byte_unpack::membership_and_bit_tests_write_bytes(Ptr, u32, u32, u32) -> u32),
        entry!(
            0x00e4_8580,
            byte_unpack::appending_shifts_the_value_and_grows_a_full_array(Ptr, u32)
        ),
        entry!(0x00e4_85d0,bounds_list::constructor_merges_the_boxes_of_the_listed_objects(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e4_8830,group_filter::the_group_filter_answers_its_out_pointer(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e4_89b0,byte_unpack::constructors_store_their_tables(Ptr) -> u32),
        entry!(0x00e4_8ae0,chain_root::two_object_thunk_replaces_minus_one_by_the_chain_root(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e4_8b90,adjusted_thunks::minus_one_answer_uses_the_fallback_root(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e4_8cb0,bounds_list::the_triangle_answers_the_buffer(Ptr, u32, u32) -> u32),
        entry!(
            0x00e4_8df0,
            record_arrays::record_is_appended_to_both_arrays(Ptr, u32, i32)
        ),
        entry!(0x00e4_8e80,triangle_edges::two_sided_triangle_pairs_every_edge(Ptr, u32) -> u32),
        entry!(0x00e4_9040,filter_bits::bit_test_answers_its_out_pointer(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e4_9120,polygon_mask::polygon_entry_keeps_the_vertices_with_set_bits(Ptr, u32, u32) -> u32),
        entry!(
            0x00e4_92d0,
            iterator_bounds::iterator_boxes_are_merged_into_the_output(Ptr, u32, f32, u32)
        ),
        entry!(0x00e4_99d0,height_samples::heights_are_quantised_to_16_bits_by_truncation(Ptr, u32) -> u32),
        entry!(0x00e4_9bc0,pair_acceptors::two_word_acceptor_asks_last_first_and_stops_at_a_refusal(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e4_9c20,pair_acceptors::wider_acceptors_pass_all_their_words(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e4_9c90,word_acceptors::wider_acceptors_pass_all_their_words(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e4_9cf0,word_acceptors::wider_acceptors_pass_all_their_words_ov2(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e4_9d60,word_acceptors::wider_acceptors_pass_all_their_words_ov3(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e4_9e50,height_samples::array_constructor_copies_the_pointers_and_references_them(Ptr, u32) -> u32),
        entry!(
            0x00e4_9f40,
            owned_arrays::array_destructor_releases_and_frees_an_owned_block(Ptr)
        ),
        entry!(0x00e4_a5a0,transform_path::found_path_applies_the_clamped_transforms_in_order(Ptr, u32, u32, i32) -> u32),
        entry!(
            0x00e4_aaa0,
            array_insert::insert_shifts_the_tail_and_copies_the_new_elements(
                Ptr, u32, i32, i32, u32, i32
            )
        ),
        entry!(
            0x00e4_ab50,
            array_insert::every_section_gets_the_collect_call_with_the_argument(Ptr, u32)
        ),
        entry!(
            0x00e4_ab80,
            array_insert::geometry_is_appended_with_the_vertex_offset_and_section_ids(
                Ptr, u32, u32
            )
        ),
        entry!(0x00e4_b570,corner_weights::two_corners_are_rejected_and_the_first_positive_weight_is_returned(u32, u32, u32) -> u32),
        entry!(
            0x00e4_b6e0,
            corner_weights::point_beside_the_segment_gives_a_unit_vector_result(u32, u32, u32, u32)
        ),
        entry!(0x00e4_e420,array_copy::copy_constructor_reserves_and_constructs_every_element(Ptr, u32) -> u32),
        entry!(0x00e4_f910, track_analysis::analyze(u32, u32, u32, u8)),
        entry!(
            0x00e5_0650,
            wavelet_analysis::the_block_for_a_report_run_is_built_from_the_record(u32, u32, u32)
        ),
        entry!(
            0x00e5_0920,
            wavelet_analysis::column_ranges_set_flags_and_write_midpoints(u32, u32, u32, u32, u8)
        ),
        entry!(
            0x00e5_0d90,
            wavelet_analysis::first_lifting_step_adds_neighbour_sums_and_the_doubled_end(
                f32, u32, u32, i32
            )
        ),
        entry!(
            0x00e5_0e50,
            wavelet_analysis::second_lifting_step_mirrors_the_first(f32, u32, u32, i32)
        ),
        entry!(
            0x00e5_0f10,
            wavelet_analysis::sort_orders_a_range_ascending(u32, i32, i32, u32)
        ),
        entry!(
            0x00e5_1070,
            track_arrays::interleave_takes_the_halves_alternately_and_puts_the_router_back(
                u32, u32, i32
            )
        ),
        entry!(
            0x00e5_1140,
            wavelet_analysis::forward_transform_of_eight_sums_the_rows(u32, u32)
        ),
        entry!(
            0x00e5_1390,
            wavelet_analysis::small_values_are_zeroed_level_by_level(u32, u32, f32, u8)
        ),
        entry!(0x00e5_20b0, pack_nibbles::pack_nibbles(u32, u32)),
        entry!(0x00e5_2190, pack_nibbles::pack_quaternion(u32, u32)),
        entry!(
            0x00e5_9340,
            matrix_inverse::invert_two_by_two(u32, u32, u32, f32)
        ),
        entry!(
            0x00e5_9700,
            constraint_step::advance_constraint(u32, u32, u32)
        ),
        entry!(0x00e5_9a40, paired_rows::solve(u32, u32, u32, u32)),
        entry!(
            0x00e5_b3a0,
            frame_offsets::frames_follow_the_flag_and_the_signed_offset(u32, u32, u32)
        ),
        entry!(
            0x00e5_b440,
            frame_offsets::the_extended_version_also_combines_the_frames(
                u32, u32, u32, u32, u32, u32
            )
        ),
        entry!(0x00e5_b8f0,constraint_pivots::failed_pivots_return_one(u32, u32, u32) -> u32),
        entry!(
            0x00e5_c370,
            block_insert::insert_shifts_the_tail_by_32_byte_elements(Ptr, u32, i32, i32, u32, i32)
        ),
        entry!(
            0x00e6_0e40,
            primitive_indices::consecutive(i32, i32, i32, Ptr)
        ),
        entry!(
            0x00e6_0f50,
            primitive_indices::append_word_indices(i32, Ptr, i32, i32, Ptr)
        ),
        entry!(
            0x00e6_1090,
            primitive_indices::shorts(i32, Ptr, i32, i32, Ptr)
        ),
        entry!(0x00e6_1280, primitive_indices::primitive(Ptr, Ptr)),
        entry!(0x00e6_13f0,primitive_indices::triangle_count(Ptr) ->i32),
        entry!(
            0x00e6_1420,
            primitive_indices::triangle(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00e6_1770,referenced_arrays::assigns_pointers_and_arrays_with_reference_counts(Ptr, Ptr) -> Ptr),
        entry!(
            0x00e6_1a10,
            triangle_features::barycentric(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e6_1d30, triangle_features::reciprocal_gram(Ptr, Ptr)),
        entry!(
            0x00e6_1e70,
            edge_lengths::gives_inverse_edge_lengths_and_the_normal_length(Ptr, Ptr)
        ),
        entry!(
            0x00e6_1fb0,
            support_matrix::builds_the_matrix_and_the_normal(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e6_2100,triangle_features::closest_feature(Ptr, Ptr, Ptr, Ptr, Ptr) ->u32),
        entry!(
            0x00e6_25c0,
            support_direction::updates_the_best_direction_only_when_it_is_farther(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ),
        entry!(
            0x00e6_2740,
            support_matrix::searches_the_penetration_direction_by_halving_steps(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ),
        entry!(0x00e6_2ac0, random_sample::advance_sample(u32) -> Ret),
        entry!(
            0x00e6_2b20,
            referenced_arrays::makes_the_support_point_of_the_difference(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00e6_2c60,
            support_direction::keeps_the_farther_support_point(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e6_2d30,simplex_search::grow(Ptr, Ptr, Ptr) ->u32),
        entry!(0x00e6_3770,simplex_search::search(Ptr, Ptr) ->u32),
        entry!(0x00e6_3af0,plane_clip::clip_against_plane(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(
            0x00e6_3ba0,
            support_matrix::copies_the_three_blocks_and_starts_the_machine(Ptr, Ptr, Ptr, Ptr)
        ),
    ]
}
