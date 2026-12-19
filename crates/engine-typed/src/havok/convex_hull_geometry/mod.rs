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

crate::image! {
    pub struct HkgpConvexHullImpl / HkgpConvexHullImplImage: 0x1c0 {
        0x0 reserved_0: [u8; 4],
        0x04 index_argument: f32,
        0x8 reserved_8: [u8; 28],
        0x24 vertex_list: Ptr = u32,
        0x28 vertex_count: i32,
        0x2c reserved_2c: [u8; 40],
        0x54 planes: Ptr = u32,
        0x58 plane_count: i32,
        0x5c reserved_5c: [u8; 332],
        0x1a8 dimensions: i32,
        0x1ac reserved_1ac: [u8; 4],
        0x1b0 report_value: u32,
        0x1b4 mass_properties_valid: bool,
        0x1b5 indices_valid: bool,
        0x1b6 reserved_1b6: [u8; 10],
    }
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
