//! Entity lifecycle in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpentity_dispatch;
pub mod hkpentity_sdk;
pub mod hkpentity_service;
pub mod hkpentity_state;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c9_bff0,hkpentity_sdk::hkp_entity_is_active(Ptr, Ptr) -> Ptr),
entry!(0x00c9_c0f0,hkpentity_state::listener_removal_nulls_the_first_match_or_the_element_before_the_data(Ptr, u32)),
entry!(0x00c9_c140,hkpentity_dispatch::listener_removal_nulls_the_first_match_or_the_element_before_the_data(Ptr, u32)),
entry!(0x00c9_c240,hkpentity_sdk::hkp_entity_deactivate(Ptr)),
entry!(0x00c9_c540,hkpentity_sdk::listener_arrays_reuse_null_entries_and_grow_when_full(Ptr, u32)),
entry!(0x00c9_c5b0,hkpentity_sdk::listener_add_makes_the_block_and_reuses_null_entries(Ptr, u32)),
entry!(0x00c9_c670,hkpentity_sdk::listener_remove_writes_before_the_data_when_absent(Ptr, u32)),
entry!(0x00c9_c700,hkpentity_state::listener_arrays_reuse_null_entries_and_grow_when_full(Ptr, u32)),
entry!(0x00c9_c7c0,hkpentity_service::constraints_are_copied_into_the_array_masters_first(Ptr, u32)),
entry!(0x00c9_c860,hkpentity_service::hkp_entity_sort_constraints_slaves_deterministically(Ptr)),
entry!(0x00c9_c8f0,hkpentity_service::hkp_entity_deallocate_internal_arrays(Ptr)),
entry!(0x00c9_d250,hkpentity_dispatch::hk_algorithm_quick_sort_recursive_cmp_less_constraint(u32, i32, i32, u32)),
]
}
