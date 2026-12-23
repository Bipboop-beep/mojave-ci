use super::FieldDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::scripts::{fields, SCRIPTS};

#[test]
fn values_from_005b5e40() {
    Diff::new(entry!(0x005d_43c0, fields::tesscriptfunctions_member_address_at_44(u32) -> u32))
        .family(&SCRIPTS)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_9660, fields::tesscriptfunctions_return_constant() -> u32))
        .family(&SCRIPTS)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_f5b0, fields::tesscriptfunctions_member_address_at_de0(Ptr) -> Ptr))
        .family(&SCRIPTS)
        .with_values(1, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_005b6cb0() {
    Diff::new(entry!(
        0x005b_6cb0,
        fields::tesscriptfunctions_write_u8_at_1(Ptr)
    ))
    .family(&SCRIPTS)
    .with_object(1, 0, 1, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005b_92e0, fields::tesscriptfunctions_read_u32_at_59c(Ptr) -> u32))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x59c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_a180, fields::tesscriptfunctions_read_u8_at_220(Ptr) -> u8))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x220, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_a360, fields::tesscriptfunctions_read_u8_at_21d(Ptr) -> u8))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x21d, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_a540, fields::tesscriptfunctions_read_u8_at_b1(Ptr) -> u8))
        .family(&SCRIPTS)
        .with_object(1, 0, 0xb1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_b4d0, fields::tesscriptfunctions_read_u8_at_6(Ptr) -> u8))
        .family(&SCRIPTS)
        .with_object(1, 0, 6, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_e4d0, fields::tesscriptfunctions_read_u32_at_7b8(Ptr) -> u32))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x7b8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005b_f800,
        fields::tesscriptfunctions_write_u8_at_124(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x124, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_f9c0,
        fields::tesscriptfunctions_write_u8_at_18(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x18, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_fbb0,
        fields::tesscriptfunctions_write_f32_at_58(Ptr, f32)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x58, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_fbd0,
        fields::tesscriptfunctions_write_f32_at_60(Ptr, f32)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x60, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005c_1a30,
        fields::tesscriptfunctions_write_u8_at_7c4(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x7c4, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005c_1ae0,
        fields::tesscriptfunctions_write_u8_at_125_1(Ptr)
    ))
    .family(&SCRIPTS)
    .with_object(1, 0, 0x125, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005c_59c0,
        fields::tesscriptfunctions_write_f32_at_670(Ptr, f32)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x670, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005c_59e0,
        fields::tesscriptfunctions_write_f32_at_674(Ptr, f32)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x674, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005c_6b40,
        fields::tesscriptfunctions_write_u8_at_240(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x240, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_7870, fields::tesscriptfunctions_read_u8_at_75c(Ptr) -> u8))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x75c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_de20, fields::tesscriptfunctions_read_i32_at_654(Ptr) -> i32))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x654, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005c_e9d0,
        fields::tesscriptfunctions_write_u8_at_125_2(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x125, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_0b80,
        fields::tesscriptfunctions_write_u8_at_80(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x80, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_10f0, fields::tesscriptfunctions_read_f32_at_544(Ptr) -> f32))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x544, true)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005d_1590,
        fields::tesscriptfunctions_write_u8_at_66e(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x66e, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_4ee0, fields::tesscriptfunctions_read_u8_at_3a(u32) -> u8))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x3a, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005d_5610,
        fields::tesscriptfunctions_write_u8_at_184(u32, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x184, false)
    .run()
    .assert_same();
}

#[test]
fn object_from_005d9f70() {
    Diff::new(entry!(
        0x005d_9f70,
        fields::tesscriptfunctions_write_u32_at_1b4(Ptr, u32)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x1b4, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_9f90, fields::tesscriptfunctions_read_u32_at_1b4(Ptr) -> u32))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x1b4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_a7d0, fields::tesscriptfunctions_read_u32_at_508(Ptr) -> u32))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x508, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_a7f0, fields::tesscriptfunctions_read_u32_at_504(Ptr) -> u32))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x504, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005d_add0,
        fields::tesscriptfunctions_write_u8_at_df2(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0xdf2, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_b4c0,
        fields::tesscriptfunctions_write_u8_at_16c(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x16c, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_c710,
        fields::tesscriptfunctions_write_u8_at_7c7(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0x7c7, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_c960, fields::tesscriptfunctions_read_u8_at_1(Ptr) -> u8))
        .family(&SCRIPTS)
        .with_object(1, 0, 1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_c980, fields::tesscriptfunctions_read_u8_at_64(Ptr) -> u8))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x64, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005d_d520,
        fields::tesscriptfunctions_write_u8_at_d4(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0xd4, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_d540,
        fields::tesscriptfunctions_write_u8_at_e3(Ptr, u8)
    ))
    .family(&SCRIPTS)
    .with_object(2, 0, 0xe3, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_e9b0,
        fields::tesscriptfunctions_write_u8_at_e38(Ptr)
    ))
    .family(&SCRIPTS)
    .with_object(1, 0, 0xe38, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_ef70, fields::tesscriptfunctions_read_u32_at_70(Ptr) -> u32))
        .family(&SCRIPTS)
        .with_object(1, 0, 0x70, false)
        .run()
        .assert_same();
}

#[test]
fn global_from_005b6f60() {
    Diff::new(entry!(
        0x005b_6f60,
        fields::tesscriptfunctions_write_verbose_messages(u8)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011f_158c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005b_6f70, fields::tesscriptfunctions_read_verbose_messages() -> u8))
        .family(&SCRIPTS)
        .with_global(0, 0x011f_158c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_7470, fields::tesscriptfunctions_read_emotions_flag() -> u8))
        .family(&SCRIPTS)
        .with_global(0, 0x0119_b4e0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005b_7480,
        fields::tesscriptfunctions_write_emotions_flag(u8)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x0119_b4e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_9150,
        fields::tesscriptfunctions_write_conversation_stats_flag(u8)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011c_beac, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005b_9160, fields::tesscriptfunctions_read_conversation_stats_flag() -> u8))
        .family(&SCRIPTS)
        .with_global(0, 0x011c_beac, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005b_9200,
        fields::tesscriptfunctions_write_magic_stats_flag(u8)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011c_3534, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005b_9210, fields::tesscriptfunctions_read_magic_stats_flag() -> u8))
        .family(&SCRIPTS)
        .with_global(0, 0x011c_3534, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_a740, fields::tesscriptfunctions_read_lite_brite_flag() -> u8))
        .family(&SCRIPTS)
        .with_global(0, 0x011f_91a7, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005b_a750,
        fields::tesscriptfunctions_write_lite_brite_flag(u8)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011f_91a7, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005b_ac80,
        fields::tesscriptfunctions_write_scene_graph_callback_global(u32)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011c_6f18, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005b_d5b0, fields::tesscriptfunctions_read_debug_line_array() -> u32))
        .family(&SCRIPTS)
        .with_global(0, 0x011f_33f8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005b_f7f0,
        fields::tesscriptfunctions_write_global_u32(u32)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011f_91b4, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005b_f8b0, fields::tesscriptfunctions_read_global_u8_1() -> u8))
        .family(&SCRIPTS)
        .with_global(0, 0x011f_91dc, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005b_f8c0,
        fields::tesscriptfunctions_write_global_u8_1(u8)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011f_91dc, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_02f0, fields::tesscriptfunctions_read_global_u32() -> u32))
        .family(&SCRIPTS)
        .with_global(0, 0x011c_a830, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005c_1490, fields::tesscriptfunctions_read_area_effect_sequence_name() -> u32),
    )
    .family(&SCRIPTS)
    .with_global(0, 0x011c_61c4, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005c_25e0,
        fields::tesscriptfunctions_write_global_u8_2(u8)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011c_abb8, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x005c_42d0, fields::tesscriptfunctions_read_global_u8_2() -> u8))
        .family(&SCRIPTS)
        .with_global(0, 0x011d_ea2d, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_5a50, fields::tesscriptfunctions_read_callback_global() -> u32))
        .family(&SCRIPTS)
        .with_global(0, 0x011f_91f4, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005c_5a60,
        fields::tesscriptfunctions_write_callback_global(u32)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011f_91f4, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_7930,
        fields::tesscriptfunctions_write_switch_flag(u8)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x0118_abb0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_b260,
        fields::tesscriptfunctions_write_word_at_11dcfa8_1(u32)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011d_cfa8, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_b280,
        fields::tesscriptfunctions_write_word_at_11dcfa8_2()
    ))
    .family(&SCRIPTS)
    .with_global(0, 0x011d_cfa8, false)
    .run()
    .assert_same();
}

#[test]
fn global_from_005db6e0() {
    Diff::new(entry!(
        0x005d_b6e0,
        fields::tesscriptfunctions_write_byte_at_11f5af1(u8)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011f_5af1, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_d860,
        fields::tesscriptfunctions_write_face_gen_mode_byte(u8)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011d_59e0, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_e240,
        fields::tesscriptfunctions_write_global_u16_1(u16)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011a_e75c, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_e2c0,
        fields::tesscriptfunctions_write_global_u16_2(u16)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011a_fa9c, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_e410,
        fields::tesscriptfunctions_write_task_thread_pause_sleep(u32)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011a_f708, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005d_e490,
        fields::tesscriptfunctions_write_task_thread_update_sleep(u32)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011a_f710, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x005e_0080,
        fields::tesscriptfunctions_write_stored_flag(u8)
    ))
    .family(&SCRIPTS)
    .with_global(1, 0x011d_d437, false)
    .run()
    .assert_same();
}
