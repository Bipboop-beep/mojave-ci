use super::*;
use engine_typed::scripts::{lifecycle, SCRIPTS};

#[test]
fn globals_from_005b5d20() {
    Diff::new(entry!(0x005b_5d20, lifecycle::tesscriptfunctions_test_process_lists() -> bool))
        .family(&SCRIPTS)
        .with_method(&[], &[], &[0x0048_3710], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_6d20, lifecycle::tesscriptfunctions_read_global() -> bool))
        .family(&SCRIPTS)
        .with_method(&[], &[0x011d_df38], &[0x0084_8e70], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_76d0, lifecycle::tesscriptfunctions_test_sky_get_instance() -> bool))
        .family(&SCRIPTS)
        .with_method(&[], &[], &[0x0046_dd00, 0x0081_bc50], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_9220, lifecycle::tes_read_global() -> bool))
        .family(&SCRIPTS)
        .with_method(&[], &[0x011d_ea10], &[0x0045_6a60], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_9500, lifecycle::tes_read_global_2() -> bool))
        .family(&SCRIPTS)
        .with_method(&[], &[0x011d_ea10], &[0x0045_6aa0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_9520, lifecycle::tesscriptfunctions_test_interface_toggle_safe_zone() -> bool)).family(&SCRIPTS).with_method(&[], &[], &[0x0070_38e0], false).run().assert_same();
    Diff::new(entry!(0x005b_9ed0, lifecycle::tesscriptfunctions_test() -> bool))
        .with_method(&[], &[], &[0x005d_4a40], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_fd40, lifecycle::tesscriptfunctions_test_interface_action() -> bool))
        .family(&SCRIPTS)
        .with_method(&[], &[], &[0x0070_5a60], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_5420, lifecycle::tesscriptfunctions_query_random_object() -> f32))
        .family(&SCRIPTS)
        .with_method(&[], &[], &[0x0047_6c00, 0x004d_ff60], true)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_5a20, lifecycle::tesscriptfunctions_test_shader_manager_dump() -> bool),
    )
    .with_method(&[], &[], &[0x005c_5a50, 0x005c_5a60, 0x00b5_57d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_8280, lifecycle::tesscriptfunctions_test_radio_update() -> bool))
        .family(&SCRIPTS)
        .with_method(&[], &[], &[0x0083_2ad0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_8790, lifecycle::tesscriptfunctions_test_2() -> bool))
        .family(&SCRIPTS)
        .with_method(&[], &[], &[0x004e_0870], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_8920, lifecycle::tesscriptfunctions_test_3() -> bool))
        .family(&SCRIPTS)
        .with_method(&[], &[], &[0x004d_efb0], false)
        .run()
        .assert_same();
}

#[test]
fn fields_from_005c1a00() {
    Diff::new(entry!(
        0x005c_1a00,
        lifecycle::tesscriptfunctions_initialize_field_654(Ptr, u32, u8)
    ))
    .family(&SCRIPTS)
    .with_method(&[Object(0x65c), Word, Word], &[], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005c_4210,
        lifecycle::tesscriptfunctions_initialize_field_64c(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_method(&[Object(0x650), Word], &[], &[], false)
    .run()
    .assert_same();
}

#[test]
fn construction_from_005d8b10() {
    Diff::new(entry!(0x005d_8b10, lifecycle::tesscriptfunctions_construct(Ptr) -> Ptr))
        .family(&SCRIPTS)
        .with_method(&[Object(8)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_d590, lifecycle::tesscriptfunctions_construct_2(Ptr) -> Ptr))
        .with_method(
            &[Object(0xe8)],
            &[],
            &[
                0x00ec_782f,
                0x005e_0370,
                0x005e_0430,
                0x005e_0490,
                0x005e_0310,
                0x0096_a2d0,
                0x005e_03d0,
            ],
            true,
        )
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_005dd560() {
    Diff::new(entry!(0x005d_d560, lifecycle::tes_npc_clear_head(Ptr)))
        .family(&SCRIPTS)
        .with_method(&[Object(0x1cc)], &[], &[0x0066_b0d0, 0x006e_5cc0], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005e_0190, lifecycle::tesscriptfunctions_query_message_set_text(Ptr, u32) -> Ptr),
    )
    .family(&SCRIPTS)
    .with_method(&[Word, Word], &[], &[0x00c3_3170], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_02e0,
        lifecycle::tesscriptfunctions_destruct(Ptr)
    ))
    .family(&SCRIPTS)
    .with_method(&[Object(8)], &[], &[0x004b_0220], false)
    .run()
    .assert_same();
}
