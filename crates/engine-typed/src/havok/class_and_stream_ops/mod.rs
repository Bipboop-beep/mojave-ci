//! Havok class and stream ops in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkbufferedstreamreader_dispatch;
pub mod hkbufferedstreamreader_service;
pub mod hkbuiltintyperegistry_sdk;
pub mod hkclassenum_group;
pub mod hkclassmember_dispatch;
pub mod hkclassmember_link;
pub mod hkclassmember_service;
pub mod hkclassupdate_dispatch;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00d2_b900,
            hkbufferedstreamreader_dispatch::hk_buffered_stream_reader_prepare_buffer_for_refill(
                Ptr
            )
        ),
        entry!(0x00d2_b990,hkbufferedstreamreader_service::hk_buffered_stream_reader_refill_buffer(Ptr) -> bool),
        entry!(0x00d4_7900,hkbuiltintyperegistry_sdk::hk_type_info_registry_finish_loaded_object(Ptr, u32, u32) -> u32),
        entry!(0x00d4_7940,hkbuiltintyperegistry_sdk::hk_type_info_registry_cleanup_loaded_object(Ptr, u32, u32) -> u32),
        entry!(
            0x00d4_7970,
            hkbuiltintyperegistry_sdk::hk_type_info_registry_merge(Ptr, u32)
        ),
        entry!(
            0x00d4_7ad0,
            hkbuiltintyperegistry_sdk::hk_dynamic_class_name_registry_merge(Ptr, u32)
        ),
        entry!(
            0x00d4_7bb0,
            hkbuiltintyperegistry_sdk::hk_dynamic_class_name_registry_get_classes(Ptr, u32)
        ),
        entry!(
            0x00d4_7ce0,
            hkbuiltintyperegistry_sdk::hk_vtable_class_registry_get_classes(Ptr, u32)
        ),
        entry!(
            0x00d4_7eb0,
            hkbuiltintyperegistry_sdk::hk_dynamic_class_name_registry_merge_ov2(Ptr, u32)
        ),
        entry!(0x00d8_6980,hkclassmember_service::hk_class_member_get_size_in_bytes(Ptr) -> i32),
        entry!(0x00d8_6a90,hkclassmember_dispatch::hk_class_member_get_alignment(Ptr) -> i32),
        entry!(0x00d8_6b80,hkclassmember_link::hk_class_member_get_enum_value(Ptr, Ptr) -> i32),
        entry!(
            0x00db_7570,
            hkclassenum_group::hk_class_enum_get_name_of_value(Ptr<HkClassEnum>, u32, u32) -> u32
        ),
        entry!(
            0x00db_75b0,
            hkclassenum_group::hk_class_enum_get_value_of_name(Ptr<HkClassEnum>, u32, u32) -> u32
        ),
        entry!(
            0x00db_7600,
            hkclassenum_group::hk_class_enum_write_signature(Ptr<HkClassEnum>, u32)
        ),
        entry!(
            0x00db_76f0,
            hkclassenum_group::hk_class_enum_decompose_flags(
                Ptr<HkClassEnum>,
                u32,
                u32,
                u32,
            ) -> bool
        ),
        entry!(
            0x00e0_4af0,
            hkclassupdate_dispatch::walk_members(u32, u32, u32, u32)
        ),
        entry!(
            0x00e0_4bb0,
            hkclassupdate_dispatch::update_class_version1_inplace(u32, u32)
        ),
    ]
}

crate::image! {
    pub struct HkClassEnum / HkClassEnumImage: 0x14 {
        0x00 m_name: Ptr = u32,
        0x04 m_items: Ptr = u32,
        0x08 m_numItems: i32,
        0xc reserved_c: [u8; 8],
    }
}
