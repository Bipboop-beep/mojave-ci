//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 00401500
pub fn read_u8_00401500(e: &mut Engine) -> u8 {
    const BYTE_ORDER_FLAG_011C54BA: u32 = 0x011c_54ba;
    e.mem.u8(BYTE_ORDER_FLAG_011C54BA)
}

// Typed from 00402d30
pub fn construct_base_component(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_1d68;
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 0044dee0
pub fn construct_zero_word(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    this
}

// Typed from 0044faa0
pub fn member_address_0044faa0(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x10c;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00460170
pub fn write_u32_00460170(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x88;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 00460250
pub fn read_u32_00460250(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 1;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00460340
pub fn read_u32_00460340(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 2;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00462270
pub fn member_address_00462270(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x240;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00462e60
pub fn write_u8_00462e60(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x428;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00462e80
pub fn member_address_00462e80(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x124;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00462ea0
pub fn member_address_00462ea0(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x29c;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00464d30
pub fn write_u8_00464d30(e: &mut Engine, this: Ptr, loading: u8) {
    const FIELD: u32 = 0x620;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), loading);
}

// Typed from 00464db0
pub fn read_u8_00464db0(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x428;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00464dd0
pub fn read_u32_00464dd0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x3e0;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00464df0
pub fn member_address_00464df0(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x3ec;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00464e10
pub fn member_address_00464e10(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x878;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00464e30
pub fn member_address_00464e30(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x6a8;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00464f30
pub fn identity_00464f30(_e: &mut Engine, value: u32) -> u32 {
    value
}

// Typed from 00467bb0
pub fn read_u32_00467bb0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x264;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 004694c0
pub fn read_f32_004694c0(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x3dc;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 0046a060
pub fn read_u32_0046a060(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 0x20;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0046dcc0
pub fn write_u8_0046dcc0(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xf4;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0046dce0
pub fn write_f32_0046dce0(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x24;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 0046e8c0
pub fn read_u8_0046e8c0(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x100;
    const MASK: u8 = 0x20;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0046f070
pub fn read_u32_0046f070(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 2;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0046fdf0
pub fn constant_0046fdf0(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00470bb0
pub fn constant_00470bb0(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 0xf;
    RESULT
}

// Typed from 00471f70
pub fn read_u32_00471f70(e: &mut Engine) -> u32 {
    const STREAM_OBJECT: u32 = 0x011f_6078;
    e.mem.u32(STREAM_OBJECT)
}

// Typed from 00472380
pub fn read_u32_00472380(e: &mut Engine, file: Ptr) -> u32 {
    const FIELD: u32 = 0x150;
    e.mem.u32(file.addr().wrapping_add(FIELD))
}

// Typed from 00473070
pub fn read_u32_00473070(e: &mut Engine, _unused_this: Ptr) -> u32 {
    const SAVE_BUFFER: u32 = 0x011c_54cc;
    e.mem.u32(SAVE_BUFFER)
}

// Typed from 00473080
pub fn read_u32_00473080(e: &mut Engine, _unused_this: Ptr) -> u32 {
    const SAVE_BUFFER_SIZE: u32 = 0x011c_54d0;
    e.mem.u32(SAVE_BUFFER_SIZE)
}

// Typed from 00473880
pub fn constant_00473880(_e: &mut Engine, _unused_this: Ptr) -> bool {
    false
}

// Typed from 00473d00
pub fn constant_00473d00(
    _e: &mut Engine,
    _unused_this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> bool {
    true
}

// Typed from 00476c70
pub fn write_u32_00476c70(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0xe0;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004772e0
pub fn read_u32_004772e0(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_61d8;
    e.mem.u32(GLOBAL)
}

// Typed from 00477ba0
pub fn read_u32_00477ba0(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 0x0080_0000;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0047a500
pub fn read_u32_0047a500(e: &mut Engine) -> u32 {
    const OPEN_SEQUENCE_NAME: u32 = 0x011c_61dc;
    e.mem.u32(OPEN_SEQUENCE_NAME)
}

// Typed from 0047a510
pub fn read_u32_0047a510(e: &mut Engine) -> u32 {
    const CLOSE_SEQUENCE_NAME: u32 = 0x011c_61e0;
    e.mem.u32(CLOSE_SEQUENCE_NAME)
}

// Typed from 0047bcf0
pub fn read_u8_0047bcf0(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x100;
    const MASK: u8 = 0x80;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK == 0
}

// Typed from 0047fe10
pub fn tes_attack_damage_form_initialize_data_component(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 4;
    e.mem.set_u16(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 0047ff30
pub fn tes_attack_damage_form_get_attack_damage(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 4;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 00480d10
pub fn tes_biped_model_form_is_power_armor(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u8 = 0x20;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00480d30
pub fn read_u8_00480d30(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u8 = 4;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00480d90
pub fn tes_biped_model_form_get_playable(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u8 = 0x40;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK == 0
}

// Typed from 00482f20
pub fn read_u8_00482f20(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x620;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00483170
pub fn write_u16_00483170(e: &mut Engine, this: Ptr, value: u16) {
    const FIELD: u32 = 8;
    e.mem.set_u16(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00487220
pub fn tes_health_form_initialize_data_component(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 4;
    const INITIAL: u32 = 0x64;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), INITIAL);
}

// Typed from 004898e0
pub fn read_u8_004898e0(e: &mut Engine) -> u8 {
    const WARN_FLAG_BYTE: u32 = 0x011a_cdf8;
    e.mem.u8(WARN_FLAG_BYTE)
}

// Typed from 0048bad0
pub fn tes_reaction_form_initialize_data_component(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0xc;
    const INITIAL: u8 = 8;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), INITIAL);
}

// Typed from 004938c0
pub fn read_u8_004938c0(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x384;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 004a60f0
pub fn use_weapon_actor_package_data_get_package_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x10;
    RESULT
}

// Typed from 004a7cd0
pub fn write_u32_004a7cd0(e: &mut Engine, this: Ptr) {
    const BGS_SCENE_INFO_VTABLE: u32 = 0x0101_ec68;
    e.mem.set_u32(this.addr(), BGS_SCENE_INFO_VTABLE);
}

// Typed from 004a82c0
pub fn read_u8_004a82c0(e: &mut Engine) -> bool {
    const CLEAR_TEXTURE_TRACKER: u32 = 0x0118_868c;
    e.mem.u8(CLEAR_TEXTURE_TRACKER) != 0
}

// Typed from 004b5150
pub fn bhk_serializable_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const BHK_SERIALIZABLE_RTTI: u32 = 0x0126_8134;
    BHK_SERIALIZABLE_RTTI
}

// Typed from 004b5190
pub fn bhk_action_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const BHK_ACTION_RTTI: u32 = 0x0126_8158;
    BHK_ACTION_RTTI
}

// Typed from 004b51d0
pub fn bhk_unary_action_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const BHK_UNARY_ACTION_RTTI: u32 = 0x0126_811c;
    BHK_UNARY_ACTION_RTTI
}

// Typed from 004b5210
pub fn bhk_mouse_spring_action_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const BHK_MOUSE_SPRING_ACTION_RTTI: u32 = 0x0126_812c;
    BHK_MOUSE_SPRING_ACTION_RTTI
}

// Typed from 004b5220
pub fn constant_004b5220(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x40;
    RESULT
}

// Typed from 004b5f60
pub fn read_u32_004b5f60(e: &mut Engine) -> u32 {
    const MARKER_WORD_A: u32 = 0x011c_61f0;
    e.mem.u32(MARKER_WORD_A)
}

// Typed from 004b5f70
pub fn read_u32_004b5f70(e: &mut Engine) -> u32 {
    const MARKER_WORD_B: u32 = 0x011c_61f4;
    e.mem.u32(MARKER_WORD_B)
}

// Typed from 004b5f80
pub fn read_u32_004b5f80(e: &mut Engine) -> u32 {
    const MARKER_WORD_C: u32 = 0x011c_61f8;
    e.mem.u32(MARKER_WORD_C)
}

// Typed from 004b5f90
pub fn read_u32_004b5f90(e: &mut Engine) -> u32 {
    const MARKER_WORD_D: u32 = 0x011c_61fc;
    e.mem.u32(MARKER_WORD_D)
}

// Typed from 004b9e00
pub fn grid_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    const GRID_ARRAY_VTABLE: u32 = 0x0102_0634;
    e.mem.set_u32(this.addr(), GRID_ARRAY_VTABLE);
    this
}

// Typed from 004bc3d0
pub fn write_u32_004bc3d0(e: &mut Engine, value: u32) {
    const FLAG_BITS_011F91D8: u32 = 0x011f_91d8;
    e.mem.set_u32(FLAG_BITS_011F91D8, value);
}

// Typed from 004bc3e0
pub fn read_u32_004bc3e0(e: &mut Engine) -> u32 {
    const FLAG_BITS_011F91D8: u32 = 0x011f_91d8;
    e.mem.u32(FLAG_BITS_011F91D8)
}

// Typed from 004bc440
pub fn write_f32_004bc440(e: &mut Engine, value: f32) {
    const VALUE_SINGLE_011FD880: u32 = 0x011f_d880;
    e.mem.set_f32(VALUE_SINGLE_011FD880, value);
}

// Typed from 004bca60
pub fn read_u32_004bca60(e: &mut Engine, extra_list: Ptr) -> bool {
    const FIELD: u32 = 4;
    e.mem.u32(extra_list.addr().wrapping_add(FIELD)) == 0
}

// Typed from 004be180
pub fn read_f32_004be180(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x17c;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 004be580
pub fn read_u8_004be580(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x240;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 004bfd80
pub fn read_u8_004bfd80(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x180;
    const MASK: u8 = 1;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 004c0bd0
pub fn read_u8_004c0bd0(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u8 = 0x80;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 004c0cd0
pub fn write_u32_004c0cd0(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x1f0;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004c94d0
pub fn read_u8_004c94d0(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xac;
    const MASK: u8 = 2;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK == 0
}

// Typed from 004d5e00
pub fn constant_004d5e00(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 0x3eb;
    RESULT
}

// Typed from 004d8a00
pub fn read_u16_004d8a00(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x3c;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 004de890
pub fn read_u32_004de890(e: &mut Engine) -> Ptr {
    const SPLATTER_TAG: u32 = 0x011c_77e4;
    Ptr::new(e.mem.u32(SPLATTER_TAG))
}

// Typed from 004de8a0
pub fn write_f32_004de8a0(e: &mut Engine, value: f32) {
    const FLARE_OFFSET_SCALE: u32 = 0x011f_eda4;
    e.mem.set_f32(FLARE_OFFSET_SCALE, value);
}

// Typed from 004de8b0
pub fn write_f32_004de8b0(e: &mut Engine, value: f32) {
    const FLARE_MULT: u32 = 0x011a_d874;
    e.mem.set_f32(FLARE_MULT, value);
}

// Typed from 004de8c0
pub fn write_f32_004de8c0(e: &mut Engine, value: f32) {
    const FLARE_FADE_IN: u32 = 0x011a_d878;
    e.mem.set_f32(FLARE_FADE_IN, value);
}

// Typed from 004de8d0
pub fn read_f32_004de8d0(e: &mut Engine) -> f32 {
    const FLARE_FADE_IN: u32 = 0x011a_d878;
    e.mem.f32(FLARE_FADE_IN)
}

// Typed from 004e20b0
pub fn write_u8_004e20b0(e: &mut Engine, value: u8) {
    const WATER_BYTE_7B4: u32 = 0x011a_d7b4;
    e.mem.set_u8(WATER_BYTE_7B4, value);
}

// Typed from 004e20f0
pub fn write_u8_004e20f0(e: &mut Engine, value: u8) {
    const WATER_BYTE_1C4: u32 = 0x011f_91c4;
    e.mem.set_u8(WATER_BYTE_1C4, value);
}

// Typed from 004e2100
pub fn write_u8_004e2100(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x166;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004e2120
pub fn write_u8_004e2120(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x167;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004e2140
pub fn write_u32_004e2140(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x168;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004e2180
pub fn read_u8_004e2180(e: &mut Engine) -> u8 {
    const WATER_UNDERWATER: u32 = 0x011c_7a59;
    e.mem.u8(WATER_UNDERWATER)
}

// Typed from 004f9230
pub fn read_u32_004f9230(e: &mut Engine) -> Ptr {
    const SOUND_HANDLE_EXTRA_TAG: u32 = 0x011c_8058;
    Ptr::new(e.mem.u32(SOUND_HANDLE_EXTRA_TAG))
}

// Typed from 004fb970
pub fn read_u8_004fb970(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xd9;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 004fbb50
pub fn write_u32_004fbb50(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x58;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 004fbf00
pub fn write_u32_004fbf00(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x6c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004fcbd0
pub fn write_u8_004fcbd0(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x79a;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004fd3a0
pub fn read_u32_004fd3a0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x74;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 004fd3c0
pub fn read_u32_004fd3c0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x84;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 004fd400
pub fn read_u32_004fd400(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0xa0;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 004fd4f0
pub fn read_u32_004fd4f0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x60;
    const MASK: u32 = 0x001f_0000;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK
}

// Typed from 004febb0
pub fn write_u32_004febb0(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x74;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004febd0
pub fn write_u32_004febd0(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x7c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004febf0
pub fn write_u32_004febf0(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x94;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004ff7e0
pub fn write_u32_004ff7e0(e: &mut Engine, this: Ptr) -> Ptr {
    const SAVE_GAME_VTABLE: u32 = 0x0102_583c;
    e.mem.set_u32(this.addr(), SAVE_GAME_VTABLE);
    this
}

// Typed from 00502cb0
pub fn write_u32_00502cb0(e: &mut Engine, this: Ptr, form: u32) {
    const FIELD: u32 = 0xbc;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), form);
}

// Typed from 00503650
pub fn member_address_00503650(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0xa8;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 005039e0
pub fn read_u32_005039e0(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_6200;
    e.mem.u32(GLOBAL)
}

// Typed from 00504e60
pub fn member_address_00504e60(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x1e8;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00505c00
pub fn read_u8_00505c00(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x99;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00505c20
pub fn read_u8_00505c20(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x9a;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00506370
pub fn member_address_00506370(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x14c;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00506390
pub fn member_address_00506390(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x158;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 005063b0
pub fn member_address_005063b0(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x164;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00507740
pub fn write_u32_00507740(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x110;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00507760
pub fn write_u32_00507760(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x114;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00507b00
pub fn read_f32_00507b00(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x4c;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00507b20
pub fn read_f32_00507b20(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x118;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00507e10
pub fn read_f32_00507e10(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x8c;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00508050
pub fn read_f32_00508050(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x44;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00508070
pub fn read_f32_00508070(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x110;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00508100
pub fn read_f32_00508100(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x30;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00508120
pub fn read_f32_00508120(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x34;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 005081b0
pub fn read_f32_005081b0(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x58;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00508d70
pub fn read_u32_00508d70(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 0x2000;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 005094b0
pub fn read_u8_005094b0(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xe;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00509aa0
pub fn read_u8_00509aa0(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x4a;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00509b20
pub fn write_u16_00509b20(e: &mut Engine, this: Ptr, value: u16) {
    const FIELD: u32 = 0x4c;
    e.mem.set_u16(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0050c820
pub fn member_address_0050c820(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0xbc;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 0050c9e0
pub fn write_u32_0050c9e0(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0xb8;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0050d100
pub fn member_address_0050d100(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x9c;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 0050d1d0
pub fn read_u32_0050d1d0(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0050d1f0
pub fn read_u32_0050d1f0(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 0x40;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0050d210
pub fn read_u32_0050d210(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 0x80;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0050d230
pub fn read_u32_0050d230(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 0x100;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0050dd90
pub fn read_u32_0050dd90(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 1;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0050de10
pub fn read_u32_0050de10(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_620c;
    e.mem.u32(GLOBAL)
}

// Typed from 00510620
pub fn write_u32_00510620(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0102_9ee0;
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00514450
pub fn read_u8_00514450(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u8 = 8;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00514f30
pub fn member_address_00514f30(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0xc0;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00516bf0
pub fn read_u32_00516bf0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x90;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00519020
pub fn write_u32_00519020(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x688;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0051a980
pub fn write_u32_0051a980(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0xa8;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 0051cf90
pub fn ni_billboard_node_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011f_4aa0;
    RESULT
}

// Typed from 0051d150
pub fn constant_0051d150(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x0120_044c;
    RESULT
}

// Typed from 0051d1b0
pub fn constant_0051d1b0(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x0120_0444;
    RESULT
}

// Typed from 00524cb0
pub fn read_u32_00524cb0(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_621c;
    e.mem.u32(GLOBAL)
}

// Typed from 00524cc0
pub fn read_u32_00524cc0(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_6220;
    e.mem.u32(GLOBAL)
}

// Typed from 00524cd0
pub fn read_u8_00524cd0(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xd;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00524d10
pub fn read_u8_00524d10(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x64b;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00524d30
pub fn write_u8_00524d30(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x1f8;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00524d50
pub fn read_u8_00524d50(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x1f8;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00525420
pub fn read_u8_00525420(e: &mut Engine) -> u8 {
    const GLOBAL: u32 = 0x011d_ea2a;
    e.mem.u8(GLOBAL)
}

// Typed from 00525be0
pub fn read_u8_00525be0(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xb0;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0052cf80
pub fn ni_float_data_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const FLOAT_DATA_RTTI: u32 = 0x011f_3748;
    FLOAT_DATA_RTTI
}

// Typed from 0052d120
pub fn ni_color_data_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const COLOR_DATA_RTTI: u32 = 0x011f_3750;
    COLOR_DATA_RTTI
}

// Typed from 0057eef0
pub fn member_address_0057eef0(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x84;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 0058b470
pub fn read_u8_0058b470(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x28;
    const MASK: u8 = 0x80;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0058b4d0
pub fn read_u8_0058b4d0(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x28;
    const MASK: u8 = 1;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0058b4f0
pub fn read_u8_0058b4f0(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x28;
    const MASK: u8 = 2;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0058ccd0
pub fn read_u32_0058ccd0(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x44;
    const MASK: u32 = 1;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0058ce30
pub fn read_u32_0058ce30(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x44;
    const MASK: u32 = 2;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0058de80
pub fn read_u8_0058de80(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x44;
    const MASK: u8 = 1;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0058e430
pub fn write_u32_0058e430(e: &mut Engine, this: Ptr, sound: u32) {
    const FIELD: u32 = 0x50;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), sound);
}

// Typed from 00593220
pub fn read_u32_00593220(e: &mut Engine) -> u32 {
    const VALUE_011CA898: u32 = 0x011c_a898;
    e.mem.u32(VALUE_011CA898)
}

// Typed from 005e6420
pub fn write_u32_005e6420(e: &mut Engine, this: Ptr) -> Ptr {
    const FUNCTION_DATA_VTABLE: u32 = 0x0104_62e0;
    e.mem.set_u32(this.addr(), FUNCTION_DATA_VTABLE);
    this
}

// Typed from 005e6470
pub fn write_u32_005e6470(e: &mut Engine, this: Ptr) {
    const FUNCTION_DATA_VTABLE: u32 = 0x0104_62e0;
    e.mem.set_u32(this.addr(), FUNCTION_DATA_VTABLE);
}

// Typed from 005e9fb0
pub fn bgs_entry_point_perk_entry_get_function(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 9;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005eb7e0
pub fn member_address_005eb7e0(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x5fc;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 005f5760
pub fn member_address_005f5760(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x54;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 005f5820
pub fn write_u32_005f5820(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x6c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 005f5f80
pub fn read_u32_005f5f80(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x60;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 005f5fa0
pub fn read_u16_005f5fa0(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x64;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 005f5fc0
pub fn read_u16_005f5fc0(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x66;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 005f5fe0
pub fn read_u16_005f5fe0(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x68;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 005f60c0
pub fn read_u32_005f60c0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x70;
    const MASK: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK
}

// Typed from 005f78e0
pub fn write_u32_005f78e0(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0104_9450;
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 005fa2c0
pub fn write_u8_005fa2c0(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x12d;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005fbdb0
pub fn write_u8_005fbdb0(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x12c;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005fc1b0
pub fn write_u8_005fc1b0(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x30;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 005fdc30
pub fn write_u8_005fdc30(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x48;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 005fdf60
pub fn read_u8_005fdf60(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x48;
    const MASK: u8 = 2;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK == 0
}

// Typed from 005fdf80
pub fn read_u8_005fdf80(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x48;
    const MASK: u8 = 4;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK == 0
}

// Typed from 005ff260
pub fn read_u8_005ff260(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x3e;
    const MASK: u8 = 1;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 006008f0
pub fn tes_idle_manager_get_used_item(e: &mut Engine) -> u32 {
    const USED_ITEM: u32 = 0x011c_b6a4;
    e.mem.u32(USED_ITEM)
}

// Typed from 00600900
pub fn tes_idle_manager_set_used_item(e: &mut Engine, item: u32) {
    const USED_ITEM: u32 = 0x011c_b6a4;
    e.mem.set_u32(USED_ITEM, item);
}

// Typed from 00600910
pub fn read_u32_00600910(e: &mut Engine) -> u32 {
    const USED_ITEM_LEVEL: u32 = 0x0119_9c8c;
    e.mem.u32(USED_ITEM_LEVEL)
}

// Typed from 00600920
pub fn tes_idle_manager_set_used_item_level(e: &mut Engine, level: u32) {
    const USED_ITEM_LEVEL: u32 = 0x0119_9c8c;
    e.mem.set_u32(USED_ITEM_LEVEL, level);
}

// Typed from 00600930
pub fn read_u8_00600930(e: &mut Engine) -> u8 {
    const USED_ITEM_ACTIVATE: u32 = 0x011c_b6a8;
    e.mem.u8(USED_ITEM_ACTIVATE)
}

// Typed from 00600940
pub fn tes_idle_manager_set_used_item_activate(e: &mut Engine, activate: u8) {
    const USED_ITEM_ACTIVATE: u32 = 0x011c_b6a8;
    e.mem.set_u8(USED_ITEM_ACTIVATE, activate);
}

// Typed from 006041c0
pub fn read_u32_006041c0(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_6210;
    e.mem.u32(GLOBAL)
}

// Typed from 006047a0
pub fn read_u8_006047a0(e: &mut Engine, player: Ptr) -> u8 {
    const FIELD: u32 = 0x7c5;
    e.mem.u8(player.addr().wrapping_add(FIELD))
}

// Typed from 00606800
pub fn member_address_00606800(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x16c;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00607340
pub fn read_u32_00607340(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011d_5b50;
    e.mem.u32(GLOBAL)
}

// Typed from 00607350
pub fn read_u16_00607350(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x4f8;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 00607830
pub fn write_f32_00607830(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x1a8;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 0060da90
pub fn member_address_0060da90(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x6b0;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 006130e0
pub fn member_address_006130e0(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x80;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00613790
pub fn member_address_00613790(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x50;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00613fb0
pub fn write_u8_00613fb0(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xe1;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00614630
pub fn read_u32_00614630(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x0119_b4e4;
    e.mem.u32(GLOBAL)
}

// Typed from 006159e0
pub fn write_u32_006159e0(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0xe0c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0061e5e0
pub fn member_address_0061e5e0(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x23;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00644640
pub fn read_i8_00644640(e: &mut Engine, this: Ptr) -> i8 {
    const FIELD: u32 = 0x7c;
    e.mem.i8(this.addr().wrapping_add(FIELD))
}

// Typed from 00644660
pub fn read_f32_00644660(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xe0;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00644790
pub fn read_f32_00644790(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x80;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 006447b0
pub fn read_f32_006447b0(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x84;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 006447d0
pub fn read_f32_006447d0(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xf4;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 006447f0
pub fn read_f32_006447f0(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xfc;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00644930
pub fn read_f32_00644930(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x94;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00644950
pub fn read_f32_00644950(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x100;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00644970
pub fn read_f32_00644970(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x104;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00644a30
pub fn read_i8_00644a30(e: &mut Engine, this: Ptr) -> i8 {
    const FIELD: u32 = 0x58;
    e.mem.i8(this.addr().wrapping_add(FIELD))
}

// Typed from 00644a50
pub fn read_f32_00644a50(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xc4;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00644cc0
pub fn read_i8_00644cc0(e: &mut Engine, this: Ptr) -> i8 {
    const FIELD: u32 = 0x59;
    e.mem.i8(this.addr().wrapping_add(FIELD))
}

// Typed from 00646230
pub fn read_u32_00646230(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x12c;
    const MASK: u32 = 0x40;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00646f50
pub fn read_f32_00646f50(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x124;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00647790
pub fn read_u32_00647790(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x12c;
    const MASK: u32 = 0x20;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00647ac0
pub fn read_u8_00647ac0(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x62;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0067d920
pub fn write_u32_0067d920(e: &mut Engine, this: Ptr) -> Ptr {
    const ACTOR_PACKAGE_DATA_VTABLE: u32 = 0x0106_8aa4;
    e.mem.set_u32(this.addr(), ACTOR_PACKAGE_DATA_VTABLE);
    this
}

// Typed from 0067d970
pub fn write_u32_0067d970(e: &mut Engine, this: Ptr) {
    const ACTOR_PACKAGE_DATA_VTABLE: u32 = 0x0106_8aa4;
    e.mem.set_u32(this.addr(), ACTOR_PACKAGE_DATA_VTABLE);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_1500, read_u8_00401500() -> u8),
        entry!(0x0040_2d30, construct_base_component(Ptr) -> Ptr),
        entry!(0x0044_dee0, construct_zero_word(Ptr) -> Ptr),
        entry!(0x0044_faa0, member_address_0044faa0(Ptr) -> u32),
        entry!(0x0046_0170, write_u32_00460170(Ptr)),
        entry!(0x0046_0250, read_u32_00460250(Ptr) -> bool),
        entry!(0x0046_0340, read_u32_00460340(Ptr) -> bool),
        entry!(0x0046_2270, member_address_00462270(Ptr) -> Ptr),
        entry!(0x0046_2e60, write_u8_00462e60(Ptr, u8)),
        entry!(0x0046_2e80, member_address_00462e80(Ptr) -> Ptr),
        entry!(0x0046_2ea0, member_address_00462ea0(Ptr) -> Ptr),
        entry!(0x0046_4d30, write_u8_00464d30(Ptr, u8)),
        entry!(0x0046_4db0, read_u8_00464db0(Ptr) -> u8),
        entry!(0x0046_4dd0, read_u32_00464dd0(Ptr) -> u32),
        entry!(0x0046_4df0, member_address_00464df0(Ptr) -> Ptr),
        entry!(0x0046_4e10, member_address_00464e10(Ptr) -> Ptr),
        entry!(0x0046_4e30, member_address_00464e30(Ptr) -> Ptr),
        entry!(0x0046_4f30, identity_00464f30(u32) -> u32),
        entry!(0x0046_7bb0, read_u32_00467bb0(Ptr) -> u32),
        entry!(0x0046_94c0, read_f32_004694c0(Ptr) -> f32),
        entry!(0x0046_a060, read_u32_0046a060(Ptr) -> bool),
        entry!(0x0046_dcc0, write_u8_0046dcc0(Ptr, u8)),
        entry!(0x0046_dce0, write_f32_0046dce0(Ptr, f32)),
        entry!(0x0046_e8c0, read_u8_0046e8c0(Ptr) -> bool),
        entry!(0x0046_f070, read_u32_0046f070(Ptr) -> bool),
        entry!(0x0046_fdf0, constant_0046fdf0(Ptr) -> u32),
        entry!(0x0047_0bb0, constant_00470bb0() -> u32),
        entry!(0x0047_1f70, read_u32_00471f70() -> u32),
        entry!(0x0047_2380, read_u32_00472380(Ptr) -> u32),
        entry!(0x0047_3070, read_u32_00473070(Ptr) -> u32),
        entry!(0x0047_3080, read_u32_00473080(Ptr) -> u32),
        entry!(0x0047_3880, constant_00473880(Ptr) -> bool),
        entry!(0x0047_3d00, constant_00473d00(Ptr, u32, u32) -> bool),
        entry!(0x0047_6c70, write_u32_00476c70(Ptr, u32)),
        entry!(0x0047_72e0, read_u32_004772e0() -> u32),
        entry!(0x0047_7ba0, read_u32_00477ba0(Ptr) -> bool),
        entry!(0x0047_a500, read_u32_0047a500() -> u32),
        entry!(0x0047_a510, read_u32_0047a510() -> u32),
        entry!(0x0047_bcf0, read_u8_0047bcf0(Ptr) -> bool),
        entry!(
            0x0047_fe10,
            tes_attack_damage_form_initialize_data_component(Ptr)
        ),
        entry!(0x0047_ff30, tes_attack_damage_form_get_attack_damage(Ptr) -> u16),
        entry!(0x0048_0d10, tes_biped_model_form_is_power_armor(Ptr) -> bool),
        entry!(0x0048_0d30, read_u8_00480d30(Ptr) -> bool),
        entry!(0x0048_0d90, tes_biped_model_form_get_playable(Ptr) -> bool),
        entry!(0x0048_2f20, read_u8_00482f20(Ptr) -> u8),
        entry!(0x0048_3170, write_u16_00483170(Ptr, u16)),
        entry!(0x0048_7220, tes_health_form_initialize_data_component(Ptr)),
        entry!(0x0048_98e0, read_u8_004898e0() -> u8),
        entry!(
            0x0048_bad0,
            tes_reaction_form_initialize_data_component(Ptr)
        ),
        entry!(0x0049_38c0, read_u8_004938c0(Ptr) -> u8),
        entry!(0x004a_60f0, use_weapon_actor_package_data_get_package_type(Ptr) -> u32),
        entry!(0x004a_7cd0, write_u32_004a7cd0(Ptr)),
        entry!(0x004a_82c0, read_u8_004a82c0() -> bool),
        entry!(0x004b_5150, bhk_serializable_get_rtti(Ptr) -> u32),
        entry!(0x004b_5190, bhk_action_get_rtti(Ptr) -> u32),
        entry!(0x004b_51d0, bhk_unary_action_get_rtti(Ptr) -> u32),
        entry!(0x004b_5210, bhk_mouse_spring_action_get_rtti(Ptr) -> u32),
        entry!(0x004b_5220, constant_004b5220(Ptr) -> u32),
        entry!(0x004b_5f60, read_u32_004b5f60() -> u32),
        entry!(0x004b_5f70, read_u32_004b5f70() -> u32),
        entry!(0x004b_5f80, read_u32_004b5f80() -> u32),
        entry!(0x004b_5f90, read_u32_004b5f90() -> u32),
        entry!(0x004b_9e00, grid_array_ctor(Ptr) -> Ptr),
        entry!(0x004b_c3d0, write_u32_004bc3d0(u32)),
        entry!(0x004b_c3e0, read_u32_004bc3e0() -> u32),
        entry!(0x004b_c440, write_f32_004bc440(f32)),
        entry!(0x004b_ca60, read_u32_004bca60(Ptr) -> bool),
        entry!(0x004b_e180, read_f32_004be180(Ptr) -> f32),
        entry!(0x004b_e580, read_u8_004be580(Ptr) -> u8),
        entry!(0x004b_fd80, read_u8_004bfd80(Ptr) -> bool),
        entry!(0x004c_0bd0, read_u8_004c0bd0(Ptr) -> bool),
        entry!(0x004c_0cd0, write_u32_004c0cd0(Ptr, u32)),
        entry!(0x004c_94d0, read_u8_004c94d0(Ptr) -> bool),
        entry!(0x004d_5e00, constant_004d5e00() -> u32),
        entry!(0x004d_8a00, read_u16_004d8a00(Ptr) -> u16),
        entry!(0x004d_e890, read_u32_004de890() -> Ptr),
        entry!(0x004d_e8a0, write_f32_004de8a0(f32)),
        entry!(0x004d_e8b0, write_f32_004de8b0(f32)),
        entry!(0x004d_e8c0, write_f32_004de8c0(f32)),
        entry!(0x004d_e8d0, read_f32_004de8d0() -> f32),
        entry!(0x004e_20b0, write_u8_004e20b0(u8)),
        entry!(0x004e_20f0, write_u8_004e20f0(u8)),
        entry!(0x004e_2100, write_u8_004e2100(Ptr, u8)),
        entry!(0x004e_2120, write_u8_004e2120(Ptr, u8)),
        entry!(0x004e_2140, write_u32_004e2140(Ptr, u32)),
        entry!(0x004e_2180, read_u8_004e2180() -> u8),
        entry!(0x004f_9230, read_u32_004f9230() -> Ptr),
        entry!(0x004f_b970, read_u8_004fb970(Ptr) -> u8),
        entry!(0x004f_bb50, write_u32_004fbb50(Ptr)),
        entry!(0x004f_bf00, write_u32_004fbf00(Ptr, u32)),
        entry!(0x004f_cbd0, write_u8_004fcbd0(Ptr, u8)),
        entry!(0x004f_d3a0, read_u32_004fd3a0(Ptr) -> u32),
        entry!(0x004f_d3c0, read_u32_004fd3c0(Ptr) -> u32),
        entry!(0x004f_d400, read_u32_004fd400(Ptr) -> u32),
        entry!(0x004f_d4f0, read_u32_004fd4f0(Ptr) -> u32),
        entry!(0x004f_ebb0, write_u32_004febb0(Ptr, u32)),
        entry!(0x004f_ebd0, write_u32_004febd0(Ptr, u32)),
        entry!(0x004f_ebf0, write_u32_004febf0(Ptr, u32)),
        entry!(0x004f_f7e0, write_u32_004ff7e0(Ptr) -> Ptr),
        entry!(0x0050_2cb0, write_u32_00502cb0(Ptr, u32)),
        entry!(0x0050_3650, member_address_00503650(Ptr) -> Ptr),
        entry!(0x0050_39e0, read_u32_005039e0() -> u32),
        entry!(0x0050_4e60, member_address_00504e60(Ptr) -> u32),
        entry!(0x0050_5c00, read_u8_00505c00(Ptr) -> u8),
        entry!(0x0050_5c20, read_u8_00505c20(Ptr) -> u8),
        entry!(0x0050_6370, member_address_00506370(Ptr) -> u32),
        entry!(0x0050_6390, member_address_00506390(Ptr) -> u32),
        entry!(0x0050_63b0, member_address_005063b0(Ptr) -> u32),
        entry!(0x0050_7740, write_u32_00507740(Ptr, u32)),
        entry!(0x0050_7760, write_u32_00507760(Ptr, u32)),
        entry!(0x0050_7b00, read_f32_00507b00(Ptr) -> f32),
        entry!(0x0050_7b20, read_f32_00507b20(Ptr) -> f32),
        entry!(0x0050_7e10, read_f32_00507e10(Ptr) -> f32),
        entry!(0x0050_8050, read_f32_00508050(Ptr) -> f32),
        entry!(0x0050_8070, read_f32_00508070(Ptr) -> f32),
        entry!(0x0050_8100, read_f32_00508100(Ptr) -> f32),
        entry!(0x0050_8120, read_f32_00508120(Ptr) -> f32),
        entry!(0x0050_81b0, read_f32_005081b0(Ptr) -> f32),
        entry!(0x0050_8d70, read_u32_00508d70(Ptr) -> bool),
        entry!(0x0050_94b0, read_u8_005094b0(Ptr) -> u8),
        entry!(0x0050_9aa0, read_u8_00509aa0(Ptr) -> u8),
        entry!(0x0050_9b20, write_u16_00509b20(Ptr, u16)),
        entry!(0x0050_c820, member_address_0050c820(Ptr) -> u32),
        entry!(0x0050_c9e0, write_u32_0050c9e0(Ptr, u32)),
        entry!(0x0050_d100, member_address_0050d100(Ptr) -> u32),
        entry!(0x0050_d1d0, read_u32_0050d1d0(Ptr) -> bool),
        entry!(0x0050_d1f0, read_u32_0050d1f0(Ptr) -> bool),
        entry!(0x0050_d210, read_u32_0050d210(Ptr) -> bool),
        entry!(0x0050_d230, read_u32_0050d230(Ptr) -> bool),
        entry!(0x0050_dd90, read_u32_0050dd90(Ptr) -> bool),
        entry!(0x0050_de10, read_u32_0050de10() -> u32),
        entry!(0x0051_0620, write_u32_00510620(Ptr) -> Ptr),
        entry!(0x0051_4450, read_u8_00514450(Ptr) -> bool),
        entry!(0x0051_4f30, member_address_00514f30(Ptr) -> u32),
        entry!(0x0051_6bf0, read_u32_00516bf0(Ptr) -> u32),
        entry!(0x0051_9020, write_u32_00519020(Ptr, u32)),
        entry!(0x0051_a980, write_u32_0051a980(Ptr)),
        entry!(0x0051_cf90, ni_billboard_node_get_rtti(Ptr) -> u32),
        entry!(0x0051_d150, constant_0051d150(Ptr) -> u32),
        entry!(0x0051_d1b0, constant_0051d1b0(Ptr) -> u32),
        entry!(0x0052_4cb0, read_u32_00524cb0() -> u32),
        entry!(0x0052_4cc0, read_u32_00524cc0() -> u32),
        entry!(0x0052_4cd0, read_u8_00524cd0(Ptr) -> u8),
        entry!(0x0052_4d10, read_u8_00524d10(Ptr) -> u8),
        entry!(0x0052_4d30, write_u8_00524d30(Ptr, u8)),
        entry!(0x0052_4d50, read_u8_00524d50(Ptr) -> u8),
        entry!(0x0052_5420, read_u8_00525420() -> u8),
        entry!(0x0052_5be0, read_u8_00525be0(Ptr) -> u8),
        entry!(0x0052_cf80, ni_float_data_get_rtti(Ptr) -> u32),
        entry!(0x0052_d120, ni_color_data_get_rtti(Ptr) -> u32),
        entry!(0x0057_eef0, member_address_0057eef0(Ptr) -> Ptr),
        entry!(0x0058_b470, read_u8_0058b470(Ptr) -> bool),
        entry!(0x0058_b4d0, read_u8_0058b4d0(Ptr) -> bool),
        entry!(0x0058_b4f0, read_u8_0058b4f0(Ptr) -> bool),
        entry!(0x0058_ccd0, read_u32_0058ccd0(Ptr) -> bool),
        entry!(0x0058_ce30, read_u32_0058ce30(Ptr) -> bool),
        entry!(0x0058_de80, read_u8_0058de80(Ptr) -> bool),
        entry!(0x0058_e430, write_u32_0058e430(Ptr, u32)),
        entry!(0x0059_3220, read_u32_00593220() -> u32),
        entry!(0x005e_6420, write_u32_005e6420(Ptr) -> Ptr),
        entry!(0x005e_6470, write_u32_005e6470(Ptr)),
        entry!(0x005e_9fb0, bgs_entry_point_perk_entry_get_function(Ptr) -> u8),
        entry!(0x005e_b7e0, member_address_005eb7e0(Ptr) -> u32),
        entry!(0x005f_5760, member_address_005f5760(Ptr) -> Ptr),
        entry!(0x005f_5820, write_u32_005f5820(Ptr)),
        entry!(0x005f_5f80, read_u32_005f5f80(Ptr) -> u32),
        entry!(0x005f_5fa0, read_u16_005f5fa0(Ptr) -> u16),
        entry!(0x005f_5fc0, read_u16_005f5fc0(Ptr) -> u16),
        entry!(0x005f_5fe0, read_u16_005f5fe0(Ptr) -> u16),
        entry!(0x005f_60c0, read_u32_005f60c0(Ptr) -> u32),
        entry!(0x005f_78e0, write_u32_005f78e0(Ptr) -> Ptr),
        entry!(0x005f_a2c0, write_u8_005fa2c0(Ptr, u8)),
        entry!(0x005f_bdb0, write_u8_005fbdb0(Ptr, u8)),
        entry!(0x005f_c1b0, write_u8_005fc1b0(Ptr)),
        entry!(0x005f_dc30, write_u8_005fdc30(Ptr)),
        entry!(0x005f_df60, read_u8_005fdf60(Ptr) -> bool),
        entry!(0x005f_df80, read_u8_005fdf80(Ptr) -> bool),
        entry!(0x005f_f260, read_u8_005ff260(Ptr) -> bool),
        entry!(0x0060_08f0, tes_idle_manager_get_used_item() -> u32),
        entry!(0x0060_0900, tes_idle_manager_set_used_item(u32)),
        entry!(0x0060_0910, read_u32_00600910() -> u32),
        entry!(0x0060_0920, tes_idle_manager_set_used_item_level(u32)),
        entry!(0x0060_0930, read_u8_00600930() -> u8),
        entry!(0x0060_0940, tes_idle_manager_set_used_item_activate(u8)),
        entry!(0x0060_41c0, read_u32_006041c0() -> u32),
        entry!(0x0060_47a0, read_u8_006047a0(Ptr) -> u8),
        entry!(0x0060_6800, member_address_00606800(Ptr) -> u32),
        entry!(0x0060_7340, read_u32_00607340() -> u32),
        entry!(0x0060_7350, read_u16_00607350(Ptr) -> u16),
        entry!(0x0060_7830, write_f32_00607830(Ptr, f32)),
        entry!(0x0060_da90, member_address_0060da90(Ptr) -> Ptr),
        entry!(0x0061_30e0, member_address_006130e0(Ptr) -> Ptr),
        entry!(0x0061_3790, member_address_00613790(Ptr) -> Ptr),
        entry!(0x0061_3fb0, write_u8_00613fb0(Ptr, u8)),
        entry!(0x0061_4630, read_u32_00614630() -> u32),
        entry!(0x0061_59e0, write_u32_006159e0(Ptr, u32)),
        entry!(0x0061_e5e0, member_address_0061e5e0(Ptr) -> Ptr),
        entry!(0x0064_4640, read_i8_00644640(Ptr) -> i8),
        entry!(0x0064_4660, read_f32_00644660(Ptr) -> f32),
        entry!(0x0064_4790, read_f32_00644790(Ptr) -> f32),
        entry!(0x0064_47b0, read_f32_006447b0(Ptr) -> f32),
        entry!(0x0064_47d0, read_f32_006447d0(Ptr) -> f32),
        entry!(0x0064_47f0, read_f32_006447f0(Ptr) -> f32),
        entry!(0x0064_4930, read_f32_00644930(Ptr) -> f32),
        entry!(0x0064_4950, read_f32_00644950(Ptr) -> f32),
        entry!(0x0064_4970, read_f32_00644970(Ptr) -> f32),
        entry!(0x0064_4a30, read_i8_00644a30(Ptr) -> i8),
        entry!(0x0064_4a50, read_f32_00644a50(Ptr) -> f32),
        entry!(0x0064_4cc0, read_i8_00644cc0(Ptr) -> i8),
        entry!(0x0064_6230, read_u32_00646230(Ptr) -> bool),
        entry!(0x0064_6f50, read_f32_00646f50(Ptr) -> f32),
        entry!(0x0064_7790, read_u32_00647790(Ptr) -> bool),
        entry!(0x0064_7ac0, read_u8_00647ac0(Ptr) -> u8),
        entry!(0x0067_d920, write_u32_0067d920(Ptr) -> Ptr),
        entry!(0x0067_d970, write_u32_0067d970(Ptr)),
    ]
}
