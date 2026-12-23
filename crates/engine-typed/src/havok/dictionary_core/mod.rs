//! Havok dictionary core in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkdataobjectdict_dictionary;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00dc_7de0,hkdataobjectdict_dictionary::hk_data_array_dict_create(u32, u32, u32) -> u32),
        entry!(
            0x00dc_8f20,
            hkdataobjectdict_dictionary::clear_class_name(u32, u32, u32)
        ),
    ]
}
