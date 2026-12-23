//! Havok class metadata in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod reflection_havok;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00d4_6cf0,reflection_havok::hk_custom_attributes_get_attribute(Ptr, u32) -> u32),
        entry!(0x00d4_6de0,reflection_havok::hk_class_get_num_interfaces(Ptr) -> i32),
        entry!(0x00d4_6e30,reflection_havok::enum_count(Ptr) -> i32),
        entry!(0x00d4_6e50,reflection_havok::enum_at(Ptr, i32) -> u32),
        entry!(0x00d4_6e90,reflection_havok::enum_named(Ptr, u32) -> u32),
        entry!(0x00d4_6f00,reflection_havok::hk_class_get_num_members(Ptr) -> i32),
        entry!(0x00d4_6f20,reflection_havok::hk_class_get_member(Ptr, i32) -> u32),
        entry!(0x00d4_6f90,reflection_havok::declared_member_named(Ptr, u32) -> u32),
        entry!(0x00d4_6fe0,reflection_havok::hk_class_get_member_by_name(Ptr, u32) -> u32),
        entry!(0x00d4_7030,reflection_havok::hk_class_get_member_index_by_name(Ptr, u32) -> i32),
        entry!(0x00d4_7080,reflection_havok::hk_class_get_declared_member_index_by_name(Ptr, u32) -> i32),
        entry!(0x00d4_70f0,reflection_havok::hk_class_has_vtable(Ptr, Ptr) -> u32),
        entry!(0x00d4_72a0,reflection_havok::initialize_class(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00d4_7300,reflection_havok::declared_enum_named(Ptr, u32) -> u32),
        entry!(
            0x00d4_7490,
            reflection_havok::hk_class_write_signature(Ptr, u32)
        ),
    ]
}
