//! Havok convex hull geometry in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkgpconvexhull_forward;
pub mod hkgpconvexhull_hull_order;
pub mod hkgpconvexhull_link;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00d7_a420,
            hkgpconvexhull_hull_order::sort_node_pointers(u32, i32, i32, Ptr)
        ),
        entry!(
            0x00d7_aaf0,
            hkgpconvexhull_hull_order::sort_by_distance(u32, i32, i32, Ptr)
        ),
        entry!(
            0x00d7_adb0,
            hkgpconvexhull_forward::hk_geometry_processing_pool_allocator_vertex_release(Ptr, u32)
        ),
        entry!(
            0x00d7_aea0,
            hkgpconvexhull_forward::pool_release_counts_down_and_frees_an_empty_block_3(Ptr, u32)
        ),
        entry!(
            0x00d7_af90,
            hkgpconvexhull_hull_order::sort_grid_records(u32, i32, i32, u32)
        ),
        entry!(
            0x00d7_b160,
            hkgpconvexhull_hull_order::sort_weights(u32, i32, i32, u32)
        ),
        entry!(
            0x00d7_b270,
            hkgpconvexhull_hull_order::sort_scores(u32, i32, i32, u32)
        ),
        entry!(
            0x00d7_b330,
            hkgpconvexhull_hull_order::contains_hull_point(
                Ptr<HkgpConvexHullImpl>,
                Ptr,
                u8,
                f32,
            ) -> bool
        ),
        entry!(
            0x00d7_c200,
            hkgpconvexhull_forward::pool_clearing_frees_the_blocks_and_forgets_the_items_1(Ptr)
        ),
        entry!(
            0x00d7_c250,
            hkgpconvexhull_forward::pool_clearing_frees_the_blocks_and_forgets_the_items_2(Ptr)
        ),
        entry!(0x00d7_c2a0,hkgpconvexhull_link::hk_geometry_processing_pool_allocator_vertex_allocate_new_pool(Ptr) -> u32),
        entry!(0x00d7_c340,hkgpconvexhull_link::hk_geometry_processing_pool_allocator_triangle_allocate_new_pool(Ptr) -> u32),
        entry!(
            0x00d7_c850,
            hkgpconvexhull_forward::pool_destruction_also_frees_the_block_list_1(Ptr)
        ),
        entry!(
            0x00d7_c8d0,
            hkgpconvexhull_forward::pool_destruction_also_frees_the_block_list_2(Ptr)
        ),
    ]
}

pub use super::convex_hulls::HkgpConvexHullImpl;

use crate::havok::animation_and_bounds::quiet as quiet_bits;

use crate::havok::triangle_and_weapon_shapes::quiet;
