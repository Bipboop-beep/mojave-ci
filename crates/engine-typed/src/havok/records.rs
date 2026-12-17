//! Access to named record fields.

use engine_core::{entry, AbiFn, Engine, Ptr};

engine_core::layout! {
    struct HkDataArrayNative: 0x2c {
        0x14 count: u32,
        0x24 element_type: u32,
    }
    struct HkSystemMemoryBlockServer: 0x14 {
        0xc m_memoryLimit: u32,
    }
    struct HkgpConvexHull: 0x14 {
        0x8 implementation: Ptr,
    }
    pub struct HkpMultiSphereShape: 0xa0 {
        0x10 m_numSpheres: i32,
    }
}

// Typed from 00d2a5f0
pub fn hkp_multi_sphere_shape_get_num_collision_spheres_impl(e: &mut Engine, this: Ptr) -> i32 {
    e.get(this.cast(), HkpMultiSphereShape::m_numSpheres)
}

// Typed from 00d60490
pub fn hk_system_memory_block_server_get_memory_limit(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), HkSystemMemoryBlockServer::m_memoryLimit)
}

// Typed from 00d74e00
pub fn get_hkgp_convex_hull_implementation(e: &mut Engine, this: Ptr) -> Ptr {
    e.get(this.cast(), HkgpConvexHull::implementation)
}

// Typed from 00dbbc00
pub fn get_hk_data_array_native_element_type(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), HkDataArrayNative::element_type)
}

// Typed from 00dbbc10
pub fn get_hk_data_array_native_count(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), HkDataArrayNative::count)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00d2_a5f0, hkp_multi_sphere_shape_get_num_collision_spheres_impl(Ptr) -> i32),
        entry!(0x00d6_0490, hk_system_memory_block_server_get_memory_limit(Ptr) -> u32),
        entry!(0x00d7_4e00, get_hkgp_convex_hull_implementation(Ptr) -> Ptr),
        entry!(0x00db_bc00, get_hk_data_array_native_element_type(Ptr) -> u32),
        entry!(0x00db_bc10, get_hk_data_array_native_count(Ptr) -> u32),
    ]
}
