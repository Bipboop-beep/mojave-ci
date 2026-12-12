//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 005b5e40
pub fn constant_005b5e40(_e: &mut Engine) -> u32 {
    0
}

// Typed from 005b6cb0
pub fn write_u8_005b6cb0(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 1;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 005b6f60
pub fn write_u8_005b6f60(e: &mut Engine, value: u8) {
    const VERBOSE_MESSAGES: u32 = 0x011f_158c;
    e.mem.set_u8(VERBOSE_MESSAGES, value);
}

// Typed from 005b6f70
pub fn read_u8_005b6f70(e: &mut Engine) -> u8 {
    const VERBOSE_MESSAGES: u32 = 0x011f_158c;
    e.mem.u8(VERBOSE_MESSAGES)
}

// Typed from 005b7470
pub fn read_u8_005b7470(e: &mut Engine) -> u8 {
    const EMOTIONS_FLAG: u32 = 0x0119_b4e0;
    e.mem.u8(EMOTIONS_FLAG)
}

// Typed from 005b7480
pub fn write_u8_005b7480(e: &mut Engine, value: u8) {
    const EMOTIONS_FLAG: u32 = 0x0119_b4e0;
    e.mem.set_u8(EMOTIONS_FLAG, value);
}

// Typed from 005b9150
pub fn write_u8_005b9150(e: &mut Engine, value: u8) {
    const CONVERSATION_STATS_FLAG: u32 = 0x011c_beac;
    e.mem.set_u8(CONVERSATION_STATS_FLAG, value);
}

// Typed from 005b9160
pub fn read_u8_005b9160(e: &mut Engine) -> u8 {
    const CONVERSATION_STATS_FLAG: u32 = 0x011c_beac;
    e.mem.u8(CONVERSATION_STATS_FLAG)
}

// Typed from 005b9200
pub fn write_u8_005b9200(e: &mut Engine, value: u8) {
    const MAGIC_STATS_FLAG: u32 = 0x011c_3534;
    e.mem.set_u8(MAGIC_STATS_FLAG, value);
}

// Typed from 005b9210
pub fn read_u8_005b9210(e: &mut Engine) -> u8 {
    const MAGIC_STATS_FLAG: u32 = 0x011c_3534;
    e.mem.u8(MAGIC_STATS_FLAG)
}

// Typed from 005b92e0
pub fn read_u32_005b92e0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x59c;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 005ba180
pub fn read_u8_005ba180(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x220;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005ba360
pub fn read_u8_005ba360(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x21d;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005ba540
pub fn read_u8_005ba540(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xb1;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005ba740
pub fn read_u8_005ba740(e: &mut Engine) -> u8 {
    const LITE_BRITE_FLAG: u32 = 0x011f_91a7;
    e.mem.u8(LITE_BRITE_FLAG)
}

// Typed from 005ba750
pub fn write_u8_005ba750(e: &mut Engine, value: u8) {
    const LITE_BRITE_FLAG: u32 = 0x011f_91a7;
    e.mem.set_u8(LITE_BRITE_FLAG, value);
}

// Typed from 005bac80
pub fn write_u32_005bac80(e: &mut Engine, value: u32) {
    const SCENE_GRAPH_CALLBACK_GLOBAL: u32 = 0x011c_6f18;
    e.mem.set_u32(SCENE_GRAPH_CALLBACK_GLOBAL, value);
}

// Typed from 005bb4d0
pub fn read_u8_005bb4d0(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 6;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005bd5b0
pub fn read_u32_005bd5b0(e: &mut Engine) -> u32 {
    const DEBUG_LINE_ARRAY: u32 = 0x011f_33f8;
    e.mem.u32(DEBUG_LINE_ARRAY)
}

// Typed from 005be4d0
pub fn read_u32_005be4d0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x7b8;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 005bf7f0
pub fn write_u32_005bf7f0(e: &mut Engine, value: u32) {
    const GLOBAL_011F91B4: u32 = 0x011f_91b4;
    e.mem.set_u32(GLOBAL_011F91B4, value);
}

// Typed from 005bf800
pub fn write_u8_005bf800(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x124;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005bf8b0
pub fn read_u8_005bf8b0(e: &mut Engine) -> u8 {
    const GLOBAL_011F91DC: u32 = 0x011f_91dc;
    e.mem.u8(GLOBAL_011F91DC)
}

// Typed from 005bf8c0
pub fn write_u8_005bf8c0(e: &mut Engine, value: u8) {
    const GLOBAL_011F91DC: u32 = 0x011f_91dc;
    e.mem.set_u8(GLOBAL_011F91DC, value);
}

// Typed from 005bf9c0
pub fn write_u8_005bf9c0(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x18;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005bfbb0
pub fn write_f32_005bfbb0(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x58;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 005bfbd0
pub fn write_f32_005bfbd0(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x60;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 005c02f0
pub fn read_u32_005c02f0(e: &mut Engine) -> u32 {
    const GLOBAL_011CA830: u32 = 0x011c_a830;
    e.mem.u32(GLOBAL_011CA830)
}

// Typed from 005c1490
pub fn read_u32_005c1490(e: &mut Engine) -> u32 {
    const AREA_EFFECT_SEQUENCE_NAME: u32 = 0x011c_61c4;
    e.mem.u32(AREA_EFFECT_SEQUENCE_NAME)
}

// Typed from 005c1a30
pub fn write_u8_005c1a30(e: &mut Engine, this: Ptr, flag: u8) {
    const FIELD: u32 = 0x7c4;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), flag);
}

// Typed from 005c1ae0
pub fn write_u8_005c1ae0(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x125;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 005c25e0
pub fn write_u8_005c25e0(e: &mut Engine, value: u8) {
    const GLOBAL_FLAG_011CABB8: u32 = 0x011c_abb8;
    e.mem.set_u8(GLOBAL_FLAG_011CABB8, value);
}

// Typed from 005c42d0
pub fn read_u8_005c42d0(e: &mut Engine) -> u8 {
    const FLAG_011DEA2D: u32 = 0x011d_ea2d;
    e.mem.u8(FLAG_011DEA2D)
}

// Typed from 005c59c0
pub fn write_f32_005c59c0(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x670;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 005c59e0
pub fn write_f32_005c59e0(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x674;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 005c5a50
pub fn read_u32_005c5a50(e: &mut Engine) -> u32 {
    const CALLBACK_GLOBAL: u32 = 0x011f_91f4;
    e.mem.u32(CALLBACK_GLOBAL)
}

// Typed from 005c5a60
pub fn write_u32_005c5a60(e: &mut Engine, value: u32) {
    const CALLBACK_GLOBAL: u32 = 0x011f_91f4;
    e.mem.set_u32(CALLBACK_GLOBAL, value);
}

// Typed from 005c6b40
pub fn write_u8_005c6b40(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x240;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005c7870
pub fn read_u8_005c7870(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x75c;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005cde20
pub fn read_i32_005cde20(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD: u32 = 0x654;
    e.mem.i32(this.addr().wrapping_add(FIELD))
}

// Typed from 005ce9d0
pub fn write_u8_005ce9d0(e: &mut Engine, this: Ptr, flag: u8) {
    const FIELD: u32 = 0x125;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), flag);
}

// Typed from 005d0b80
pub fn write_u8_005d0b80(e: &mut Engine, this: Ptr, flag: u8) {
    const FIELD: u32 = 0x80;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), flag);
}

// Typed from 005d10f0
pub fn read_f32_005d10f0(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x544;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 005d1590
pub fn write_u8_005d1590(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x66e;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005d43c0
pub fn member_address_005d43c0(_e: &mut Engine, this: u32) -> u32 {
    const OFFSET: u32 = 0x44;
    this.wrapping_add(OFFSET)
}

// Typed from 005d4ee0
pub fn read_u8_005d4ee0(e: &mut Engine, this: u32) -> u8 {
    const FIELD: u32 = 0x3a;
    e.mem.u8(this.wrapping_add(FIELD))
}

// Typed from 005d5610
pub fn write_u8_005d5610(e: &mut Engine, this: u32, value: u8) {
    const FIELD: u32 = 0x184;
    e.mem.set_u8(this.wrapping_add(FIELD), value);
}

// Typed from 005d7930
pub fn write_u8_005d7930(e: &mut Engine, value: u8) {
    const SWITCH_FLAG_0118ABB0: u32 = 0x0118_abb0;
    e.mem.set_u8(SWITCH_FLAG_0118ABB0, value);
}

// Typed from 005d9660
pub fn constant_005d9660(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 4;
    RESULT
}

// Typed from 005d9f70
pub fn write_u32_005d9f70(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x1b4;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005d9f90
pub fn read_u32_005d9f90(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x1b4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 005da7d0
pub fn read_u32_005da7d0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x508;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 005da7f0
pub fn read_u32_005da7f0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x504;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 005dadd0
pub fn write_u8_005dadd0(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xdf2;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005db260
pub fn write_u32_005db260(e: &mut Engine, value: u32) {
    const WORD_AT_11DCFA8: u32 = 0x011d_cfa8;
    e.mem.set_u32(WORD_AT_11DCFA8, value);
}

// Typed from 005db280
pub fn write_u32_005db280(e: &mut Engine) {
    const WORD_AT_11DCFA8: u32 = 0x011d_cfa8;
    e.mem.set_u32(WORD_AT_11DCFA8, 0);
}

// Typed from 005db4c0
pub fn write_u8_005db4c0(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x16c;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005db6e0
pub fn write_u8_005db6e0(e: &mut Engine, value: u8) {
    const BYTE_AT_11F5AF1: u32 = 0x011f_5af1;
    e.mem.set_u8(BYTE_AT_11F5AF1, value);
}

// Typed from 005dc710
pub fn write_u8_005dc710(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x7c7;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005dc960
pub fn read_u8_005dc960(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 1;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005dc980
pub fn read_u8_005dc980(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x64;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005dd520
pub fn write_u8_005dd520(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xd4;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005dd540
pub fn write_u8_005dd540(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xe3;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005dd860
pub fn write_u8_005dd860(e: &mut Engine, value: u8) {
    const FACE_GEN_MODE_BYTE: u32 = 0x011d_59e0;
    e.mem.set_u8(FACE_GEN_MODE_BYTE, value);
}

// Typed from 005de240
pub fn write_u16_005de240(e: &mut Engine, value: u16) {
    const COMMAND_VALUE_011AE75C: u32 = 0x011a_e75c;
    e.mem.set_u16(COMMAND_VALUE_011AE75C, value);
}

// Typed from 005de2c0
pub fn write_u16_005de2c0(e: &mut Engine, value: u16) {
    const COMMAND_VALUE_011AFA9C: u32 = 0x011a_fa9c;
    e.mem.set_u16(COMMAND_VALUE_011AFA9C, value);
}

// Typed from 005de410
pub fn write_u32_005de410(e: &mut Engine, value: u32) {
    const TASK_THREAD_PAUSE_SLEEP: u32 = 0x011a_f708;
    e.mem.set_u32(TASK_THREAD_PAUSE_SLEEP, value);
}

// Typed from 005de490
pub fn write_u32_005de490(e: &mut Engine, value: u32) {
    const TASK_THREAD_UPDATE_SLEEP: u32 = 0x011a_f710;
    e.mem.set_u32(TASK_THREAD_UPDATE_SLEEP, value);
}

// Typed from 005de9b0
pub fn write_u8_005de9b0(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0xe38;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 005def70
pub fn read_u32_005def70(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x70;
    const MASK: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK
}

// Typed from 005df5b0
pub fn member_address_005df5b0(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0xde0;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 005e0080
pub fn write_u8_005e0080(e: &mut Engine, value: u8) {
    const STORED_FLAG_011DD437: u32 = 0x011d_d437;
    e.mem.set_u8(STORED_FLAG_011DD437, value);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_5e40, constant_005b5e40() -> u32),
        entry!(0x005b_6cb0, write_u8_005b6cb0(Ptr)),
        entry!(0x005b_6f60, write_u8_005b6f60(u8)),
        entry!(0x005b_6f70, read_u8_005b6f70() -> u8),
        entry!(0x005b_7470, read_u8_005b7470() -> u8),
        entry!(0x005b_7480, write_u8_005b7480(u8)),
        entry!(0x005b_9150, write_u8_005b9150(u8)),
        entry!(0x005b_9160, read_u8_005b9160() -> u8),
        entry!(0x005b_9200, write_u8_005b9200(u8)),
        entry!(0x005b_9210, read_u8_005b9210() -> u8),
        entry!(0x005b_92e0, read_u32_005b92e0(Ptr) -> u32),
        entry!(0x005b_a180, read_u8_005ba180(Ptr) -> u8),
        entry!(0x005b_a360, read_u8_005ba360(Ptr) -> u8),
        entry!(0x005b_a540, read_u8_005ba540(Ptr) -> u8),
        entry!(0x005b_a740, read_u8_005ba740() -> u8),
        entry!(0x005b_a750, write_u8_005ba750(u8)),
        entry!(0x005b_ac80, write_u32_005bac80(u32)),
        entry!(0x005b_b4d0, read_u8_005bb4d0(Ptr) -> u8),
        entry!(0x005b_d5b0, read_u32_005bd5b0() -> u32),
        entry!(0x005b_e4d0, read_u32_005be4d0(Ptr) -> u32),
        entry!(0x005b_f7f0, write_u32_005bf7f0(u32)),
        entry!(0x005b_f800, write_u8_005bf800(Ptr, u8)),
        entry!(0x005b_f8b0, read_u8_005bf8b0() -> u8),
        entry!(0x005b_f8c0, write_u8_005bf8c0(u8)),
        entry!(0x005b_f9c0, write_u8_005bf9c0(Ptr, u8)),
        entry!(0x005b_fbb0, write_f32_005bfbb0(Ptr, f32)),
        entry!(0x005b_fbd0, write_f32_005bfbd0(Ptr, f32)),
        entry!(0x005c_02f0, read_u32_005c02f0() -> u32),
        entry!(0x005c_1490, read_u32_005c1490() -> u32),
        entry!(0x005c_1a30, write_u8_005c1a30(Ptr, u8)),
        entry!(0x005c_1ae0, write_u8_005c1ae0(Ptr)),
        entry!(0x005c_25e0, write_u8_005c25e0(u8)),
        entry!(0x005c_42d0, read_u8_005c42d0() -> u8),
        entry!(0x005c_59c0, write_f32_005c59c0(Ptr, f32)),
        entry!(0x005c_59e0, write_f32_005c59e0(Ptr, f32)),
        entry!(0x005c_5a50, read_u32_005c5a50() -> u32),
        entry!(0x005c_5a60, write_u32_005c5a60(u32)),
        entry!(0x005c_6b40, write_u8_005c6b40(Ptr, u8)),
        entry!(0x005c_7870, read_u8_005c7870(Ptr) -> u8),
        entry!(0x005c_de20, read_i32_005cde20(Ptr) -> i32),
        entry!(0x005c_e9d0, write_u8_005ce9d0(Ptr, u8)),
        entry!(0x005d_0b80, write_u8_005d0b80(Ptr, u8)),
        entry!(0x005d_10f0, read_f32_005d10f0(Ptr) -> f32),
        entry!(0x005d_1590, write_u8_005d1590(Ptr, u8)),
        entry!(0x005d_43c0, member_address_005d43c0(u32) -> u32),
        entry!(0x005d_4ee0, read_u8_005d4ee0(u32) -> u8),
        entry!(0x005d_5610, write_u8_005d5610(u32, u8)),
        entry!(0x005d_7930, write_u8_005d7930(u8)),
        entry!(0x005d_9660, constant_005d9660() -> u32),
        entry!(0x005d_9f70, write_u32_005d9f70(Ptr, u32)),
        entry!(0x005d_9f90, read_u32_005d9f90(Ptr) -> u32),
        entry!(0x005d_a7d0, read_u32_005da7d0(Ptr) -> u32),
        entry!(0x005d_a7f0, read_u32_005da7f0(Ptr) -> u32),
        entry!(0x005d_add0, write_u8_005dadd0(Ptr, u8)),
        entry!(0x005d_b260, write_u32_005db260(u32)),
        entry!(0x005d_b280, write_u32_005db280()),
        entry!(0x005d_b4c0, write_u8_005db4c0(Ptr, u8)),
        entry!(0x005d_b6e0, write_u8_005db6e0(u8)),
        entry!(0x005d_c710, write_u8_005dc710(Ptr, u8)),
        entry!(0x005d_c960, read_u8_005dc960(Ptr) -> u8),
        entry!(0x005d_c980, read_u8_005dc980(Ptr) -> u8),
        entry!(0x005d_d520, write_u8_005dd520(Ptr, u8)),
        entry!(0x005d_d540, write_u8_005dd540(Ptr, u8)),
        entry!(0x005d_d860, write_u8_005dd860(u8)),
        entry!(0x005d_e240, write_u16_005de240(u16)),
        entry!(0x005d_e2c0, write_u16_005de2c0(u16)),
        entry!(0x005d_e410, write_u32_005de410(u32)),
        entry!(0x005d_e490, write_u32_005de490(u32)),
        entry!(0x005d_e9b0, write_u8_005de9b0(Ptr)),
        entry!(0x005d_ef70, read_u32_005def70(Ptr) -> u32),
        entry!(0x005d_f5b0, member_address_005df5b0(Ptr) -> Ptr),
        entry!(0x005e_0080, write_u8_005e0080(u8)),
    ]
}
