//! Havok strings and transforms functions in FalloutNV.exe 1.4.0.525.
use self::hkstringptr_formatted_text::format_string;
use engine_core::prelude::*;
pub mod hkstringmap_dispatch;
pub mod hkstringmap_native_data;
pub mod hkstringmap_record;
pub mod hkstringptr_formatted_text;
pub mod hkstructurelayout_class_layout;
pub mod hkswepttransform_vector;
pub mod hkswepttransformutil_dispatch;
pub mod hkswepttransformutil_link;
pub mod hkswepttransformutil_manifold;
pub mod hkswepttransformutil_motion_freeze;
pub mod hkswepttransformutil_sdk;
pub mod hksystemclock_object;
pub mod hksystemclock_sdk;
pub mod hktagfilereader_sdk;
pub mod hkthreadmemory_dispatch;
pub mod hkthreadmemory_service;
pub mod hkthreadmemory_spatial;
pub mod hkthreadmemory_thread_cache;
pub mod hktreebundleraycastutil_group;
pub mod hkunionfind_link;
pub mod hkvector4_conversion;
pub mod hkvector4_dispatch;
pub mod hkvector4_map_storage;
pub mod hkversionreporter_scene;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c7_f4a0,hkvector4_dispatch::the_finite_check_stops_at_the_first_infinity_or_nan(Ptr, i32, Ptr)),
entry!(0x00c7_f520,hkvector4_map_storage::hk_vector4_is_normalized3(Ptr, Ptr, f32) -> Ptr),
entry!(0x00c7_f5b0,hkvector4_map_storage::check_unit_vector(Ptr, Ptr, f32) -> Ptr),
entry!(0x00c7_f840,hkvector4_conversion::undoes_the_transform_of(Ptr, Ptr, Ptr)),
(0x00cb_0c70, format_string as AbiFn),
entry!(0x00cf_14a0,hkswepttransformutil_sdk::hk_swept_transform_util_set_centre_of_rotation_local(Ptr, Ptr)),
entry!(0x00cf_1510,hkswepttransformutil_link::hk_swept_transform_util_lerp2(Ptr, f32, Ptr)),
entry!(0x00cf_1710,hkswepttransformutil_manifold::hk_swept_transform_util_lerp2_ha(Ptr, f32, f32, Ptr)),
entry!(0x00cf_1920,hkswepttransformutil_manifold::interpolate_by_fraction(Ptr, f32, Ptr)),
entry!(0x00cf_1b10,hkswepttransformutil_link::hk_swept_transform_util_back_step_motion_state(f32, Ptr)),
entry!(0x00cf_1d50,hkswepttransformutil_motion_freeze::hk_swept_transform_util_freeze_motion_state(f32, u32)),
entry!(0x00cf_1f80,hkswepttransformutil_dispatch::hk_swept_transform_util_warp_to(Ptr, Ptr, Ptr)),
entry!(0x00cf_2020,hkswepttransformutil_sdk::hk_swept_transform_util_warp_to_ov2(Ptr, Ptr)),
entry!(0x00cf_22d0,hkswepttransform_vector::hk_swept_transform_approx_transform_at(Ptr, f32, Ptr)),
entry!(0x00d2_82c0,hkunionfind_link::hk_union_find_reindex(Ptr, Ptr, u32, Ptr)),
entry!(0x00d2_c030,hkthreadmemory_spatial::hk_thread_memory_block_alloc_batch(Ptr, Ptr, i32, i32)),
entry!(0x00d2_c090,hkthreadmemory_spatial::hk_thread_memory_block_free_batch(Ptr, Ptr, i32, i32)),
entry!(0x00d2_c100,hkthreadmemory_dispatch::the_tables_are_filled_from_the_sizes(Ptr)),
entry!(0x00d2_c450,hkthreadmemory_thread_cache::hk_thread_memory_on_row_full(Ptr, i32, u32)),
entry!(0x00d2_c520,hkthreadmemory_spatial::the_row_emptier_pops_blocks_and_stores_a_null_for_a_null_head(Ptr, i32)),
entry!(0x00d2_c5a0,hkthreadmemory_thread_cache::hk_thread_memory_block_alloc(Ptr, i32) -> u32),
entry!(0x00d2_c600,hkthreadmemory_thread_cache::hk_thread_memory_block_free(Ptr, u32, i32)),
entry!(0x00d2_c680,hkthreadmemory_spatial::hk_thread_memory_get_allocated_size(Ptr, u32, i32) -> u32),
entry!(0x00d2_c720,hkthreadmemory_service::hk_thread_memory_hk_thread_memory(Ptr) -> Ptr),
entry!(0x00d2_c7a0,hkthreadmemory_thread_cache::hk_thread_memory_release_cached_memory(Ptr)),
entry!(0x00d6_1290,hkversionreporter_scene::hk_version_reporter_send_version_information(Ptr) -> u32),
entry!(0x00d8_7410,hkstringmap_dispatch::hk_cached_hash_map_get_iterator(Ptr<HkCachedHashMap>) -> i32),
entry!(0x00d8_7480,hkstringmap_dispatch::hk_cached_hash_map_get_next(Ptr<HkCachedHashMap>, i32) -> i32),
entry!(0x00d8_74d0,hkstringmap_native_data::hk_cached_hash_map_insert(Ptr<HkCachedHashMap>, Ptr, u32)),
entry!(0x00d8_7580,hkstringmap_native_data::find_existing_string(Ptr<HkCachedHashMap>, Ptr) -> i32),
entry!(0x00d8_76a0,hkstringmap_native_data::erase_and_relocate(Ptr<HkCachedHashMap>, u32)),
entry!(0x00d8_7760,hkstringmap_record::hk_cached_hash_map_clear(Ptr<HkCachedHashMap>)),
entry!(0x00d8_7860,hkstringmap_native_data::expand_string_table(Ptr<HkCachedHashMap>, i32)),
entry!(0x00dc_1690,hkstructurelayout_class_layout::compute_member_size(Ptr, Ptr, u32) -> u32),
entry!(0x00dc_1850,hkstructurelayout_class_layout::get_layout_alignment(Ptr, u32, i32) -> i32),
entry!(0x00dc_1960,hkstructurelayout_class_layout::retarget_class_inplace(Ptr, Ptr, Ptr, u32)),
entry!(0x00dc_ca60,hktagfilereader_sdk::hk_tagfile_reader_detect_format(u32, u32) -> u32),
entry!(0x00dd_8e00,hksystemclock_sdk::hk_windows_system_clock_get_tick_counter(Ptr) -> u64),
entry!(0x00dd_8e20,hksystemclock_object::hk_windows_system_clock_get_ticks_per_second(Ptr) -> u64),
entry!(0x00e2_9a10,hktreebundleraycastutil_group::the_bundle_writer_makes_single_and_group_records(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00e2_9b80,hktreebundleraycastutil_group::hk_tree_bundle_ray_cast_util_split_to_octant(Ptr, Ptr, i32, Ptr, Ptr, Ptr, Ptr)),
entry!(0x00e2_9cd0,hktreebundleraycastutil_group::the_indexed_builder_bundles_alike_rays(Ptr, i32, Ptr, Ptr, u32, f32, f32, u32, u32, u32, u32, u32)),
entry!(0x00e2_a010,hktreebundleraycastutil_group::the_octant_builder_takes_only_the_rays_of_its_octant(i32, Ptr, Ptr, i32, f32, f32, u32, u32, u32, u32, u32)),
entry!(0x00e2_a390,hktreebundleraycastutil_group::hk_tree_bundle_ray_cast_util_start_world_ray_cast_with_auto_bundle_jobs(u32, u32, u32, f32, f32, Ptr, u32, Ptr, u32, bool)),
]
}

crate::image! {
    pub struct HkCachedHashMap / HkCachedHashMapImage: 0x10 {
        0x00 m_elem: u32,
        0x04 m_numElems: i32,
        0x08 m_hashMod: i32,
        0xc reserved_c: [u8; 4],
    }
}
