use super::check_destroy;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::main_unit::{destroy, MAIN};

#[test]
fn destroy_from_00802b50() {
    check_destroy(Diff::new(entry!(0x0080_2b50, destroy::ni_t_map_debug_text_page_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN), 0x0080_2bf0);
    check_destroy(Diff::new(entry!(0x0080_2c80, destroy::ni_t_map_base_debug_text_page_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN), 0x0080_2c50);
    check_destroy(
        Diff::new(entry!(0x0082_eeb0, destroy::destroy_0082eeb0(Ptr, u32) -> Ptr)).family(&MAIN),
        0x0082_ef50,
    );
    check_destroy(
        Diff::new(entry!(0x0082_efe0, destroy::destroy_0082efe0(Ptr, u32) -> Ptr)).family(&MAIN),
        0x0082_efb0,
    );
    check_destroy(
        Diff::new(entry!(0x0082_f210, destroy::destroy_0082f210(Ptr, u32) -> Ptr)).family(&MAIN),
        0x0082_f260,
    );
    check_destroy(
        Diff::new(entry!(0x0083_1f80, destroy::destroy_00831f80(Ptr, u32) -> Ptr)).family(&MAIN),
        0x0083_1fb0,
    );
    check_destroy(
        Diff::new(entry!(0x0083_7480, destroy::destroy_00837480(Ptr, u32) -> Ptr)).family(&MAIN),
        0x0083_73f0,
    );
    check_destroy(Diff::new(entry!(0x0083_b610, destroy::ni_t_pointer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN), 0x0083_b6b0);
    check_destroy(
        Diff::new(
            entry!(0x0083_b740, destroy::ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&MAIN),
        0x0083_b710,
    );
    check_destroy(Diff::new(entry!(0x0084_3440, destroy::bgs_reconstruct_forms_in_all_files_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN), 0x0084_34d0);
    check_destroy(Diff::new(entry!(0x0086_7150, destroy::bgs_movie_player_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAIN), 0x0086_7180);
}
