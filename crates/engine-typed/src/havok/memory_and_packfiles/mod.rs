//! Havok memory and packfiles in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkmemorysystem_dispatch;
pub mod hkmemorysystem_link;
pub mod hkmemutil_dispatch_memory;
pub mod hkmemutil_query;
pub mod hkmonitorstream_service;
pub mod hknativepackfileutils_dispatch;
pub mod hknativepackfileutils_link;
pub mod hknativepackfileutils_packfile_records;
pub mod hkoarchive_callback;
pub mod hkobjectcopier_agent;
pub mod hkobjectcopier_scene;
pub mod hkobjectserialize_link;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00cb_0e50,
            hkmonitorstream_service::hk_monitor_stream_resize(Ptr, i32)
        ),
        entry!(
            0x00cb_c000,
            hkmemorysystem_dispatch::print_detailed_statistics(Ptr, u32, u32, u32)
        ),
        entry!(
            0x00cb_c220,
            hkmemorysystem_link::hk_memory_system_print_statistics(u32, Ptr)
        ),
        entry!(
            0x00d2_caf0,
            hkmemutil_dispatch_memory::copy_words_backward(u32, u32, u32)
        ),
        entry!(
            0x00d2_cb20,
            hkmemutil_dispatch_memory::copy_halfwords_backward(u32, u32, u32)
        ),
        entry!(
            0x00d2_cb70,
            hkmemutil_query::backward_copy_overlaps_correctly_at_every_unit_size(u32, u32, u32)
        ),
        entry!(0x00d6_05b0,hkoarchive_callback::hk_oarchive_write8(Ptr, u8) -> u32),
        entry!(0x00d6_05d0,hkoarchive_callback::writes_the_low_byte(Ptr, u8) -> u32),
        entry!(0x00dc_0640,hknativepackfileutils_link::hk_native_packfile_utils_validate_packfile_header(u32, u32) -> u32),
        entry!(0x00dc_07d0,hknativepackfileutils_packfile_records::measure_packfile_sections(Ptr, u32) -> u32),
        entry!(
            0x00dc_08f0,
            hknativepackfileutils_dispatch::hk_native_packfile_utils_get_imports_exports(
                Ptr, u32, u32
            )
        ),
        entry!(0x00dc_0940,hknativepackfileutils_dispatch::hk_native_packfile_utils_load(Ptr, u32, Ptr, i32, u32) -> u32),
        entry!(0x00dc_0cd0,hknativepackfileutils_link::hk_native_packfile_utils_load_ov2(Ptr, u32, u32) -> Ptr),
        entry!(
            0x00dc_0de0,
            hknativepackfileutils_dispatch::hk_native_packfile_utils_unload(Ptr, u32)
        ),
        entry!(0x00e0_3120,hkobjectcopier_scene::constructor_and_destructor(Ptr, Ptr, Ptr, u32) -> Ptr),
        entry!(
            0x00e0_3170,
            hkobjectcopier_agent::write_pod_array(u32, i32, u32, Ptr, Ptr)
        ),
        entry!(0x00e0_3240,hkobjectcopier_scene::apply_defaults_for(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x00e0_3360, hkobjectcopier_agent::pad_up(u32, Ptr)),
        entry!(0x00e0_3460, hkobjectcopier_agent::write_zero(Ptr, Ptr, Ptr)),
        entry!(0x00e0_36b0,hkobjectcopier_agent::save_body(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(
            0x00e0_3ea0,
            hkobjectcopier_agent::save_extras(Ptr, Ptr, Ptr, Ptr, Ptr, u32, Ptr, u32)
        ),
        entry!(
            0x00e0_4a00,
            hkobjectcopier_scene::hk_relocation_info_add_global(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00e0_b850,hkobjectserialize_link::write_data(u32, Ptr, u32, u32, u32, u32, u32, u32, u32) -> i32),
        entry!(0x00e0_ba10,hkobjectserialize_link::read_object(Ptr, Ptr, Ptr, Ptr, Ptr) -> u64),
        entry!(0x00e0_bd40,hkobjectserialize_link::write_object(u32, u32, u32, u32, u32, u32, Ptr) -> i32),
    ]
}
