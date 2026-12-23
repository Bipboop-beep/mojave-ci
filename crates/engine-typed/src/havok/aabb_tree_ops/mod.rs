//! Havok aabb tree ops in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkaabbtree_movement;
pub mod hkaabbtree_scene;
pub mod hkaabbtree_tree;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00d9_a520,
            hkaabbtree_tree::wide_partition_swaps_misplaced_primitives(
                Ptr, Ptr, Ptr, i32, i32, Ptr, Ptr, Ptr, Ptr
            )
        ),
        entry!(
            0x00d9_a850,
            hkaabbtree_movement::narrow_partition_uses_the_low_word_of_start_and_swaps(
                Ptr, Ptr, Ptr, u32, i32, Ptr, Ptr, Ptr, Ptr
            )
        ),
        entry!(
            0x00d9_afe0,
            hkaabbtree_tree::wide_leaf_joins_a_root_leaf_under_a_new_root(Ptr, u32, u32, u32)
        ),
        entry!(0x00d9_b240,hkaabbtree_tree::wide_remove_leaf_replaces_the_parent_by_the_sibling(Ptr, u32, Ptr) -> u32),
        entry!(
            0x00d9_b580,
            hkaabbtree_tree::hk_aabb_tree_aabb16_add_leaf_internal(Ptr, u32, u32, u32)
        ),
        entry!(0x00d9_bb50,hkaabbtree_tree::narrow_remove_leaf_replaces_the_parent_by_the_sibling(Ptr, u32, Ptr) -> u32),
        entry!(
            0x00d9_bf30,
            hkaabbtree_tree::hk_aabb_tree_aabb16_node_manager_reserve(Ptr, u32, Ptr, Ptr)
        ),
        entry!(
            0x00d9_c110,
            hkaabbtree_movement::hk_aabb_tree_aabb_uint_construct(Ptr)
        ),
        entry!(0x00d9_c180,hkaabbtree_scene::narrow_constructor_answers_this(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00d9_c210,hkaabbtree_tree::hk_aabb_tree_aabb16_node_manager_push_back(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d9_c280,hkaabbtree_tree::hk_aabb_tree_aabb16_node_manager_new_node(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(
            0x00d9_c360,
            hkaabbtree_tree::walks_leave_the_tree_alone_and_ignore_a_null_start(Ptr, u32, u32)
        ),
        entry!(
            0x00d9_c450,
            hkaabbtree_tree::wide_manager_reserve_adds_nodes_and_refreshes_the_root(
                Ptr, i32, Ptr, Ptr
            )
        ),
        entry!(
            0x00d9_c520,
            hkaabbtree_tree::walks_leave_the_tree_alone_and_ignore_a_null_start_ov2(Ptr, u32, u32)
        ),
        entry!(0x00d9_c610,hkaabbtree_tree::hk_aabb_tree_aabb16_add(Ptr, Ptr, u32) -> u16),
        entry!(
            0x00d9_c840,
            hkaabbtree_tree::narrow_core_can_reuse_the_nodes_named_in_the_output_array(
                Ptr, Ptr, Ptr, i32, u32, Ptr, bool
            )
        ),
        entry!(0x00d9_cd80,hkaabbtree_tree::wide_push_back_copies_the_whole_node(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d9_ce00,hkaabbtree_tree::wide_new_node_returns_the_node_and_its_index(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(
            0x00d9_ce50,
            hkaabbtree_tree::hk_aabb_tree_aabb16_build(Ptr, Ptr, Ptr, i32, Ptr)
        ),
        entry!(
            0x00d9_d1c0,
            hkaabbtree_tree::wide_core_can_reuse_the_nodes_named_in_the_output_array(
                Ptr, Ptr, Ptr, i32, u32, Ptr, bool
            )
        ),
        entry!(
            0x00d9_d650,
            hkaabbtree_tree::hk_aabb_tree_aabb_uint_build(Ptr, Ptr, Ptr, i32, Ptr)
        ),
    ]
}
