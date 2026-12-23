//! Havok array growth helpers in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod letter_case_link;
pub mod support_94_a_full_array_is_grown_through_the_array_routine_first_scene;
pub mod support_94_answers_minus_one_when_the_search_finds_nothing_sdk;
pub mod support_94_append_constraint_command_job_queue;
pub mod support_94_calls_the_slot_for_each_world_sdk;
pub mod support_94_copies_the_pointers_and_adds_a_reference_to_each_dispatch;
pub mod support_94_destroys_the_elements_and_frees_the_three_arrays_dispatch;
pub mod support_94_draw_triangle_normals_triangle_display;
pub mod support_94_finds_a_character_below_the_end_dispatch;
pub mod support_94_hands_each_child_a_body_record_state;
pub mod support_94_inserts_overwrites_and_probes_sdk;
pub mod support_94_matches_string_suffix_simulation_records;
pub mod support_94_rebuilds_the_table_and_inserts_the_old_entries_group;
pub mod support_94_replace_text_in_buffer_text_replace;
pub mod support_94_replaces_a_range_within_the_capacity_object;
pub mod support_94_replaces_the_first_or_every_match_object;
pub mod support_94_reserves_twice_the_capacity_or_the_new_size_dispatch;
pub mod support_94_slot_10_gives_the_field_address_or_null_record;
pub mod support_94_splits_at_the_separator_service;
pub mod support_94_stores_the_vtables_and_registers_with_each_world_dispatch;
pub mod support_94_walk_geometry;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00d5_1760,support_94_walk_geometry::walk(Ptr, Ptr)),
entry!(0x00d5_1890,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::a_full_array_is_grown_through_the_array_routine_first(Ptr, Ptr, u32) -> u32),
entry!(0x00d5_1970,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_four_and_flags_the_index(Ptr, Ptr, u32) -> u32),
entry!(0x00d5_1a50,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_five_and_flags_both_indices(Ptr, Ptr, u32) -> u32),
entry!(0x00d5_1c30,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_eight_and_three_vectors(Ptr, Ptr) -> u32),
entry!(0x00d5_1d40,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_nine_and_three_vectors(Ptr, Ptr) -> u32),
entry!(0x00d5_2000,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_one_and_a_vector(Ptr, Ptr) -> u32),
entry!(0x00d5_20a0,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::appends_command_two_and_a_vector(Ptr, Ptr) -> u32),
entry!(0x00d5_21b0,support_94_append_constraint_command_job_queue::append_constraint_command(Ptr, u8, f32, f32) -> u32),
entry!(0x00d5_22b0,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::pushes_two_floats_and_the_fill(Ptr, u8, f32, f32) -> u32),
entry!(0x00d5_23b0,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::pushes_the_cosine_and_the_constants(Ptr, u8, f32) -> u32),
entry!(0x00d5_24d0,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::pushes_both_sines_in_the_exe_order(Ptr, u8, u8, f32, f32) -> u32),
entry!(0x00d5_2640,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::keeps_the_object_and_takes_a_reference(Ptr, u8, u32) -> u32),
entry!(0x00d5_2790,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::keeps_the_object_and_takes_a_reference_ov2(Ptr, u8, u32) -> u32),
entry!(0x00d5_28e0,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::pushes_a_float_and_the_fill(Ptr, u8, f32) -> u32),
entry!(0x00d5_29e0,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::pushes_a_float_and_the_fill_ov2(Ptr, u8, f32) -> u32),
entry!(0x00d5_2ae0,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::counts_up_and_pushes_a_float(Ptr, f32) -> u32),
entry!(0x00d5_2ce0,support_94_a_full_array_is_grown_through_the_array_routine_first_scene::normalises_four_vectors_and_crosses_two_pairs(Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00d5_6e00,support_94_destroys_the_elements_and_frees_the_three_arrays_dispatch::destroys_the_elements_and_frees_the_three_arrays(Ptr)),
entry!(0x00d5_6f10,support_94_destroys_the_elements_and_frees_the_three_arrays_dispatch::without_build_only_writes_the_vtables(Ptr, u32) -> Ptr),
entry!(0x00d5_e190,support_94_slot_10_gives_the_field_address_or_null_record::slot_2c_sums_the_children(Ptr<ConvexListShape>) -> i32),
entry!(0x00d5_e1c0,support_94_slot_10_gives_the_field_address_or_null_record::collision_spheres_follow_each_other(Ptr<ConvexListShape>, Ptr) -> Ptr),
entry!(0x00d5_e210,support_94_slot_10_gives_the_field_address_or_null_record::without_children_or_flag(Ptr, u8)),
entry!(0x00d5_e300,support_94_slot_10_gives_the_field_address_or_null_record::supporting_vertex_takes_the_best_child_and_tags_its_index(Ptr<ConvexListShape>, Ptr, Ptr)),
entry!(0x00d5_e3c0,support_94_slot_10_gives_the_field_address_or_null_record::aabb_merges_the_childrens_boxes(Ptr<ConvexListShape>, Ptr, f32, Ptr)),
entry!(0x00d5_e600,support_94_hands_each_child_a_body_record_state::hands_each_child_a_body_record(Ptr, u32, Ptr, u32)),
entry!(0x00d5_e6e0,support_94_copies_the_pointers_and_adds_a_reference_to_each_dispatch::copies_the_pointers_and_adds_a_reference_to_each(Ptr, u32, i32)),
entry!(0x00d5_e7c0,support_94_copies_the_pointers_and_adds_a_reference_to_each_dispatch::releases_the_pointers_and_frees_the_array(Ptr)),
entry!(0x00d5_f480,support_94_inserts_overwrites_and_probes_sdk::inserts_overwrites_and_probes(Ptr, u32, u32, u32, u32, u32)),
entry!(0x00d5_f670,support_94_rebuilds_the_table_and_inserts_the_old_entries_group::rebuilds_the_table_and_inserts_the_old_entries(Ptr, u32, i32)),
entry!(0x00d6_1560,support_94_answers_minus_one_when_the_search_finds_nothing_sdk::tells_whether_the_other_string_starts_the_text(Ptr, u32) -> u32),
entry!(0x00d6_1600,support_94_finds_a_character_below_the_end_dispatch::finds_a_character_below_the_end(Ptr, u8, i32, i32) -> i32),
entry!(0x00d6_1700,support_94_matches_string_suffix_simulation_records::matches_string_suffix(Ptr, u32) -> bool),
entry!(0x00d6_17d0,support_94_answers_minus_one_when_the_search_finds_nothing_sdk::removes_bytes_from_the_front(Ptr, i32)),
entry!(0x00d6_1840,support_94_replaces_the_first_or_every_match_object::replaces_the_first_or_every_match(Ptr, u8, u8, u32) -> bool),
entry!(0x00d6_1890,letter_case_link::lowercase(Ptr)),
entry!(0x00d6_18d0,letter_case_link::uppercase(Ptr)),
entry!(0x00d6_1910,support_94_splits_at_the_separator_service::splits_at_the_separator(Ptr, u8, Ptr) -> i32),
entry!(0x00d6_19d0,support_94_replaces_the_first_or_every_match_object::copies_into_a_buffer_that_is_large_enough(Ptr, Ptr) -> Ptr),
entry!(0x00d6_2080,support_94_reserves_twice_the_capacity_or_the_new_size_dispatch::reserves_twice_the_capacity_or_the_new_size(u32, u32, i32)),
entry!(0x00d6_2190,support_94_replace_text_in_buffer_text_replace::replace_text_in_buffer(u32, u32, u32, u32) -> u32),
entry!(0x00d6_25a0,support_94_replaces_a_range_within_the_capacity_object::replaces_a_range_within_the_capacity(Ptr, u32, i32, i32, u32, i32)),
entry!(0x00d6_26b0,support_94_stores_the_vtables_and_registers_with_each_world_dispatch::stores_the_vtables_and_registers_with_each_world(Ptr, Ptr) -> Ptr),
entry!(0x00d6_2780,support_94_draw_triangle_normals_triangle_display::draw_triangle_normals(Ptr, u32)),
entry!(0x00d6_2fa0,support_94_calls_the_slot_for_each_world_sdk::calls_the_slot_for_each_world(Ptr)),
]
}

crate::image! {
    pub struct ConvexListShape / ConvexListShapeImage: 0x50 {
        0x00 vtable: u32,
        0x4 reserved_4: [u8; 12],
        0x10 radius: f32,
        0x14 reserved_14: [u8; 44],
        0x40 use_stored_bounds: u8,
        0x41 reserved_41: [u8; 3],
        0x44 children: u32,
        0x48 child_count: i32,
        0x4c reserved_4c: [u8; 4],
    }
}
