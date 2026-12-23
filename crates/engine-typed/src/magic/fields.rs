//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 0040ca30
pub fn return_constant_1(_e: &mut Engine, _unused_0: u32) -> i32 {
    const RESULT: i32 = 6;
    RESULT
}

// Typed from 0040df90
pub fn return_zero_1(_e: &mut Engine) -> u32 {
    0
}

// Typed from 0040e500
pub fn spellitem_write_u32_at_38(e: &mut Engine, this: Ptr, cost: u32) {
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
pub fn bstecreatetask_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011f_5afc;
    RESULT
}

// Typed from 00682800
pub fn bstempeffect_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_6a44;
    RESULT
}

// Typed from 00682ac0
pub fn bstempeffectdebris_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_6a90;
    RESULT
}

// Typed from 00683850
pub fn bstempeffectdebris_write_vtable_list_base(e: &mut Engine, this: Ptr) {
    const VTABLE_LIST_BASE: u32 = 0x0106_9968;
    e.mem.set_u32(this.addr(), VTABLE_LIST_BASE);
}

// Typed from 006838a0
pub fn bstempeffectgeometrydecal_return_constant_1(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_6b04;
    RESULT
}

// Typed from 00683a60
pub fn bstempeffectgeometrydecal_read_global_u32(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011f_5b04;
    e.mem.u32(GLOBAL)
}

// Typed from 00688460
pub fn bstempeffectgeometrydecal_read_transient_name_word(e: &mut Engine) -> u32 {
    const TRANSIENT_NAME_WORD: u32 = 0x011c_6228;
    e.mem.u32(TRANSIENT_NAME_WORD)
}

// Typed from 00688590
pub fn bstempeffectgeometrydecal_return_constant_2(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011f_5b2c;
    RESULT
}

// Typed from 006885d0
pub fn bstempeffectgeometrydecal_return_constant_3(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011f_49d8;
    RESULT
}

// Typed from 00688f80
pub fn bstempeffectparticle_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_6b84;
    RESULT
}

// Typed from 0068a810
pub fn bstempeffectparticle_read_u32_at_4c(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x4c;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 0068a830
pub fn bstempeffectparticle_read_u32_at_50(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x50;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 0068c8b0
pub fn bstempeffectsimpledecal_write_f32_at_e8(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0xe8;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 0068c8d0
pub fn bstempeffectsimpledecal_read_permanent_name_word(e: &mut Engine) -> u32 {
    const PERMANENT_NAME_WORD: u32 = 0x011c_622c;
    e.mem.u32(PERMANENT_NAME_WORD)
}

// Typed from 0081b6b0
pub fn magichiteffect_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_c6b4;
    RESULT
}

// Typed from 0081c5f0
pub fn magicmodelhiteffect_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_c724;
    RESULT
}

// Typed from 0081f310
pub fn magicshaderhiteffect_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011d_c804;
    RESULT
}

// Typed from 00820b50
pub fn magicshaderhiteffect_member_address_at_11c(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x11c;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00820b90
pub fn magicshaderhiteffect_write_u32_at_64_1(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x64;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 00820bb0
pub fn magicshaderhiteffect_write_u32_at_64_2(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x64;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 00820bd0
pub fn magicshaderhiteffect_write_u8_at_6c(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x6c;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00820bf0
pub fn magicshaderhiteffect_read_u32_at_6a4(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x6a4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00821640
pub fn magicshaderhiteffect_read_f32_at_134(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x134;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00821660
pub fn magicshaderhiteffect_read_f32_at_138(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x138;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00821680
pub fn magicshaderhiteffect_read_f32_at_140(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x140;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 008216a0
pub fn magicshaderhiteffect_read_f32_at_148(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x148;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_ca30, return_constant_1(u32) -> i32),
        entry!(0x0040_df90, return_zero_1() -> u32),
        entry!(0x0040_e500, spellitem_write_u32_at_38(Ptr, u32)),
        entry!(
            0x0041_fd00,
            non_actor_magic_caster_set_current_spell(Ptr, u32)
        ),
        entry!(0x0061_9b40, bs_temp_effect_debris_get_is_foreground_effect(Ptr) -> u8),
        entry!(0x0068_2480, bstecreatetask_return_constant(Ptr) -> u32),
        entry!(0x0068_2800, bstempeffect_return_constant(Ptr) -> u32),
        entry!(0x0068_2ac0, bstempeffectdebris_return_constant(Ptr) -> u32),
        entry!(0x0068_3850, bstempeffectdebris_write_vtable_list_base(Ptr)),
        entry!(0x0068_38a0, bstempeffectgeometrydecal_return_constant_1(Ptr) -> u32),
        entry!(0x0068_3a60, bstempeffectgeometrydecal_read_global_u32() -> u32),
        entry!(0x0068_8460, bstempeffectgeometrydecal_read_transient_name_word() -> u32),
        entry!(0x0068_8590, bstempeffectgeometrydecal_return_constant_2(Ptr) -> u32),
        entry!(0x0068_85d0, bstempeffectgeometrydecal_return_constant_3(Ptr) -> u32),
        entry!(0x0068_8f80, bstempeffectparticle_return_constant(Ptr) -> u32),
        entry!(0x0068_a810, bstempeffectparticle_read_u32_at_4c(Ptr) -> u32),
        entry!(0x0068_a830, bstempeffectparticle_read_u32_at_50(Ptr) -> u32),
        entry!(
            0x0068_c8b0,
            bstempeffectsimpledecal_write_f32_at_e8(Ptr, f32)
        ),
        entry!(0x0068_c8d0, bstempeffectsimpledecal_read_permanent_name_word() -> u32),
        entry!(0x0081_b6b0, magichiteffect_return_constant(Ptr) -> u32),
        entry!(0x0081_c5f0, magicmodelhiteffect_return_constant(Ptr) -> u32),
        entry!(0x0081_f310, magicshaderhiteffect_return_constant(Ptr) -> u32),
        entry!(0x0082_0b50, magicshaderhiteffect_member_address_at_11c(Ptr) -> u32),
        entry!(0x0082_0b90, magicshaderhiteffect_write_u32_at_64_1(Ptr)),
        entry!(0x0082_0bb0, magicshaderhiteffect_write_u32_at_64_2(Ptr)),
        entry!(0x0082_0bd0, magicshaderhiteffect_write_u8_at_6c(Ptr, u8)),
        entry!(0x0082_0bf0, magicshaderhiteffect_read_u32_at_6a4(Ptr) -> u32),
        entry!(0x0082_1640, magicshaderhiteffect_read_f32_at_134(Ptr) -> f32),
        entry!(0x0082_1660, magicshaderhiteffect_read_f32_at_138(Ptr) -> f32),
        entry!(0x0082_1680, magicshaderhiteffect_read_f32_at_140(Ptr) -> f32),
        entry!(0x0082_16a0, magicshaderhiteffect_read_f32_at_148(Ptr) -> f32),
    ]
}
