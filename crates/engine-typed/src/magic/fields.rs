//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 0040ca30
pub fn constant_0040ca30(_e: &mut Engine, _unused_0: u32) -> i32 {
    const RESULT: i32 = 6;
    RESULT
}

// Typed from 0040df90
pub fn constant_0040df90(_e: &mut Engine) -> u32 {
    0
}

// Typed from 0040e500
pub fn write_u32_0040e500(e: &mut Engine, this: Ptr, cost: u32) {
    const FIELD: u32 = 0x38;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), cost);
}

// Typed from 0041fd00
pub fn non_actor_magic_caster_set_current_spell(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0xc;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00619b40
pub fn bs_temp_effect_debris_get_is_foreground_effect(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x22;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00682480
pub fn constant_00682480(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011f_5afc;
    RESULT
}

// Typed from 00682800
pub fn constant_00682800(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_6a44;
    RESULT
}

// Typed from 00682ac0
pub fn constant_00682ac0(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_6a90;
    RESULT
}

// Typed from 00683850
pub fn write_u32_00683850(e: &mut Engine, this: Ptr) {
    const VTABLE_LIST_BASE_01069968: u32 = 0x0106_9968;
    e.mem.set_u32(this.addr(), VTABLE_LIST_BASE_01069968);
}

// Typed from 006838a0
pub fn constant_006838a0(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_6b04;
    RESULT
}

// Typed from 00683a60
pub fn read_u32_00683a60(e: &mut Engine) -> u32 {
    const GLOBAL_011F5B04: u32 = 0x011f_5b04;
    e.mem.u32(GLOBAL_011F5B04)
}

// Typed from 00688460
pub fn read_u32_00688460(e: &mut Engine) -> u32 {
    const TRANSIENT_NAME_WORD: u32 = 0x011c_6228;
    e.mem.u32(TRANSIENT_NAME_WORD)
}

// Typed from 00688590
pub fn constant_00688590(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011f_5b2c;
    RESULT
}

// Typed from 006885d0
pub fn constant_006885d0(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011f_49d8;
    RESULT
}

// Typed from 00688f80
pub fn constant_00688f80(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_6b84;
    RESULT
}

// Typed from 0068a810
pub fn read_u32_0068a810(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x4c;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 0068a830
pub fn read_u32_0068a830(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x50;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 0068c8b0
pub fn write_f32_0068c8b0(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0xe8;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 0068c8d0
pub fn read_u32_0068c8d0(e: &mut Engine) -> u32 {
    const PERMANENT_NAME_WORD: u32 = 0x011c_622c;
    e.mem.u32(PERMANENT_NAME_WORD)
}

// Typed from 0081b6b0
pub fn constant_0081b6b0(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_c6b4;
    RESULT
}

// Typed from 0081c5f0
pub fn constant_0081c5f0(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_c724;
    RESULT
}

// Typed from 0081f310
pub fn constant_0081f310(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_c804;
    RESULT
}

// Typed from 00820b50
pub fn member_address_00820b50(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x11c;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00820b90
pub fn write_u32_00820b90(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x64;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 00820bb0
pub fn write_u32_00820bb0(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x64;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 00820bd0
pub fn write_u8_00820bd0(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x6c;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00820bf0
pub fn read_u32_00820bf0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x6a4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00821640
pub fn read_f32_00821640(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x134;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00821660
pub fn read_f32_00821660(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x138;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00821680
pub fn read_f32_00821680(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x140;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 008216a0
pub fn read_f32_008216a0(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x148;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_ca30, constant_0040ca30(u32) -> i32),
        entry!(0x0040_df90, constant_0040df90() -> u32),
        entry!(0x0040_e500, write_u32_0040e500(Ptr, u32)),
        entry!(
            0x0041_fd00,
            non_actor_magic_caster_set_current_spell(Ptr, u32)
        ),
        entry!(0x0061_9b40, bs_temp_effect_debris_get_is_foreground_effect(Ptr) -> u8),
        entry!(0x0068_2480, constant_00682480(Ptr) -> u32),
        entry!(0x0068_2800, constant_00682800(Ptr) -> u32),
        entry!(0x0068_2ac0, constant_00682ac0(Ptr) -> u32),
        entry!(0x0068_3850, write_u32_00683850(Ptr)),
        entry!(0x0068_38a0, constant_006838a0(Ptr) -> u32),
        entry!(0x0068_3a60, read_u32_00683a60() -> u32),
        entry!(0x0068_8460, read_u32_00688460() -> u32),
        entry!(0x0068_8590, constant_00688590(Ptr) -> u32),
        entry!(0x0068_85d0, constant_006885d0(Ptr) -> u32),
        entry!(0x0068_8f80, constant_00688f80(Ptr) -> u32),
        entry!(0x0068_a810, read_u32_0068a810(Ptr) -> u32),
        entry!(0x0068_a830, read_u32_0068a830(Ptr) -> u32),
        entry!(0x0068_c8b0, write_f32_0068c8b0(Ptr, f32)),
        entry!(0x0068_c8d0, read_u32_0068c8d0() -> u32),
        entry!(0x0081_b6b0, constant_0081b6b0(Ptr) -> u32),
        entry!(0x0081_c5f0, constant_0081c5f0(Ptr) -> u32),
        entry!(0x0081_f310, constant_0081f310(Ptr) -> u32),
        entry!(0x0082_0b50, member_address_00820b50(Ptr) -> u32),
        entry!(0x0082_0b90, write_u32_00820b90(Ptr)),
        entry!(0x0082_0bb0, write_u32_00820bb0(Ptr)),
        entry!(0x0082_0bd0, write_u8_00820bd0(Ptr, u8)),
        entry!(0x0082_0bf0, read_u32_00820bf0(Ptr) -> u32),
        entry!(0x0082_1640, read_f32_00821640(Ptr) -> f32),
        entry!(0x0082_1660, read_f32_00821660(Ptr) -> f32),
        entry!(0x0082_1680, read_f32_00821680(Ptr) -> f32),
        entry!(0x0082_16a0, read_f32_008216a0(Ptr) -> f32),
    ]
}
