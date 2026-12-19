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

pub use super::object_patches::ClassMap;

pub use super::object_patches::HkDataArrayNative;

pub use super::object_patches::HkDataClassNative;

pub use super::object_patches::HkDataObjectNative;

pub use super::object_patches::HkDataWorldNative;
