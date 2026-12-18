//! Havok mesh and array functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod aabb_query;
pub mod append_values;
pub mod array_cleanup;
pub mod chain_thunk;
pub mod chunk_keys;
pub mod cleared_elements;
pub mod contact_frame;
pub mod face_pair;
pub mod face_planes;
pub mod field_cursor;
pub mod flagged_entries;
pub mod free_entries;
pub mod grown_bounds;
pub mod heap_sort;
pub mod hole_faces;
pub mod initial_faces;
pub mod pack_table;
pub mod padding;
pub mod quantized_bounds;
pub mod ray_packets;
pub mod release_arrays;
pub mod removal;
pub mod run_lookup;
pub mod scalar;
pub mod shape_bounds;
mod shared;
pub mod sift_down;
pub mod transforms;
pub mod transpose_vertex_pairs;
pub mod tree_paths;
pub mod triangle_index;
pub mod triangles;
pub mod vertex_slots;
pub mod walk_table;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00e2_b070,
            contact_frame::build_contact_frame(Ptr, Ptr, u32, Ptr)
        ),
        entry!(
            0x00e2_b510,
            contact_frame::build_alternate_frame(Ptr, Ptr, u32, Ptr)
        ),
        entry!(
            0x00e2_b9b0,
            free_entries::fills_the_next_free_entry(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00e2_baf0,
            transpose_vertex_pairs::transpose_vertex_pairs(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, u32
            )
        ),
        entry!(
            0x00e2_bbd0,
            ray_packets::split_float(
                u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32,
                u32, u32, u32, u32
            )
        ),
        entry!(
            0x00e2_c100,
            ray_packets::split_packed(
                u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32,
                u32, u32, u32, u32
            )
        ),
        entry!(
            0x00e2_c8a0,
            ray_packets::cast_float(u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e2_cc30,
            ray_packets::cast_packed(u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e2_cfe0,
            face_planes::face_plane_is_the_unit_normal_and_its_distance(Ptr)
        ),
        entry!(0x00e2_d0d0,face_planes::walk_links_neighbours_that_are_in_state_two(Ptr, Ptr, u32, Ptr, Ptr) -> i32),
        entry!(0x00e2_d1b0,hole_faces::closing_a_hole_builds_a_ring_of_faces(Ptr, i32, Ptr, Ptr) -> u32),
        entry!(
            0x00e2_d440,
            initial_faces::first_faces_are_built_from_the_table(Ptr)
        ),
        entry!(0x00e2_d550,transpose_vertex_pairs::walk_support_faces(Ptr, Ptr) -> Ptr),
        entry!(
            0x00e2_d6c0,
            face_pair::closest_pair(u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e2_da40,
            transpose_vertex_pairs::update_best_support(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00e2_db70,
            transpose_vertex_pairs::refine_support_direction(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e3_0f50,pack_table::calls_the_table_entry(u32, u32, u32) -> u32),
        entry!(0x00e3_0f70,pack_table::packs_a_byte(f32, f32, f32) -> u8),
        entry!(0x00e3_0fb0,pack_table::packs_a_word(f32, f32, f32) -> u16),
        entry!(0x00e3_0ff0,walk_table::calls_the_table_entry(u32, u32) -> u32),
        entry!(
            0x00e3_15a0,
            field_cursor::steps_over_the_selected_fields(u8, i32, u32, Ptr)
        ),
        entry!(0x00e3_1800, padding::appends_zero_bytes(i32, Ptr)),
        entry!(0x00e3_1850, padding::pads_to_the_alignment(u32, Ptr)),
        entry!(0x00e3_18a0, padding::pads_with_the_table_mask(u32, Ptr)),
        entry!(
            0x00e3_1900,
            flagged_entries::does_nothing_without_a_flag_or_entries(Ptr)
        ),
        entry!(
            0x00e3_1ad0,
            append_values::stores_the_word_in_the_new_bytes(u16, Ptr)
        ),
        entry!(
            0x00e3_1b00,
            append_values::stores_the_float_in_the_new_bytes(f32, Ptr)
        ),
        entry!(
            0x00e3_a1e0,
            cleared_elements::appends_cleared_elements(Ptr, i32)
        ),
        entry!(
            0x00e3_a360,
            release_arrays::releases_the_objects_and_the_array(Ptr)
        ),
        entry!(
            0x00e3_a3d0,
            release_arrays::releases_the_leading_pointers(Ptr)
        ),
        entry!(
            0x00e3_a4d0,
            vertex_slots::copies_the_vector_into_every_named_slot(Ptr, i32, Ptr)
        ),
        entry!(
            0x00e3_a520,
            vertex_slots::appends_the_non_null_words(Ptr, i32, u32, Ptr)
        ),
        entry!(
            0x00e3_ad80,
            release_arrays::releases_everything_in_order(Ptr)
        ),
        entry!(
            0x00e3_ae70,
            vertex_slots::stores_the_averages(Ptr, i32, u32, f32, f32)
        ),
        entry!(0x00e3_c240, scalar::set_table_tag(Ptr, u32, u16)),
        entry!(
            0x00e3_c270,
            grown_bounds::builds_the_grown_bounds(Ptr, Ptr, f32, Ptr)
        ),
        entry!(0x00e3_c340,triangles::without_triangles_gives_minus_one(Ptr) -> i32),
        entry!(0x00e3_c3b0,triangle_index::starts_after_the_index(Ptr, i32) -> i32),
        entry!(0x00e3_c430,triangles::builds_the_object(Ptr, i32, Ptr) -> Ptr),
        entry!(0x00e3_ca10,run_lookup::position_inside_a_run_gives_the_parity_or_the_run_end(Ptr, i32, u32) -> u32),
        entry!(0x00e3_cb10,chunk_keys::next_key_with_a_zero_high_part_adds_one_below_the_limit(Ptr, u32) -> u32),
        entry!(
            0x00e3_cc20,
            quantized_bounds::quantised_box_takes_the_largest_triple_values(
                u32, u32, f32, u32, u32
            )
        ),
        entry!(
            0x00e3_cd50,
            quantized_bounds::three_corners_are_scaled_and_offset(
                Ptr, u32, u32, u32, f32, u32, u32, u32
            )
        ),
        entry!(
            0x00e3_cf40,
            chunk_keys::owner_box_merges_every_entry(Ptr, u32)
        ),
        entry!(0x00e3_d060, scalar::set_shape_tag(Ptr, u32, u16)),
        entry!(
            0x00e3_d250,
            chunk_keys::chunk_box_without_a_second_tag_only_builds_the_box(Ptr, u32, u32)
        ),
        entry!(
            0x00e3_d380,
            aabb_query::aabb_call_gets_centre_and_extent(Ptr, u32, f32, u32)
        ),
        entry!(0x00e3_d3f0,shape_bounds::whole_shape_writes_the_transposed_points_and_the_box(Ptr, u32, u32) -> u32),
        entry!(
            0x00e3_dc50,
            array_cleanup::destroys_the_elements_and_frees_every_array(Ptr)
        ),
        entry!(0x00e3_ec00,tree_paths::counts_every_node_below(Ptr) -> u32),
        entry!(0x00e3_ed00,tree_paths::path_to_a_node_stays_in_the_array(Ptr, u32, u32) -> u32),
        entry!(
            0x00e3_eec0,
            sift_down::sift_down_moves_the_larger_child_up(u32, i32, i32, u32)
        ),
        entry!(
            0x00e3_eff0,
            heap_sort::heap_sort_orders_by_both_keys_and_keeps_the_reference_counts(u32, i32, u32)
        ),
        entry!(
            0x00e4_01d0,
            transforms::identity_rotation_only_translates_the_position(Ptr, i32, u32)
        ),
        entry!(0x00e4_02e0,transforms::copy_constructor_allocates_and_copies_both_arrays(Ptr, u32) -> u32),
        entry!(0x00e4_58c0,chain_thunk::chain_thunk_walks_to_the_root_node(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e4_6820,removal::remove_answers_its_out_pointer(Ptr, u32, u32) -> u32),
    ]
}
