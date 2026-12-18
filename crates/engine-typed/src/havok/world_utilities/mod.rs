//! Havok world utilities functions in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpwheelconstraintdata_group;
pub mod hkpwheelconstraintdata_numeric;
pub mod hkpworldagentutil_computation;
pub mod hkpworldagentutil_dispatch;
pub mod hkpworldagentutil_scene;
pub mod hkpworldagentutil_sdk;
pub mod hkpworldconstraintutil_agent;
pub mod hkpworldconstraintutil_sdk;
pub mod hkpworldconstraintutil_service;
pub mod hkpworldlinearcaster_dispatch;
pub mod hkpworldlinearcaster_sdk;
pub mod hkpworldmemoryutil_object;
pub mod hkpworldmemoryviewer_sdk;
pub mod hkpworldobject_sdk;
pub mod hkpworldraycaster_sdk;
pub mod hkpworldsnapshotviewer_group;
pub mod hkpworldviewerbase_sdk;
pub mod hkquaternion_link;
pub mod hkquaternion_query;
pub mod hkquaternion_vector;
pub mod hkradixsort_sdk;
pub mod hkreferencedobject_dispatch;
pub mod hkreferencedobject_sdk;
pub mod hkreferencedobject_world;
pub mod hkrelocationinfo_dispatch;
pub mod hkrootlevelcontainer_sdk;
pub mod hkrotation_state;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c9_03a0,
            hkreferencedobject_dispatch::add_reference_lock_unchecked(Ptr)
        ),
        entry!(
            0x00c9_03b0,
            hkreferencedobject_sdk::remove_reference_lock_unchecked(Ptr)
        ),
        entry!(
            0x00c9_0490,
            hkreferencedobject_dispatch::lock_enter_takes_the_critical_section_once_and_recurses()
        ),
        entry!(
            0x00c9_0510,
            hkreferencedobject_world::add_reference_locks_only_when_enabled_and_not_owner(Ptr)
        ),
        entry!(
            0x00c9_05b0,
            hkreferencedobject_world::remove_reference_destroys_the_last_reference_without_locking(
                Ptr
            )
        ),
        entry!(
            0x00c9_0670,
            hkreferencedobject_world::add_references(Ptr, i32, u32)
        ),
        entry!(0x00cb_24c0,hkquaternion_vector::accepts_unit_quaternions_only(Ptr, Ptr) -> Ptr),
        entry!(
            0x00cb_2550,
            hkquaternion_link::quaternion_from_rotation(Ptr, Ptr)
        ),
        entry!(
            0x00cb_2850,
            hkquaternion_vector::hk_quaternion_set_slerp(Ptr, Ptr, Ptr, f32)
        ),
        entry!(
            0x00cb_2a50,
            hkquaternion_link::hk_quaternion_remove_axis_component(Ptr, Ptr)
        ),
        entry!(
            0x00cb_2ca0,
            hkquaternion_query::hk_quaternion_decompose_rest_axis(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00cb_2e70,hkrotation_state::hk_rotation_is_orthonormal(Ptr, u32, f32) -> u32),
        entry!(
            0x00cb_f950,
            hkpworldraycaster_sdk::hkp_world_ray_caster_cast_ray_group(
                Ptr, Ptr, Ptr, i32, Ptr, u32, u32
            )
        ),
        entry!(
            0x00cb_faa0,
            hkpworldraycaster_sdk::hkp_world_ray_caster_cast_rays_from_single_point(
                Ptr, Ptr, Ptr, u32, Ptr, u32, u32, u32
            )
        ),
        entry!(0x00cc_0e20,hkpworldagentutil_dispatch::hkp_world_agent_util_get_island_from_agent_entry(u32, Ptr, Ptr) -> Ptr),
        entry!(
            0x00cc_0ea0,
            hkpworldagentutil_sdk::hkp_world_agent_util_invalidate_tim(Ptr, u32)
        ),
        entry!(
            0x00cc_0ed0,
            hkpworldagentutil_sdk::hkp_world_agent_util_warp_time(Ptr, f32, f32, u32)
        ),
        entry!(0x00cc_0f40,hkpworldagentutil_scene::hkp_world_agent_util_add_agent(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00cc_10b0,hkpworldagentutil_computation::hkp_world_agent_util_remove_agent(Ptr) -> u32),
        entry!(
            0x00cd_2a50,
            hkpworldobject_sdk::hkp_world_object_remove_property(Ptr, Ptr, u32)
        ),
        entry!(
            0x00cd_2be0,
            hkpworldobject_sdk::hkp_world_object_add_property(Ptr, u32, u32, u32)
        ),
        entry!(0x00cf_ae50,hkpworldlinearcaster_sdk::hkp_world_linear_caster_add_broad_phase_handle(Ptr, u32, u32) -> f32),
        entry!(
            0x00cf_aed0,
            hkpworldlinearcaster_dispatch::hkp_world_linear_caster_linear_cast(
                Ptr, Ptr, Ptr, Ptr, u32, Ptr, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00d0_1bc0,
            hkpworldmemoryutil_object::hkp_world_memory_util_check_memory_for_integration(Ptr)
        ),
        entry!(
            0x00d0_1df0,
            hkpworldmemoryutil_object::hkp_world_memory_util_try_to_recover_from_memory_errors(Ptr)
        ),
        entry!(
            0x00d2_75a0,
            hkpworldconstraintutil_sdk::hkp_world_constraint_util_update_father_of_moved_atom(
                Ptr, u32, u32, u16
            )
        ),
        entry!(0x00d2_7610,hkpworldconstraintutil_sdk::record_search_xors_the_body_words_with_the_body(u32, u32) -> u32),
        entry!(
            0x00d2_7690,
            hkpworldconstraintutil_sdk::hkp_world_constraint_util_remove_and_delete_modifier(
                Ptr, Ptr, u32
            )
        ),
        entry!(0x00d2_77c0,hkpworldconstraintutil_sdk::hkp_world_constraint_util_find_modifier(Ptr, u32) -> u32),
        entry!(
            0x00d2_7820,
            hkpworldconstraintutil_sdk::hkp_world_constraint_util_remove_constraint(Ptr)
        ),
        entry!(
            0x00d2_7960,
            hkpworldconstraintutil_service::hkp_world_constraint_util_add_modifier(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d2_7ac0,
            hkpworldconstraintutil_agent::hkp_world_constraint_util_add_constraint(u32, Ptr)
        ),
        entry!(0x00d4_8080,hkrootlevelcontainer_sdk::hk_root_level_container_find_object_by_type(Ptr, u32, u32) -> u32),
        entry!(0x00d4_8150,hkrootlevelcontainer_sdk::find_by_name_compares_the_element_names(Ptr, u32, u32) -> u32),
        entry!(
            0x00d4_e5c0,
            hkpwheelconstraintdata_numeric::sets_up_the_world_space_data(
                Ptr, u32, u32, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00d4_e960,
            hkpwheelconstraintdata_group::hkp_wheel_constraint_data_set_in_body_space(
                Ptr, u32, u32, u32, u32, u32, u32
            )
        ),
        entry!(0x00d4_eec0,hkpwheelconstraintdata_group::hkp_wheel_constraint_data_is_valid(Ptr, u32) -> u32),
        entry!(0x00d4_f000,hkpwheelconstraintdata_group::stores_the_atom_types(Ptr) -> Ptr),
        entry!(
            0x00d6_3040,
            hkpworldsnapshotviewer_group::hkp_world_snapshot_viewer_step(Ptr, u32)
        ),
        entry!(
            0x00d6_3300,
            hkpworldmemoryviewer_sdk::each_world_entry_goes_to_the_embedded_object(Ptr)
        ),
        entry!(
            0x00d6_3370,
            hkpworldmemoryviewer_sdk::dump_writes_each_world_entry_and_hands_the_stream_data_on(
                Ptr, u32
            )
        ),
        entry!(
            0x00d9_fcf0,
            hkradixsort_sdk::hk_radix_sort_sort16(Ptr, i32, Ptr)
        ),
        entry!(0x00dd_ccb0,hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(Ptr, Ptr) -> Ptr),
        entry!(
            0x00e0_29d0,
            hkrelocationinfo_dispatch::hk_storage_string_map_clear(Ptr)
        ),
    ]
}
