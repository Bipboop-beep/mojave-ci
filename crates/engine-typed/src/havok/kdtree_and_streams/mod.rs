//! Havok kdtree and streams in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkinspectprocess_dispatch;
pub mod hkinspectprocess_link;
pub mod hkinspectprocess_service;
pub mod hkistream_object;
pub mod hkistream_patching;
pub mod hkkdtree_dispatch;
pub mod hkkdtree_service;
pub mod hkkdtreebuilder_dispatch;
pub mod hkkdtreebuilder_link;
pub mod hkkdtreebuilder_tree_partitions;
pub mod hkkdtreebuildingutils_dispatch;
pub mod hkkdtreebuildingutils_traversal;
pub mod hklargeblockallocator_allocation_checks;
pub mod hklargeblockallocator_dispatch;
pub mod hklargeblockallocator_link;
pub mod hklargeblockallocator_service;
pub mod hkleakdetectallocator_allocation_checks;
pub mod hkleakdetectallocator_dispatch;
pub mod hkleakdetectallocator_link;
pub mod hkleakdetectallocator_service;
pub mod hklocalframe_dispatch;
pub mod hklocalframe_geometry;
pub mod hklocalframe_sdk;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00d5_edc0,hkleakdetectallocator_service::hk_leak_detect_allocator_danger(Ptr, u32, u32, Ptr)),
entry!(0x00d5_ef20,hkleakdetectallocator_link::hk_leak_detect_allocator_get_memory_snapshot(Ptr, Ptr) -> u32),
entry!(0x00d5_f150,hkleakdetectallocator_allocation_checks::hk_leak_detect_allocator_checked_free(Ptr, u32, u32, u32)),
entry!(0x00d5_f520,hkleakdetectallocator_dispatch::the_map_lookup_and_removal_use_16_byte_slots(Ptr, u32) -> u32),
entry!(0x00d5_f570,hkleakdetectallocator_dispatch::the_map_lookup_and_removal_use_16_byte_slots_ov2(Ptr, u32)),
entry!(0x00d9_7770,hkkdtree_dispatch::hk_kd_tree_init_node_array(Ptr, i32)),
entry!(0x00d9_78d0,hkkdtree_service::hk_kd_tree_reset(Ptr, Ptr)),
entry!(0x00d9_d880,hkkdtreebuildingutils_traversal::hk_kd_tree_building_utils_build_tree(Ptr, u32, u32, u32, u32, u32, Ptr)),
entry!(0x00d9_dab0,hkkdtreebuildingutils_dispatch::hk_kd_tree_building_utils_project_primitives(Ptr, i32, i32, Ptr)),
entry!(0x00d9_db60,hkkdtreebuildingutils_traversal::hk_kd_tree_building_utils_build_tree_distributed(Ptr, Ptr)),
entry!(0x00da_2990,hkleakdetectallocator_dispatch::prints_a_line_per_address_until_win_main(Ptr, Ptr, i32, u32, u32)),
entry!(0x00dc_c6a0,hkistream_object::hk_istream_hk_istream(Ptr, u32, u32) -> Ptr),
entry!(0x00dc_c6f0,hkistream_patching::the_constructors_build_their_readers(Ptr, u32) -> Ptr),
entry!(0x00dc_c8e0,hkistream_object::a_word_is_read_up_to_whitespace_and_terminated(Ptr, u32) -> Ptr),
entry!(0x00dd_7e00,hklargeblockallocator_dispatch::hk_large_block_allocator_compute_tree_index(u32) -> i32),
entry!(0x00dd_7e70,hklargeblockallocator_dispatch::is_the_base_two_logarithm_of_a_power_of_two(u32) -> u32),
entry!(0x00dd_7ec0,hklargeblockallocator_dispatch::hk_large_block_allocator_destructor(Ptr)),
entry!(0x00dd_7fc0,hklargeblockallocator_service::gives_the_segments_back_and_resets_the_state(Ptr)),
entry!(0x00dd_8010,hklargeblockallocator_service::hk_large_block_allocator_insert_large_chunk(Ptr, Ptr, u32)),
entry!(0x00dd_80d0,hklargeblockallocator_dispatch::hk_large_block_allocator_unlink_large_chunk(Ptr, Ptr)),
entry!(0x00dd_8180,hklargeblockallocator_link::hk_large_block_allocator_alloc_large(Ptr, u32) -> u32),
entry!(0x00dd_84c0,hklargeblockallocator_allocation_checks::hk_large_block_allocator_alloc(Ptr, u32) -> u32),
entry!(0x00dd_8790,hklargeblockallocator_link::hk_large_block_allocator_garbage_collect(Ptr)),
entry!(0x00dd_8910,hklargeblockallocator_allocation_checks::hk_large_block_allocator_is_valid_alloc(Ptr, Ptr, u32) -> u32),
entry!(0x00dd_89b0,hklargeblockallocator_link::hk_large_block_allocator_free(Ptr, u32)),
entry!(0x00dd_b310,hkinspectprocess_dispatch::hk_inspect_process_add_top_level_object(Ptr, u32, u32, u32) -> u32),
entry!(0x00dd_b3a0,hkinspectprocess_service::hk_inspect_process_init(Ptr)),
entry!(0x00dd_b450,hkinspectprocess_dispatch::find_member_item(u32, u32, u32, u32, u32) -> u32),
entry!(0x00dd_b550,hkinspectprocess_dispatch::hk_inspect_process_remove_top_level_object(Ptr, u32) -> u32),
entry!(0x00dd_b670,hkinspectprocess_service::the_constructor_registers_with_the_context_and_the_destructor_undoes_it(Ptr)),
entry!(0x00dd_b770,hkinspectprocess_dispatch::hk_inspect_process_write_object(Ptr, u32, u32, u32, u32) -> u32),
entry!(0x00dd_ba20,hkinspectprocess_service::hk_inspect_process_step(Ptr, u32)),
entry!(0x00dd_bae0,hkinspectprocess_link::hk_inspect_process_consume_command(Ptr, u8)),
entry!(0x00df_3210,hkkdtreebuilder_dispatch::eight_vectors_are_zeroed(u32) -> u32),
entry!(0x00df_3250,hkkdtreebuilder_link::the_leading_zero_trick_counts_sixteen_bit_zeros(u32) -> u32),
entry!(0x00df_3330,hkkdtreebuilder_dispatch::entries_are_set_and_vectors_copied_ov3(u32, u32, u32, u32, u32, i32) -> u32),
entry!(0x00df_33b0,hkkdtreebuilder_link::entries_are_split_at_the_mean_of_their_middles(u32, i32, i32, u32, u32, u32) -> u32),
entry!(0x00df_37b0,hkkdtreebuilder_tree_partitions::hk_kd_tree_builder_split_tree_building(u32, u32, i32, i32, u32, u32, u32)),
entry!(0x00df_4ec0,hkkdtreebuilder_tree_partitions::split_tree_entries(u32, i32, i32, u32, u32, u32, u32, u32) -> u32),
entry!(0x00df_56a0,hkkdtreebuilder_tree_partitions::hk_kd_tree_builder_build_tree_recursive(u32, u32, u32, u32, u32) -> i32),
entry!(0x00df_65d0,hklocalframe_geometry::hk_simple_localframe_get_nearby_frames(Ptr, Ptr, f32, Ptr)),
entry!(0x00df_66a0,hklocalframe_dispatch::the_world_transform_multiplies_the_parents_by_the_local_one(Ptr, Ptr)),
entry!(0x00df_6710,hklocalframe_sdk::the_world_position_applies_each_ancestors_transform(Ptr, Ptr)),
entry!(0x00df_67d0,hklocalframe_dispatch::the_destructor_body_releases_the_children_group_and_storage(Ptr)),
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
