use super::check_destroy;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::havok::{destroy, HAVOK};

#[test]
fn destroy_from_00c6c410() {
    check_destroy(Diff::new(entry!(0x00c6_c410, destroy::bhk_ni_collision_object_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK), 0x00c6_c290);
    check_destroy(Diff::new(entry!(0x00c7_a570, destroy::ni_t_map_pose_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK), 0x00c7_5d90);
    check_destroy(Diff::new(entry!(0x00c7_a590, destroy::ni_t_map_ragdoll_share_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK), 0x00c7_5ed0);
    check_destroy(Diff::new(entry!(0x00c7_a5b0, destroy::ni_t_map_ni_av_object_short_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK), 0x00c7_5fa0);
    check_destroy(Diff::new(entry!(0x00c7_a690, destroy::bs_simple_array_bone_transf_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK), 0x00c7_a630);
    check_destroy(Diff::new(entry!(0x00c7_a6e0, destroy::bs_simple_array_bhk_skeleton_bone_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK), 0x00c7_a660);
    check_destroy(Diff::new(entry!(0x00ca_0d70, destroy::bs_simple_array_constrained_system_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK), 0x00ca_0d40);
    check_destroy(Diff::new(entry!(0x00cb_a030, destroy::bhk_cinfo_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK), 0x00cb_9fd0);
    check_destroy(Diff::new(entry!(0x00cb_a080, destroy::bhk_type_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK), 0x00cb_a000);
    check_destroy(
        Diff::new(
            entry!(0x00cb_c8b0, destroy::ni_t_map_base_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        )
        .family(&HAVOK),
        0x00cb_c720,
    );
    check_destroy(
        Diff::new(
            entry!(0x00cb_d4e0, destroy::ni_t_map_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        )
        .family(&HAVOK),
        0x00cb_c740,
    );
    check_destroy(Diff::new(entry!(0x00cc_9dd0, destroy::bhk_mopp_bv_tree_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK), 0x00cc_9c60);
}
