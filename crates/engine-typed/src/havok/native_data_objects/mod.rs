//! Havok native data objects in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkdataobjectnative_dispatch;
pub mod hkdataobjectnative_native_data;
pub mod hkdataobjectnative_query;
pub mod hkdataobjectnative_service;
pub mod hkdataobjectnative_state;
pub mod hkdataobjectnative_variant;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00db_b140,hkdataobjectnative_dispatch::get_variant_with_most_derived_class(u32, u32, u32, u32) -> u64),
        entry!(
            0x00db_b680,
            hkdataobjectnative_service::hk_data_world_native_new_object(
                Ptr<HkDataWorldNative>,
                Ptr,
            ) -> u32
        ),
        entry!(
            0x00db_b940,
            hkdataobjectnative_state::hk_data_class_native_get_parent(
                Ptr<HkDataClassNative>,
            ) -> u32
        ),
        entry!(
            0x00db_ba50,
            hkdataobjectnative_state::hk_data_object_native_get_handle(
                Ptr<HkDataObjectNative>,
                Ptr,
            ) -> Ptr
        ),
        entry!(
            0x00db_ba80,
            hkdataobjectnative_state::hk_data_object_native_get_class(
                Ptr<HkDataObjectNative>,
            ) -> u32
        ),
        entry!(
            0x00db_bb90,
            hkdataobjectnative_query::hk_data_array_native_constructor(
                Ptr<HkDataArrayNative>,
                Ptr<HkDataWorldNative>,
                Ptr,
                u32,
                u32,
                u32,
                Ptr,
                u32,
            )
                -> Ptr<HkDataArrayNative>
        ),
        entry!(
            0x00db_bc20,
            hkdataobjectnative_state::hk_data_array_native_get_class(Ptr<HkDataArrayNative>) -> u32
        ),
        entry!(
            0x00db_bcf0,
            hkdataobjectnative_native_data::hk_data_array_native_as_int(
                Ptr<HkDataArrayNative>,
                u32,
            ) -> u32
        ),
        entry!(
            0x00db_be80,
            hkdataobjectnative_dispatch::hk_data_class_native_fill_member_info(
                Ptr<HkDataClassNative>,
                u32,
                u32,
            ) -> u32
        ),
        entry!(
            0x00db_c000,
            hkdataobjectnative_variant::hk_data_array_native_as_object(
                Ptr<HkDataArrayNative>,
                u32,
            ) -> u32
        ),
        entry!(
            0x00db_c150,
            hkdataobjectnative_variant::hk_data_object_native_as_array(
                Ptr<HkDataObjectNative>,
                u32,
            )
                -> Ptr<HkDataArrayNative>
        ),
        entry!(
            0x00db_c310,
            hkdataobjectnative_native_data::hk_data_object_native_as_string(
                Ptr<HkDataObjectNative>,
                u32,
            ) -> u32
        ),
        entry!(
            0x00db_c370,
            hkdataobjectnative_native_data::hk_data_object_native_as_int(
                Ptr<HkDataObjectNative>,
                u32,
            ) -> u64
        ),
        entry!(
            0x00db_c4d0,
            hkdataobjectnative_variant::hk_data_object_native_as_object(
                Ptr<HkDataObjectNative>,
                u32,
            ) -> u32
        ),
        entry!(
            0x00db_c5c0,
            hkdataobjectnative_native_data::hk_data_object_native_as_real(
                Ptr<HkDataObjectNative>,
                u32,
            ) -> f32
        ),
    ]
}

crate::image! {
    pub struct ClassMap / ClassMapImage: 0x10 {
        0x0 reserved_0: [u8; 16],
    }
}

crate::image! {
    pub struct HkDataArrayNative / HkDataArrayNativeImage: 0x2c {
        0x0 reserved_0: [u8; 4],
        0x04 memory_size: u16,
        0x06 external_count: u16,
        0x08 reference_count: u32,
        0x0c world: Ptr<HkDataWorldNative> = u32,
        0x10 data: Ptr = u32,
        0x14 count: u32,
        0x18 stride: u32,
        0x1c member_type: u32,
        0x20 class: Ptr = u32,
        0x24 element_type: u32,
        0x28 tuple_size: u32,
    }
}

crate::image! {
    pub struct HkDataClassNative / HkDataClassNativeImage: 0x14 {
        0x0 reserved_0: [u8; 4],
        0x04 memory_size: u16,
        0x06 external_count: u16,
        0x08 reference_count: u32,
        0x0c class: Ptr = u32,
        0x10 world: Ptr<HkDataWorldNative> = u32,
    }
}

crate::image! {
    pub struct HkDataObjectNative / HkDataObjectNativeImage: 0x18 {
        0x0 reserved_0: [u8; 4],
        0x04 memory_size: u16,
        0x06 external_count: u16,
        0x08 reference_count: u32,
        0x0c object: Ptr = u32,
        0x10 class: Ptr = u32,
        0x14 world: Ptr<HkDataWorldNative> = u32,
    }
}

crate::image! {
    pub struct HkDataWorldNative / HkDataWorldNativeImage: 0x28 {
        0x0 reserved_0: [u8; 4],
        0x04 memory_size: u16,
        0x06 reference_count: u16,
        0x08 class_registry: Ptr = u32,
        0x0c instance_registry: Ptr = u32,
        0x10 classes: Inline<ClassMap> = [u8; 16],
        0x20 contents: Ptr = u32,
        0x24 contents_class: Ptr = u32,
    }
}
