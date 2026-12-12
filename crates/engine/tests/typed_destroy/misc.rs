use super::DestroyDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::main_unit::{destroy, MAIN};

#[test]
fn destroy_from_00802b50() {
    Diff::new(entry!(0x0080_2b50, destroy::ni_t_map_debug_text_page_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN).with_destroy(0x0080_2bf0).run().assert_same();
    Diff::new(entry!(0x0080_2c80, destroy::ni_t_map_base_debug_text_page_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN).with_destroy(0x0080_2c50).run().assert_same();
    Diff::new(
        entry!(0x0082_eeb0, destroy::falloutaudio_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
    )
    .family(&MAIN)
    .with_destroy(0x0082_ef50)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0082_efe0, destroy::falloutaudio_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
    )
    .family(&MAIN)
    .with_destroy(0x0082_efb0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_f210, destroy::scalar_deleting_destructor_68(Ptr, u32) -> Ptr))
        .family(&MAIN)
        .with_destroy(0x0082_f260)
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_1f80, destroy::scalar_deleting_destructor_69(Ptr, u32) -> Ptr))
        .family(&MAIN)
        .with_destroy(0x0083_1fb0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_7480, destroy::scalar_deleting_destructor_70(Ptr, u32) -> Ptr))
        .family(&MAIN)
        .with_destroy(0x0083_73f0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0083_b610, destroy::ni_t_pointer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&MAIN)
    .with_destroy(0x0083_b6b0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0083_b740, destroy::ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&MAIN)
    .with_destroy(0x0083_b710)
    .run()
    .assert_same();
    Diff::new(entry!(0x0084_3440, destroy::bgs_reconstruct_forms_in_all_files_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN).with_destroy(0x0084_34d0).run().assert_same();
    Diff::new(
        entry!(0x0086_7150, destroy::bgs_movie_player_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&MAIN)
    .with_destroy(0x0086_7180)
    .run()
    .assert_same();
}
