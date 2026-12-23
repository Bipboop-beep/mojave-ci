//! Havok dictionary operations in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkdataobjectdict_dictionary;
pub mod hkdataobjectdict_sdk;
pub mod hkdataobjectdict_service;
pub mod hkdataobjectdict_world;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00dc_a3c0,
            hkdataobjectdict_world::int_array_implementation_set_all_ov3(u32, u32, i32)
        ),
        entry!(
            0x00dc_a6b0,
            hkdataobjectdict_world::cstring_array_implementation_destruct(u32)
        ),
        entry!(
            0x00dc_a890,
            hkdataobjectdict_dictionary::remove_empty_class_tree(u32, u32)
        ),
        entry!(
            0x00dc_aaf0,
            hkdataobjectdict_dictionary::reparent_class(u32, u32, u32)
        ),
        entry!(
            0x00dc_ab50,
            hkdataobjectdict_dictionary::object_tracker_retract_casted_object(u32, u32, u32)
        ),
        entry!(
            0x00dc_b1c0,
            hkdataobjectdict_service::struct_array_implementation_set_object(u32, i32, u32)
        ),
        entry!(
            0x00dc_b280,
            hkdataobjectdict_sdk::struct_array_implementation_set_size(u32, i32)
        ),
    ]
}
