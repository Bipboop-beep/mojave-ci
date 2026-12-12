use super::check_object;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::havok::{records, HAVOK};

#[test]
fn object_from_00d2a5f0() {
    check_object(Diff::new(entry!(0x00d2_a5f0, records::hkp_multi_sphere_shape_get_num_collision_spheres_impl(Ptr) -> i32)).family(&HAVOK), 1, 0, 0x10, false);
    check_object(Diff::new(entry!(0x00d6_0490, records::hk_system_memory_block_server_get_memory_limit(Ptr) -> u32)).family(&HAVOK), 1, 0, 0xc, false);
    check_object(
        Diff::new(entry!(0x00d7_4e00, records::get_hkgp_convex_hull_implementation(Ptr) -> Ptr))
            .family(&HAVOK),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x00db_bc00, records::get_hk_data_array_native_element_type(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        0x24,
        false,
    );
    check_object(
        Diff::new(entry!(0x00db_bc10, records::get_hk_data_array_native_count(Ptr) -> u32))
            .family(&HAVOK),
        1,
        0,
        0x14,
        false,
    );
}
