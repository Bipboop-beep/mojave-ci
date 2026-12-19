//! Havok geometry mesh ops in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod forwarded_words_streaming;
pub mod hkgpmesh_callback;
pub mod hkgpmesh_scene;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e2_1ce0,hkgpmesh_scene::hkgp_mesh_iconvex_shape_get_max_index(Ptr) -> u32),
        (
            0x00e2_2470,
            forwarded_words_streaming::supporting_vertex as AbiFn,
        ),
        entry!(0x00e2_24d0,hkgpmesh_scene::convex_overlap_impl_check_overlap(Ptr, u32, u32, f32) -> bool),
        entry!(
            0x00e2_2520,
            hkgpmesh_scene::hk_gsk_shape_convert_vertex_ids_to_vertices(Ptr, u32, u32, u32)
        ),
        entry!(
            0x00e2_34e0,
            hkgpmesh_callback::releases_the_blocks_of_a_0xa08_pool(Ptr)
        ),
        entry!(0x00e2_3860, hkgpmesh_callback::destroys_a_0xa08_pool(Ptr)),
        entry!(
            0x00e2_39c0,
            hkgpmesh_callback::releases_the_blocks_of_a_0x288_pool(Ptr)
        ),
        entry!(
            0x00e2_3a10,
            hkgpmesh_callback::releases_the_blocks_of_a_0x488_pool(Ptr)
        ),
        entry!(0x00e2_3c70, hkgpmesh_callback::destroys_a_0x388_pool(Ptr)),
        entry!(0x00e2_3cf0, hkgpmesh_callback::destroys_a_0x288_pool(Ptr)),
        entry!(0x00e2_3d70, hkgpmesh_callback::destroys_a_0x488_pool(Ptr)),
    ]
}
