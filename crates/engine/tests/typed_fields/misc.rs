use super::FieldDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::main_unit::{fields, MAIN};

#[test]
fn object_from_0082ea80() {
    Diff::new(entry!(
        0x0082_ea80,
        fields::falloutaudio_write_u32_at_7dc(Ptr)
    ))
    .family(&MAIN)
    .with_object(1, 0, 0x7dc, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_eac0, fields::falloutaudio_read_u8_at_5f9(Ptr) -> u8))
        .family(&MAIN)
        .with_object(1, 0, 0x5f9, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_f140, fields::write_global_u32_2(Ptr)))
        .family(&MAIN)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_f240, fields::write_global_u32_3(Ptr) -> Ptr))
        .family(&MAIN)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0083_97d0, fields::impactmixer_read_u8_at_7c6(Ptr) -> u8))
        .family(&MAIN)
        .with_object(1, 0, 0x7c6, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0084_3150, fields::bgsreconstructformsinallfilesmap_read_u8_at_14(Ptr) -> u8),
    )
    .family(&MAIN)
    .with_object(1, 0, 0x14, false)
    .run()
    .assert_same();
}

#[test]
fn values_from_00831f70() {
    Diff::new(entry!(0x0083_1f70, fields::return_zero_2(Ptr) -> u32))
        .family(&MAIN)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x00c9_8250, fields::bs_send_debug_page_get_responce_buffer(Ptr, u32, u32, u32) -> u32)).family(&MAIN).with_values(4, false).run().assert_same();
}

#[test]
fn global_from_00839da0() {
    Diff::new(entry!(0x0083_9da0, fields::impactmixer_read_mixer_flags() -> bool))
        .family(&MAIN)
        .with_global(0, 0x011d_d878, false)
        .run()
        .assert_same();
}
