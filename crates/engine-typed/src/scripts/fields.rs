//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 005b6cb0
pub fn tesscriptfunctions_write_u8_at_1(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 1;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 005b6f60
pub fn tesscriptfunctions_write_verbose_messages(e: &mut Engine, value: u8) {
    const VERBOSE_MESSAGES: u32 = 0x011f_158c;
    e.mem.set_u8(VERBOSE_MESSAGES, value);
}

// Typed from 005b6f70
pub fn tesscriptfunctions_read_verbose_messages(e: &mut Engine) -> u8 {
    const VERBOSE_MESSAGES: u32 = 0x011f_158c;
    e.mem.u8(VERBOSE_MESSAGES)
}

// Typed from 005b7470
pub fn tesscriptfunctions_read_emotions_flag(e: &mut Engine) -> u8 {
    const EMOTIONS_FLAG: u32 = 0x0119_b4e0;
    e.mem.u8(EMOTIONS_FLAG)
}

// Typed from 005b7480
pub fn tesscriptfunctions_write_emotions_flag(e: &mut Engine, value: u8) {
    const EMOTIONS_FLAG: u32 = 0x0119_b4e0;
    e.mem.set_u8(EMOTIONS_FLAG, value);
}

// Typed from 005b9150
pub fn tesscriptfunctions_write_conversation_stats_flag(e: &mut Engine, value: u8) {
    const CONVERSATION_STATS_FLAG: u32 = 0x011c_beac;
    e.mem.set_u8(CONVERSATION_STATS_FLAG, value);
}

// Typed from 005b9160
pub fn tesscriptfunctions_read_conversation_stats_flag(e: &mut Engine) -> u8 {
    const CONVERSATION_STATS_FLAG: u32 = 0x011c_beac;
    e.mem.u8(CONVERSATION_STATS_FLAG)
}

// Typed from 005b9200
pub fn tesscriptfunctions_write_magic_stats_flag(e: &mut Engine, value: u8) {
    const MAGIC_STATS_FLAG: u32 = 0x011c_3534;
    e.mem.set_u8(MAGIC_STATS_FLAG, value);
}

// Typed from 005b9210
pub fn tesscriptfunctions_read_magic_stats_flag(e: &mut Engine) -> u8 {
    const MAGIC_STATS_FLAG: u32 = 0x011c_3534;
    e.mem.u8(MAGIC_STATS_FLAG)
}

// Typed from 005b92e0
pub fn tesscriptfunctions_read_u32_at_59c(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x59c;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 005ba180
pub fn tesscriptfunctions_read_u8_at_220(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x220;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005ba360
pub fn tesscriptfunctions_read_u8_at_21d(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x21d;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005ba540
pub fn tesscriptfunctions_read_u8_at_b1(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xb1;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005ba740
pub fn tesscriptfunctions_read_lite_brite_flag(e: &mut Engine) -> u8 {
    const LITE_BRITE_FLAG: u32 = 0x011f_91a7;
    e.mem.u8(LITE_BRITE_FLAG)
}

// Typed from 005ba750
pub fn tesscriptfunctions_write_lite_brite_flag(e: &mut Engine, value: u8) {
    const LITE_BRITE_FLAG: u32 = 0x011f_91a7;
    e.mem.set_u8(LITE_BRITE_FLAG, value);
}

// Typed from 005bac80
pub fn tesscriptfunctions_write_scene_graph_callback_global(e: &mut Engine, value: u32) {
    const SCENE_GRAPH_CALLBACK_GLOBAL: u32 = 0x011c_6f18;
    e.mem.set_u32(SCENE_GRAPH_CALLBACK_GLOBAL, value);
}

// Typed from 005bb4d0
pub fn tesscriptfunctions_read_u8_at_6(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 6;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005bd5b0
pub fn tesscriptfunctions_read_debug_line_array(e: &mut Engine) -> u32 {
    const DEBUG_LINE_ARRAY: u32 = 0x011f_33f8;
    e.mem.u32(DEBUG_LINE_ARRAY)
}

// Typed from 005be4d0
pub fn tesscriptfunctions_read_u32_at_7b8(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x7b8;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 005bf7f0
pub fn tesscriptfunctions_write_global_u32(e: &mut Engine, value: u32) {
    const GLOBAL: u32 = 0x011f_91b4;
    e.mem.set_u32(GLOBAL, value);
}

// Typed from 005bf800
pub fn tesscriptfunctions_write_u8_at_124(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x124;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005bf8b0
pub fn tesscriptfunctions_read_global_u8_1(e: &mut Engine) -> u8 {
    const GLOBAL: u32 = 0x011f_91dc;
    e.mem.u8(GLOBAL)
}

// Typed from 005bf8c0
pub fn tesscriptfunctions_write_global_u8_1(e: &mut Engine, value: u8) {
    const GLOBAL: u32 = 0x011f_91dc;
    e.mem.set_u8(GLOBAL, value);
}

// Typed from 005bf9c0
pub fn tesscriptfunctions_write_u8_at_18(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x18;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005bfbb0
pub fn tesscriptfunctions_write_f32_at_58(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x58;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 005bfbd0
pub fn tesscriptfunctions_write_f32_at_60(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x60;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 005c02f0
pub fn tesscriptfunctions_read_global_u32(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_a830;
    e.mem.u32(GLOBAL)
}

// Typed from 005c1490
pub fn tesscriptfunctions_read_area_effect_sequence_name(e: &mut Engine) -> u32 {
    const AREA_EFFECT_SEQUENCE_NAME: u32 = 0x011c_61c4;
    e.mem.u32(AREA_EFFECT_SEQUENCE_NAME)
}

// Typed from 005c1a30
pub fn tesscriptfunctions_write_u8_at_7c4(e: &mut Engine, this: Ptr, flag: u8) {
    const FIELD: u32 = 0x7c4;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), flag);
}

// Typed from 005c1ae0
pub fn tesscriptfunctions_write_u8_at_125_1(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x125;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 005c25e0
pub fn tesscriptfunctions_write_global_u8_2(e: &mut Engine, value: u8) {
    const GLOBAL_FLAG: u32 = 0x011c_abb8;
    e.mem.set_u8(GLOBAL_FLAG, value);
}

// Typed from 005c42d0
pub fn tesscriptfunctions_read_global_u8_2(e: &mut Engine) -> u8 {
    const FLAG: u32 = 0x011d_ea2d;
    e.mem.u8(FLAG)
}

// Typed from 005c59c0
pub fn tesscriptfunctions_write_f32_at_670(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x670;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 005c59e0
pub fn tesscriptfunctions_write_f32_at_674(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x674;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 005c5a50
pub fn tesscriptfunctions_read_callback_global(e: &mut Engine) -> u32 {
    const CALLBACK_GLOBAL: u32 = 0x011f_91f4;
    e.mem.u32(CALLBACK_GLOBAL)
}

// Typed from 005c5a60
pub fn tesscriptfunctions_write_callback_global(e: &mut Engine, value: u32) {
    const CALLBACK_GLOBAL: u32 = 0x011f_91f4;
    e.mem.set_u32(CALLBACK_GLOBAL, value);
}

// Typed from 005c6b40
pub fn tesscriptfunctions_write_u8_at_240(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x240;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005c7870
pub fn tesscriptfunctions_read_u8_at_75c(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x75c;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005cde20
pub fn tesscriptfunctions_read_i32_at_654(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD: u32 = 0x654;
    e.mem.i32(this.addr().wrapping_add(FIELD))
}

// Typed from 005ce9d0
pub fn tesscriptfunctions_write_u8_at_125_2(e: &mut Engine, this: Ptr, flag: u8) {
    const FIELD: u32 = 0x125;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), flag);
}

// Typed from 005d0b80
pub fn tesscriptfunctions_write_u8_at_80(e: &mut Engine, this: Ptr, flag: u8) {
    const FIELD: u32 = 0x80;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), flag);
}

// Typed from 005d10f0
pub fn tesscriptfunctions_read_f32_at_544(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x544;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 005d1590
pub fn tesscriptfunctions_write_u8_at_66e(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x66e;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005d43c0
pub fn tesscriptfunctions_member_address_at_44(_e: &mut Engine, this: u32) -> u32 {
    const OFFSET: u32 = 0x44;
    this.wrapping_add(OFFSET)
}

// Typed from 005d4ee0
pub fn tesscriptfunctions_read_u8_at_3a(e: &mut Engine, this: u32) -> u8 {
    const FIELD: u32 = 0x3a;
    e.mem.u8(this.wrapping_add(FIELD))
}

// Typed from 005d5610
pub fn tesscriptfunctions_write_u8_at_184(e: &mut Engine, this: u32, value: u8) {
    const FIELD: u32 = 0x184;
    e.mem.set_u8(this.wrapping_add(FIELD), value);
}

// Typed from 005d7930
pub fn tesscriptfunctions_write_switch_flag(e: &mut Engine, value: u8) {
    const SWITCH_FLAG: u32 = 0x0118_abb0;
    e.mem.set_u8(SWITCH_FLAG, value);
}

// Typed from 005d9660
pub fn tesscriptfunctions_return_constant(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 4;
    RESULT
}

// Typed from 005d9f70
pub fn tesscriptfunctions_write_u32_at_1b4(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x1b4;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005d9f90
pub fn tesscriptfunctions_read_u32_at_1b4(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x1b4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 005da7d0
pub fn tesscriptfunctions_read_u32_at_508(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x508;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 005da7f0
pub fn tesscriptfunctions_read_u32_at_504(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x504;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 005dadd0
pub fn tesscriptfunctions_write_u8_at_df2(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xdf2;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005db260
pub fn tesscriptfunctions_write_word_at_11dcfa8_1(e: &mut Engine, value: u32) {
    const WORD_AT_11DCFA8: u32 = 0x011d_cfa8;
    e.mem.set_u32(WORD_AT_11DCFA8, value);
}

// Typed from 005db280
pub fn tesscriptfunctions_write_word_at_11dcfa8_2(e: &mut Engine) {
    const WORD_AT_11DCFA8: u32 = 0x011d_cfa8;
    e.mem.set_u32(WORD_AT_11DCFA8, 0);
}

// Typed from 005db4c0
pub fn tesscriptfunctions_write_u8_at_16c(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x16c;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005db6e0
pub fn tesscriptfunctions_write_byte_at_11f5af1(e: &mut Engine, value: u8) {
    const BYTE_AT_11F5AF1: u32 = 0x011f_5af1;
    e.mem.set_u8(BYTE_AT_11F5AF1, value);
}

// Typed from 005dc710
pub fn tesscriptfunctions_write_u8_at_7c7(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x7c7;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005dc960
pub fn tesscriptfunctions_read_u8_at_1(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 1;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005dc980
pub fn tesscriptfunctions_read_u8_at_64(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x64;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005dd520
pub fn tesscriptfunctions_write_u8_at_d4(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xd4;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005dd540
pub fn tesscriptfunctions_write_u8_at_e3(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xe3;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005dd860
pub fn tesscriptfunctions_write_face_gen_mode_byte(e: &mut Engine, value: u8) {
    const FACE_GEN_MODE_BYTE: u32 = 0x011d_59e0;
    e.mem.set_u8(FACE_GEN_MODE_BYTE, value);
}

// Typed from 005de240
pub fn tesscriptfunctions_write_global_u16_1(e: &mut Engine, value: u16) {
    const COMMAND_VALUE: u32 = 0x011a_e75c;
    e.mem.set_u16(COMMAND_VALUE, value);
}

// Typed from 005de2c0
pub fn tesscriptfunctions_write_global_u16_2(e: &mut Engine, value: u16) {
    const COMMAND_VALUE: u32 = 0x011a_fa9c;
    e.mem.set_u16(COMMAND_VALUE, value);
}

// Typed from 005de410
pub fn tesscriptfunctions_write_task_thread_pause_sleep(e: &mut Engine, value: u32) {
    const TASK_THREAD_PAUSE_SLEEP: u32 = 0x011a_f708;
    e.mem.set_u32(TASK_THREAD_PAUSE_SLEEP, value);
}

// Typed from 005de490
pub fn tesscriptfunctions_write_task_thread_update_sleep(e: &mut Engine, value: u32) {
    const TASK_THREAD_UPDATE_SLEEP: u32 = 0x011a_f710;
    e.mem.set_u32(TASK_THREAD_UPDATE_SLEEP, value);
}

// Typed from 005de9b0
pub fn tesscriptfunctions_write_u8_at_e38(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0xe38;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 005def70
pub fn tesscriptfunctions_read_u32_at_70(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x70;
    const MASK: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK
}

// Typed from 005df5b0
pub fn tesscriptfunctions_member_address_at_de0(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0xde0;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 005e0080
pub fn tesscriptfunctions_write_stored_flag(e: &mut Engine, value: u8) {
    const STORED_FLAG: u32 = 0x011d_d437;
    e.mem.set_u8(STORED_FLAG, value);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_6cb0, tesscriptfunctions_write_u8_at_1(Ptr)),
        entry!(0x005b_6f60, tesscriptfunctions_write_verbose_messages(u8)),
        entry!(0x005b_6f70, tesscriptfunctions_read_verbose_messages() -> u8),
        entry!(0x005b_7470, tesscriptfunctions_read_emotions_flag() -> u8),
        entry!(0x005b_7480, tesscriptfunctions_write_emotions_flag(u8)),
        entry!(
            0x005b_9150,
            tesscriptfunctions_write_conversation_stats_flag(u8)
        ),
        entry!(0x005b_9160, tesscriptfunctions_read_conversation_stats_flag() -> u8),
        entry!(0x005b_9200, tesscriptfunctions_write_magic_stats_flag(u8)),
        entry!(0x005b_9210, tesscriptfunctions_read_magic_stats_flag() -> u8),
        entry!(0x005b_92e0, tesscriptfunctions_read_u32_at_59c(Ptr) -> u32),
        entry!(0x005b_a180, tesscriptfunctions_read_u8_at_220(Ptr) -> u8),
        entry!(0x005b_a360, tesscriptfunctions_read_u8_at_21d(Ptr) -> u8),
        entry!(0x005b_a540, tesscriptfunctions_read_u8_at_b1(Ptr) -> u8),
        entry!(0x005b_a740, tesscriptfunctions_read_lite_brite_flag() -> u8),
        entry!(0x005b_a750, tesscriptfunctions_write_lite_brite_flag(u8)),
        entry!(
            0x005b_ac80,
            tesscriptfunctions_write_scene_graph_callback_global(u32)
        ),
        entry!(0x005b_b4d0, tesscriptfunctions_read_u8_at_6(Ptr) -> u8),
        entry!(0x005b_d5b0, tesscriptfunctions_read_debug_line_array() -> u32),
        entry!(0x005b_e4d0, tesscriptfunctions_read_u32_at_7b8(Ptr) -> u32),
        entry!(0x005b_f7f0, tesscriptfunctions_write_global_u32(u32)),
        entry!(0x005b_f800, tesscriptfunctions_write_u8_at_124(Ptr, u8)),
        entry!(0x005b_f8b0, tesscriptfunctions_read_global_u8_1() -> u8),
        entry!(0x005b_f8c0, tesscriptfunctions_write_global_u8_1(u8)),
        entry!(0x005b_f9c0, tesscriptfunctions_write_u8_at_18(Ptr, u8)),
        entry!(0x005b_fbb0, tesscriptfunctions_write_f32_at_58(Ptr, f32)),
        entry!(0x005b_fbd0, tesscriptfunctions_write_f32_at_60(Ptr, f32)),
        entry!(0x005c_02f0, tesscriptfunctions_read_global_u32() -> u32),
        entry!(0x005c_1490, tesscriptfunctions_read_area_effect_sequence_name() -> u32),
        entry!(0x005c_1a30, tesscriptfunctions_write_u8_at_7c4(Ptr, u8)),
        entry!(0x005c_1ae0, tesscriptfunctions_write_u8_at_125_1(Ptr)),
        entry!(0x005c_25e0, tesscriptfunctions_write_global_u8_2(u8)),
        entry!(0x005c_42d0, tesscriptfunctions_read_global_u8_2() -> u8),
        entry!(0x005c_59c0, tesscriptfunctions_write_f32_at_670(Ptr, f32)),
        entry!(0x005c_59e0, tesscriptfunctions_write_f32_at_674(Ptr, f32)),
        entry!(0x005c_5a50, tesscriptfunctions_read_callback_global() -> u32),
        entry!(0x005c_5a60, tesscriptfunctions_write_callback_global(u32)),
        entry!(0x005c_6b40, tesscriptfunctions_write_u8_at_240(Ptr, u8)),
        entry!(0x005c_7870, tesscriptfunctions_read_u8_at_75c(Ptr) -> u8),
        entry!(0x005c_de20, tesscriptfunctions_read_i32_at_654(Ptr) -> i32),
        entry!(0x005c_e9d0, tesscriptfunctions_write_u8_at_125_2(Ptr, u8)),
        entry!(0x005d_0b80, tesscriptfunctions_write_u8_at_80(Ptr, u8)),
        entry!(0x005d_10f0, tesscriptfunctions_read_f32_at_544(Ptr) -> f32),
        entry!(0x005d_1590, tesscriptfunctions_write_u8_at_66e(Ptr, u8)),
        entry!(0x005d_43c0, tesscriptfunctions_member_address_at_44(u32) -> u32),
        entry!(0x005d_4ee0, tesscriptfunctions_read_u8_at_3a(u32) -> u8),
        entry!(0x005d_5610, tesscriptfunctions_write_u8_at_184(u32, u8)),
        entry!(0x005d_7930, tesscriptfunctions_write_switch_flag(u8)),
        entry!(0x005d_9660, tesscriptfunctions_return_constant() -> u32),
        entry!(0x005d_9f70, tesscriptfunctions_write_u32_at_1b4(Ptr, u32)),
        entry!(0x005d_9f90, tesscriptfunctions_read_u32_at_1b4(Ptr) -> u32),
        entry!(0x005d_a7d0, tesscriptfunctions_read_u32_at_508(Ptr) -> u32),
        entry!(0x005d_a7f0, tesscriptfunctions_read_u32_at_504(Ptr) -> u32),
        entry!(0x005d_add0, tesscriptfunctions_write_u8_at_df2(Ptr, u8)),
        entry!(0x005d_b260, tesscriptfunctions_write_word_at_11dcfa8_1(u32)),
        entry!(0x005d_b280, tesscriptfunctions_write_word_at_11dcfa8_2()),
        entry!(0x005d_b4c0, tesscriptfunctions_write_u8_at_16c(Ptr, u8)),
        entry!(0x005d_b6e0, tesscriptfunctions_write_byte_at_11f5af1(u8)),
        entry!(0x005d_c710, tesscriptfunctions_write_u8_at_7c7(Ptr, u8)),
        entry!(0x005d_c960, tesscriptfunctions_read_u8_at_1(Ptr) -> u8),
        entry!(0x005d_c980, tesscriptfunctions_read_u8_at_64(Ptr) -> u8),
        entry!(0x005d_d520, tesscriptfunctions_write_u8_at_d4(Ptr, u8)),
        entry!(0x005d_d540, tesscriptfunctions_write_u8_at_e3(Ptr, u8)),
        entry!(0x005d_d860, tesscriptfunctions_write_face_gen_mode_byte(u8)),
        entry!(0x005d_e240, tesscriptfunctions_write_global_u16_1(u16)),
        entry!(0x005d_e2c0, tesscriptfunctions_write_global_u16_2(u16)),
        entry!(
            0x005d_e410,
            tesscriptfunctions_write_task_thread_pause_sleep(u32)
        ),
        entry!(
            0x005d_e490,
            tesscriptfunctions_write_task_thread_update_sleep(u32)
        ),
        entry!(0x005d_e9b0, tesscriptfunctions_write_u8_at_e38(Ptr)),
        entry!(0x005d_ef70, tesscriptfunctions_read_u32_at_70(Ptr) -> u32),
        entry!(0x005d_f5b0, tesscriptfunctions_member_address_at_de0(Ptr) -> Ptr),
        entry!(0x005e_0080, tesscriptfunctions_write_stored_flag(u8)),
    ]
}
