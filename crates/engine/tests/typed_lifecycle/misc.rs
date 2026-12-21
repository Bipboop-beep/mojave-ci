use super::*;
use engine_typed::main_unit::{lifecycle, MAIN};

#[test]
fn fields_from_0070c3d0() {
    Diff::new(
        entry!(0x0070_c3d0, lifecycle::player_character_get_b_telekinesis_selected(Ptr) -> u8),
    )
    .family(&MAIN)
    .with_method(&[Object(0x762)], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0084_3170,
        lifecycle::bgsreconstructformsinallfilesmap_clear_field_4(Ptr)
    ))
    .family(&MAIN)
    .with_method(&[Object(8)], &[], &[], false)
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_00802c50() {
    Diff::new(entry!(0x0080_2c50, lifecycle::ni_t_map_base_destruct(Ptr)))
        .family(&MAIN)
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_efb0, lifecycle::falloutaudio_destruct(Ptr)))
        .family(&MAIN)
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0082_f1b0,
        lifecycle::invoke_enter_critical_section(Ptr)
    ))
    .family(&MAIN)
    .with_method(&[Word], &[], &[0x00fd_f05c], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_f1f0,
        lifecycle::invoke_leave_critical_section(Ptr)
    ))
    .family(&MAIN)
    .with_method(&[Word], &[], &[0x00fd_f100], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_f760,
        lifecycle::set_event_invoke_memcpy(Ptr, Ptr)
    ))
    .family(&MAIN)
    .with_method(
        &[Object(0x38), Word],
        &[],
        &[0x0040_1460, 0x00fd_f0d0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0083_1f40, lifecycle::query_member_forward(Ptr, u32, u32) -> u32))
        .family(&MAIN)
        .with_method(&[Object(0x108), Word, Word], &[], &[0x009f_c990], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_1fb0, lifecycle::cbsa_reader_destruct(Ptr)))
        .family(&MAIN)
        .with_method(&[Object(0x14)], &[], &[0x009f_dc10], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_b710, lifecycle::impactmixer_destruct(Ptr)))
        .family(&MAIN)
        .with_method(&[Object(0xc)], &[], &[0x0043_8af0, 0x00aa_10f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0084_11f0,
        lifecycle::bgs_reconstruct_forms_map_destruct(Ptr)
    ))
    .family(&MAIN)
    .with_method(&[Object(4)], &[], &[0x0043_8af0, 0x0084_4470], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0084_4160, lifecycle::bgsreconstructformsinallfilesmap_query_array_element(Ptr, u32) -> u32)).family(&MAIN).with_method(&[Word, Word], &[], &[0x0069_50d0], false).run().assert_same();
    Diff::new(entry!(
        0x0084_47e0,
        lifecycle::bgsreconstructformsinallfilesmap_destruct(Ptr)
    ))
    .family(&MAIN)
    .with_method(&[Object(4)], &[], &[0x0043_8af0, 0x0084_4840], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0084_48e0,
        lifecycle::bgsreconstructformsinallfilesmap_destruct_2(Ptr)
    ))
    .family(&MAIN)
    .with_method(&[Object(4)], &[], &[0x0043_8af0, 0x0084_4940], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0084_49e0,
        lifecycle::bgsreconstructformsinallfilesmap_destruct_3(Ptr)
    ))
    .family(&MAIN)
    .with_method(&[Object(4)], &[], &[0x0043_8af0, 0x0084_4a40], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0084_4ac0,
        lifecycle::bs_simple_array_destruct(Ptr)
    ))
    .family(&MAIN)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0084_4e20,
        lifecycle::bgsreconstructformsinallfilesmap_destruct_4(Ptr)
    ))
    .family(&MAIN)
    .with_method(&[Object(4)], &[], &[0x0043_8af0, 0x0084_4e80], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0086_7180, lifecycle::bgsmovieplayer_destruct(Ptr)))
        .family(&MAIN)
        .with_method(&[Object(4)], &[], &[0x00ec_15e0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_7290, lifecycle::bgs_movie_player_get_device(Ptr) -> u32))
        .family(&MAIN)
        .with_method(&[Word], &[], &[0x004b_c3f0, 0x004d_c020], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_72b0, lifecycle::bgs_movie_player_lock_renderer(Ptr) -> u32))
        .family(&MAIN)
        .with_method(&[Word], &[], &[0x004b_c3f0, 0x004a_0370], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0086_72d0, lifecycle::bgs_movie_player_unlock_renderer(Ptr) -> u32))
        .family(&MAIN)
        .with_method(&[Word], &[], &[0x004b_c3f0, 0x004a_03c0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_a060,
        lifecycle::seen_data_save_game(Ptr, u32)
    ))
    .family(&MAIN)
    .with_method(&[Object(8), Word], &[0x011d_e45c], &[0x0085_79b0], false)
    .run()
    .assert_same();
}

#[test]
fn callbacks_from_0087a090() {
    Diff::new(entry!(
        0x0087_a090,
        lifecycle::seen_data_load_game(Ptr, u32)
    ))
    .family(&MAIN)
    .with_method(&[Object(8), Word], &[0x011d_e45c], &[0x0085_79e0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_a6b0,
        lifecycle::bs_packed_task_queue_thread_begin_input(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0086_c600], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_a6d0, lifecycle::invoke_queue_end_input(Ptr)))
        .with_method(&[Object(4)], &[], &[0x0086_cdd0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_a6f0,
        lifecycle::begin_secondary_queue_input(Ptr)
    ))
    .with_method(&[Object(8)], &[], &[0x0086_c600], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_a710,
        lifecycle::end_secondary_queue_input(Ptr)
    ))
    .with_method(&[Object(8)], &[], &[0x0086_cdd0], false)
    .run()
    .assert_same();
}

#[test]
fn construction_from_0082f610() {
    Diff::new(entry!(0x0082_f610, lifecycle::fam_thread_construct(Ptr) -> Ptr))
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family(&MAIN)
        .with_method(
            &[Object(0x4c)],
            &[],
            &[0x00aa_6360, 0x0096_a2d0, 0x00fd_f0cc, 0x0059_bb30],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_b5e0, lifecycle::impactmixer_construct(Ptr, u32) -> Ptr))
        .with_method(&[Object(4), Word], &[], &[0x0083_b640], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0084_4070, lifecycle::bgsreconstructformsinallfilesmap_construct(Ptr, u32) -> Ptr),
    )
    .family(&MAIN)
    .with_method(&[Object(4), Word], &[], &[0x0084_4590], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0084_40a0, lifecycle::bgsreconstructformsinallfilesmap_construct_2(Ptr, u32) -> Ptr)).family(&MAIN).with_method(&[Object(4), Word], &[], &[0x0084_4690], false).run().assert_same();
    Diff::new(
        entry!(0x0084_4a90, lifecycle::bgsreconstructformsinallfilesmap_construct_3(Ptr) -> Ptr),
    )
    .family(&MAIN)
    .with_method(&[Object(4)], &[], &[0x0084_53a0], false)
    .run()
    .assert_same();
}

#[test]
fn globals_from_00837500() {
    Diff::new(entry!(
        0x0083_7500,
        lifecycle::impact_mixer_initialize_globals()
    ))
    .with_method(&[], &[0x011d_d85c], &[0x0083_9ab0], false)
    .run()
    .assert_same();
}
