//! Havok convex hull setup in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkgpconvexhull_group;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00d7_56a0,
        hkgpconvexhull_group::picks_the_row_of_the_largest_reciprocal(Ptr<HkgpConvexHull>, Ptr)
    )]
}

crate::image! {
    pub struct HkgpConvexHull / HkgpConvexHullImage: 0x14 {
        0x0 reserved_0: [u8; 4],
        0x04 memory_size: u16,
        0x06 reference_count: u16,
        0x08 implementation: Ptr<HkgpConvexHullImpl> = u32,
        0x0c extra_word: u32,
        0x10 owned_object: Ptr = u32,
    }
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
