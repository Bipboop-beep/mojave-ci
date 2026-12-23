//! Havok convex hull setup in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkgpconvexhull_group;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00d7_56a0,
        hkgpconvexhull_group::picks_the_row_of_the_largest_reciprocal(Ptr<HkgpConvexHull>, Ptr)
    )]
}

pub use super::convex_hulls::HkgpConvexHull;

pub use super::convex_hulls::HkgpConvexHullImpl;
