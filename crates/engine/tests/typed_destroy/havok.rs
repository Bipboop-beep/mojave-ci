use super::DestroyDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::havok::{destroy, HAVOK};

#[test]
fn destroy_from_00c6c410() {
    Diff::new(entry!(0x00c6_c410, destroy::bhk_ni_collision_object_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_destroy(0x00c6_c290).run().assert_same();
    Diff::new(entry!(0x00c7_a570, destroy::ni_t_map_pose_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_destroy(0x00c7_5d90).run().assert_same();
    Diff::new(entry!(0x00c7_a590, destroy::ni_t_map_ragdoll_share_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_destroy(0x00c7_5ed0).run().assert_same();
    Diff::new(entry!(0x00c7_a5b0, destroy::ni_t_map_ni_av_object_short_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_destroy(0x00c7_5fa0).run().assert_same();
    Diff::new(entry!(0x00c7_a690, destroy::bs_simple_array_bone_transf_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_destroy(0x00c7_a630).run().assert_same();
    Diff::new(entry!(0x00c7_a6e0, destroy::bs_simple_array_bhk_skeleton_bone_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_destroy(0x00c7_a660).run().assert_same();
    Diff::new(entry!(0x00ca_0d70, destroy::bs_simple_array_constrained_system_scalar_deleting_destructor(Ptr, u8) -> Ptr)).family(&HAVOK).with_destroy(0x00ca_0d40).run().assert_same();
    Diff::new(
        entry!(0x00cb_a030, destroy::bhk_cinfo_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&HAVOK)
    .with_destroy(0x00cb_9fd0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00cb_a080, destroy::bhk_type_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&HAVOK)
    .with_destroy(0x00cb_a000)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x00cb_c8b0, destroy::ni_t_map_base_scalar_deleting_destructor(Ptr, u8) -> Ptr),
    )
    .family(&HAVOK)
    .with_destroy(0x00cb_c720)
    .run()
    .assert_same();
    Diff::new(entry!(0x00cb_d4e0, destroy::ni_t_map_scalar_deleting_destructor(Ptr, u8) -> Ptr))
        .family(&HAVOK)
        .with_destroy(0x00cb_c740)
        .run()
        .assert_same();
    Diff::new(entry!(0x00cc_9dd0, destroy::bhk_mopp_bv_tree_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).with_destroy(0x00cc_9c60).run().assert_same();
}
