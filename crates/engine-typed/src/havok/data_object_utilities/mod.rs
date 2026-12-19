//! Havok data object utilities in FalloutNV.exe 1.4.0.525.
use crate::havok::object_patches::HkMapBase;
use engine_core::prelude::*;
pub mod hkdataobjectutil_agent;
pub mod hkdataobjectutil_callback;
pub mod hkdataobjectutil_dispatch;
pub mod hkdataobjectutil_geometry;
pub mod hkdataobjectutil_link;
pub mod hkdataobjectutil_query;
pub mod hkdataobjectutil_traversal;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00dc_35e0,
            hkdataobjectutil_dispatch::the_first_used_slot_is_found_from_the_start(
                Ptr<HkMapBase>,
            )
                -> i32
        ),
        entry!(
            0x00dc_3740,
            hkdataobjectutil_link::the_large_map_holds_two_value_words(
                Ptr<HkMapBase>,
                Ptr,
                u32,
                u32,
                u32,
                u32,
            )
        ),
        entry!(
            0x00dc_37f0,
            hkdataobjectutil_traversal::cloner_copy_simple_value_array_value(
                Ptr<Cloner>,
                u32,
                u32,
                Ptr,
            )
        ),
        entry!(
            0x00dc_38f0,
            hkdataobjectutil_query::the_small_map_inserts_looks_up_clears_and_resizes(
                Ptr<HkMapBase>,
            )
        ),
        entry!(
            0x00dc_4430,
            hkdataobjectutil_geometry::copier_find_or_copy(Ptr<Copier>, Ptr, Ptr, u32)
        ),
        entry!(
            0x00dc_4a80,
            hkdataobjectutil_callback::copier_fill_native_simple_member_array_value(
                Ptr<Copier>,
                u32,
                u32,
                Ptr,
                u32,
                u32,
            )
                -> u32
        ),
        entry!(
            0x00dc_4fa0,
            hkdataobjectutil_callback::copier_fill_native_simple_member_object_value(
                Ptr<Copier>,
                u32,
                u32,
                Ptr,
                u32,
                u32,
            )
                -> u32
        ),
        entry!(
            0x00dc_5ab0,
            hkdataobjectutil_agent::cloner_copy_simple_value_object_value(
                Ptr<Cloner>,
                u32,
                u32,
                Ptr,
            )
        ),
    ]
}

crate::image! {
    pub struct Cloner / ClonerImage: 0x14 {
        0x00 destination: Ptr = u32,
        0x04 source: Ptr = u32,
        0x08 objects: Inline<HkMapBase> = [u8; 12],
    }
}

crate::image! {
    pub struct Copier / CopierImage: 0x30 {
        0x00 registry: Ptr = u32,
        0x04 packfile: Ptr = u32,
        0x08 flag: u32,
        0x0c native_references: Inline<HkMapBase> = [u8; 12],
        0x18 objects: Inline<HkMapBase> = [u8; 12],
        0x24 in_progress: Inline<HkArrayBase> = [u8; 12],
    }
}

crate::image! {
    pub struct HkArrayBase / HkArrayBaseImage: 0xC {
        0x00 m_data: Ptr = u32,
        0x04 m_size: i32,
        0x08 m_capacityAndFlags: u32,
    }
}
