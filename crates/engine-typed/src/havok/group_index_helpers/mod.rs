//! Havok group index helpers in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod support_93_adds_a_sub_part_with_16_bit_indices_and_byte_materials_link;
pub mod support_93_asks_both_shapes_with_the_outermost_parents_object;
pub mod support_93_builds_the_packed_product_contact;
pub mod support_93_copies_the_object_and_its_records_sdk;
pub mod support_93_counts_the_indices_of_the_layouts_dispatch;
pub mod support_93_destructs_the_elements_then_frees_the_block_dispatch;
pub mod support_93_finds_the_ends_of_both_chains_sdk;
pub mod support_93_finds_the_entry_and_calls_utility;
pub mod support_93_registers_the_group_twice_sdk;
pub mod support_93_registers_the_two_records_sdk;
pub mod support_93_rotates_the_first_vector_about_the_second_sdk;
pub mod support_93_stores_the_frame_through_both_matrices_vector;
pub mod support_93_with_no_keys_returns_this_without_checking_dispatch;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00d4_0940,support_93_builds_the_packed_product_contact::builds_the_packed_product(Ptr)),
entry!(0x00d4_17b0,support_93_finds_the_entry_and_calls_utility::finds_the_entry_and_calls(u32, u32, u32) -> u32),
entry!(0x00d4_17f0,support_93_registers_the_group_twice_sdk::stores_into_the_first_free_entry(u32, u32, u32) -> u32),
entry!(0x00d4_1830,support_93_registers_the_group_twice_sdk::clears_the_first_entry_with_the_id(u32, u32, u32) -> u32),
entry!(0x00d4_2790,support_93_finds_the_ends_of_both_chains_sdk::finds_the_ends_of_both_chains(Ptr, u32, u32, u32) -> Ptr),
entry!(0x00d4_2800,support_93_asks_both_shapes_with_the_outermost_parents_object::asks_both_shapes_with_the_outermost_parents(u32, u32, u32, u32) -> u32),
entry!(0x00d4_40f0,support_93_with_no_keys_returns_this_without_checking_dispatch::with_no_keys_returns_this_without_checking(Ptr, u32, u32, u32, u32) -> Ptr),
entry!(0x00d4_4310,support_93_registers_the_two_records_sdk::registers_the_two_records(Ptr)),
entry!(0x00d4_7fe0,support_93_destructs_the_elements_then_frees_the_block_dispatch::destructs_the_elements_then_frees_the_block(Ptr, u32) -> Ptr),
entry!(0x00d4_b400,support_93_counts_the_indices_of_the_layouts_dispatch::releases_the_pointers_and_the_array_then_the_base(Ptr)),
entry!(0x00d4_b480,support_93_adds_a_sub_part_with_16_bit_indices_and_byte_materials_link::adds_a_sub_part_with_16_bit_indices_and_byte_materials(Ptr, u32)),
entry!(0x00d4_ba30,support_93_counts_the_indices_of_the_layouts_dispatch::points_the_records_at_the_objects_data(Ptr, u32) -> Ptr),
entry!(0x00d4_bab0,support_93_copies_the_object_and_its_records_sdk::copies_the_object_and_its_records(Ptr, Ptr) -> Ptr),
entry!(0x00d4_e480,support_93_rotates_the_first_vector_about_the_second_sdk::rotates_the_first_vector_about_the_second(Ptr, f32)),
entry!(0x00d4_f3d0,support_93_stores_the_frame_through_both_matrices_vector::stores_the_frame_through_both_matrices(Ptr, u32, u32, u32, u32)),
entry!(0x00d4_f5d0,support_93_stores_the_frame_through_both_matrices_vector::stores_two_normalised_pairs_and_their_cross_products(Ptr, u32, u32, u32, u32)),
]
}
