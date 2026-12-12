//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 00401500
pub fn read_byte_order_flag(e: &mut Engine) -> u8 {
    const BYTE_ORDER_FLAG: u32 = 0x011c_54ba;
    e.mem.u8(BYTE_ORDER_FLAG)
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
pub fn member_address_at_10c(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x10c;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00460170
pub fn tes_write_u32_at_88(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x88;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 00460250
pub fn tesdatahandler_test_bit_0_at_8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 1;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00460340
pub fn tesdatahandler_test_bit_1_at_8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 2;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00462270
pub fn tesdatahandler_member_address_at_240(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x240;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00462e60
pub fn tesdatahandler_write_u8_at_428(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x428;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00462e80
pub fn tesdatahandler_member_address_at_124(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x124;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00462ea0
pub fn tesdatahandler_member_address_at_29c(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x29c;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00464d30
pub fn tesdatahandler_write_u8_at_620(e: &mut Engine, this: Ptr, loading: u8) {
    const FIELD: u32 = 0x620;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), loading);
}

// Typed from 00464db0
pub fn tesdatahandler_read_u8_at_428(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x428;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00464dd0
pub fn tesdatahandler_read_u32_at_3e0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x3e0;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00464df0
pub fn tesdatahandler_member_address_at_3ec(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x3ec;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00464e10
pub fn tesdatahandler_member_address_at_878(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x878;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00464e30
pub fn tesdatahandler_member_address_at_6a8(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x6a8;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00464f30
pub fn tesdatahandler_return_self(_e: &mut Engine, value: u32) -> u32 {
    value
}

// Typed from 00467bb0
pub fn tesdatahandler_read_u32_at_264(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x264;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 004694c0
pub fn tesdatahandler_read_f32_at_3dc(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x3dc;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 0046a060
pub fn tesdatahandler_test_bit_5_at_a8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 0x20;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0046dcc0
pub fn tesdatahandler_write_u8_at_f4(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xf4;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0046dce0
pub fn tesdatahandler_write_f32_at_24(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x24;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 0046e8c0
pub fn tesdatahandler_test_bit_5_at_100(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x100;
    const MASK: u8 = 0x20;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0046f070
pub fn tesdatahandler_test_bit_1_at_a8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 2;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0046fdf0
pub fn tesdatahandler_return_zero(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00470bb0
pub fn tesfile_return_constant(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 0xf;
    RESULT
}

// Typed from 00471f70
pub fn tesfile_read_stream_object(e: &mut Engine) -> u32 {
    const STREAM_OBJECT: u32 = 0x011f_6078;
    e.mem.u32(STREAM_OBJECT)
}

// Typed from 00472380
pub fn tesfile_read_u32_at_150(e: &mut Engine, file: Ptr) -> u32 {
    const FIELD: u32 = 0x150;
    e.mem.u32(file.addr().wrapping_add(FIELD))
}

// Typed from 00473070
pub fn tesfile_read_save_buffer(e: &mut Engine, _unused_this: Ptr) -> u32 {
    const SAVE_BUFFER: u32 = 0x011c_54cc;
    e.mem.u32(SAVE_BUFFER)
}

// Typed from 00473080
pub fn tesfile_read_save_buffer_size(e: &mut Engine, _unused_this: Ptr) -> u32 {
    const SAVE_BUFFER_SIZE: u32 = 0x011c_54d0;
    e.mem.u32(SAVE_BUFFER_SIZE)
}

// Typed from 00473880
pub fn tesfile_return_false(_e: &mut Engine, _unused_this: Ptr) -> bool {
    false
}

// Typed from 00473d00
pub fn tesfile_return_true(
    _e: &mut Engine,
    _unused_this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> bool {
    true
}

// Typed from 00476c70
pub fn bgsdestructibleobjectform_write_u32_at_e0(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0xe0;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004772e0
pub fn bgsdestructibleobjectform_read_global_u32(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_61d8;
    e.mem.u32(GLOBAL)
}

// Typed from 00477ba0
pub fn test_bit_23_at_8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 0x0080_0000;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0047a500
pub fn bgsopencloseform_read_open_sequence_name(e: &mut Engine) -> u32 {
    const OPEN_SEQUENCE_NAME: u32 = 0x011c_61dc;
    e.mem.u32(OPEN_SEQUENCE_NAME)
}

// Typed from 0047a510
pub fn bgsopencloseform_read_close_sequence_name(e: &mut Engine) -> u32 {
    const CLOSE_SEQUENCE_NAME: u32 = 0x011c_61e0;
    e.mem.u32(CLOSE_SEQUENCE_NAME)
}

// Typed from 0047bcf0
pub fn test_bit_7_at_100(e: &mut Engine, this: Ptr) -> bool {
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
pub fn tesbipedmodelform_test_bit_2_at_8(e: &mut Engine, this: Ptr) -> bool {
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
pub fn tesdescription_read_u8_at_620(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x620;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00483170
pub fn tesenchantableform_write_u16_at_8(e: &mut Engine, this: Ptr, value: u16) {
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
pub fn tesmodel_read_warn_flag_byte(e: &mut Engine) -> u8 {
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
pub fn run_read_u8_at_384(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x384;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 004a60f0
pub fn use_weapon_actor_package_data_get_package_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x10;
    RESULT
}

// Typed from 004a7cd0
pub fn bgssceneinfo_write_bgs_scene_info_vtable(e: &mut Engine, this: Ptr) {
    const BGS_SCENE_INFO_VTABLE: u32 = 0x0101_ec68;
    e.mem.set_u32(this.addr(), BGS_SCENE_INFO_VTABLE);
}

// Typed from 004a82c0
pub fn bgssceneinfo_read_clear_texture_tracker(e: &mut Engine) -> bool {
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
pub fn globalfunc_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x40;
    RESULT
}

// Typed from 004b5f60
pub fn globalfunc_read_marker_word_a(e: &mut Engine) -> u32 {
    const MARKER_WORD_A: u32 = 0x011c_61f0;
    e.mem.u32(MARKER_WORD_A)
}

// Typed from 004b5f70
pub fn globalfunc_read_marker_word_b(e: &mut Engine) -> u32 {
    const MARKER_WORD_B: u32 = 0x011c_61f4;
    e.mem.u32(MARKER_WORD_B)
}

// Typed from 004b5f80
pub fn globalfunc_read_marker_word_c(e: &mut Engine) -> u32 {
    const MARKER_WORD_C: u32 = 0x011c_61f8;
    e.mem.u32(MARKER_WORD_C)
}

// Typed from 004b5f90
pub fn globalfunc_read_marker_word_d(e: &mut Engine) -> u32 {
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
pub fn write_global_u32_1(e: &mut Engine, value: u32) {
    const FLAG_BITS: u32 = 0x011f_91d8;
    e.mem.set_u32(FLAG_BITS, value);
}

// Typed from 004bc3e0
pub fn read_global_u32_1(e: &mut Engine) -> u32 {
    const FLAG_BITS: u32 = 0x011f_91d8;
    e.mem.u32(FLAG_BITS)
}

// Typed from 004bc440
pub fn write_value_single(e: &mut Engine, value: f32) {
    const VALUE_SINGLE: u32 = 0x011f_d880;
    e.mem.set_f32(VALUE_SINGLE, value);
}

// Typed from 004bca60
pub fn inventorychanges_read_u32_at_4(e: &mut Engine, extra_list: Ptr) -> bool {
    const FIELD: u32 = 4;
    e.mem.u32(extra_list.addr().wrapping_add(FIELD)) == 0
}

// Typed from 004be180
pub fn inventorychanges_read_f32_at_17c(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x17c;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 004be580
pub fn inventorychanges_read_u8_at_240(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x240;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 004bfd80
pub fn inventorychanges_test_bit_0_at_180(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x180;
    const MASK: u8 = 1;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 004c0bd0
pub fn inventorychanges_test_bit_7_at_8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u8 = 0x80;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 004c0cd0
pub fn inventorychanges_write_u32_at_1f0(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x1f0;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004c94d0
pub fn inventorychanges_test_bit_1_at_ac(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xac;
    const MASK: u8 = 2;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK == 0
}

// Typed from 004d5e00
pub fn miscstats_return_constant(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 0x3eb;
    RESULT
}

// Typed from 004d8a00
pub fn read_u16_at_3c(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x3c;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 004de890
pub fn read_splatter_tag(e: &mut Engine) -> Ptr {
    const SPLATTER_TAG: u32 = 0x011c_77e4;
    Ptr::new(e.mem.u32(SPLATTER_TAG))
}

// Typed from 004de8a0
pub fn write_flare_offset_scale(e: &mut Engine, value: f32) {
    const FLARE_OFFSET_SCALE: u32 = 0x011f_eda4;
    e.mem.set_f32(FLARE_OFFSET_SCALE, value);
}

// Typed from 004de8b0
pub fn write_flare_mult(e: &mut Engine, value: f32) {
    const FLARE_MULT: u32 = 0x011a_d874;
    e.mem.set_f32(FLARE_MULT, value);
}

// Typed from 004de8c0
pub fn write_flare_fade_in(e: &mut Engine, value: f32) {
    const FLARE_FADE_IN: u32 = 0x011a_d878;
    e.mem.set_f32(FLARE_FADE_IN, value);
}

// Typed from 004de8d0
pub fn read_flare_fade_in(e: &mut Engine) -> f32 {
    const FLARE_FADE_IN: u32 = 0x011a_d878;
    e.mem.f32(FLARE_FADE_IN)
}

// Typed from 004e20b0
pub fn write_water_byte_7b4(e: &mut Engine, value: u8) {
    const WATER_BYTE_7B4: u32 = 0x011a_d7b4;
    e.mem.set_u8(WATER_BYTE_7B4, value);
}

// Typed from 004e20f0
pub fn write_water_byte_1c4(e: &mut Engine, value: u8) {
    const WATER_BYTE_1C4: u32 = 0x011f_91c4;
    e.mem.set_u8(WATER_BYTE_1C4, value);
}

// Typed from 004e2100
pub fn write_u8_at_166(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x166;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004e2120
pub fn write_u8_at_167(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x167;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004e2140
pub fn write_u32_at_168(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x168;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004e2180
pub fn read_water_underwater(e: &mut Engine) -> u8 {
    const WATER_UNDERWATER: u32 = 0x011c_7a59;
    e.mem.u8(WATER_UNDERWATER)
}

// Typed from 004f9230
pub fn read_sound_handle_extra_tag(e: &mut Engine) -> Ptr {
    const SOUND_HANDLE_EXTRA_TAG: u32 = 0x011c_8058;
    Ptr::new(e.mem.u32(SOUND_HANDLE_EXTRA_TAG))
}

// Typed from 004fb970
pub fn read_u8_at_d9(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xd9;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 004fbb50
pub fn write_u32_at_58(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x58;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 004fbf00
pub fn bgsmovablestatic_write_u32_at_6c(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x6c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004fcbd0
pub fn write_u8_at_79a(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x79a;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004fd3a0
pub fn read_u32_at_74(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x74;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 004fd3c0
pub fn read_u32_at_84(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x84;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 004fd400
pub fn read_u32_at_a0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0xa0;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 004fd4f0
pub fn read_u32_at_60_1(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x60;
    const MASK: u32 = 0x001f_0000;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK
}

// Typed from 004febb0
pub fn bgstalkingactivator_write_u32_at_74(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x74;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004febd0
pub fn bgstalkingactivator_write_u32_at_7c(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x7c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004febf0
pub fn bgstalkingactivator_write_u32_at_94(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x94;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004ff7e0
pub fn write_save_game_vtable(e: &mut Engine, this: Ptr) -> Ptr {
    const SAVE_GAME_VTABLE: u32 = 0x0102_583c;
    e.mem.set_u32(this.addr(), SAVE_GAME_VTABLE);
    this
}

// Typed from 00502cb0
pub fn tesammo_write_u32_at_bc(e: &mut Engine, this: Ptr, form: u32) {
    const FIELD: u32 = 0xbc;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), form);
}

// Typed from 00503650
pub fn tesammo_member_address_at_a8(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0xa8;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 005039e0
pub fn tesammo_read_global_u32(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_6200;
    e.mem.u32(GLOBAL)
}

// Typed from 00504e60
pub fn member_address_at_1e8(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x1e8;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00505c00
pub fn read_u8_at_99(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x99;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00505c20
pub fn read_u8_at_9a(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x9a;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00506370
pub fn teseffectshader_member_address_at_14c(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x14c;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00506390
pub fn tes_effect_shader_member_address_at_158(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x158;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 005063b0
pub fn teseffectshader_member_address_at_164(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x164;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00507740
pub fn teseffectshader_write_u32_at_110(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x110;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00507760
pub fn teseffectshader_write_u32_at_114(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x114;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00507b00
pub fn teseffectshader_read_f32_at_4c(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x4c;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00507b20
pub fn teseffectshader_read_f32_at_118(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x118;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00507e10
pub fn read_f32_at_8c(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x8c;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00508050
pub fn read_f32_at_44(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x44;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00508070
pub fn read_f32_at_110(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x110;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00508100
pub fn read_f32_at_30(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x30;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00508120
pub fn read_f32_at_34(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x34;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 005081b0
pub fn read_f32_at_58(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x58;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00508d70
pub fn test_bit_13_at_8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 0x2000;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 005094b0
pub fn tesfurniture_read_u8_at_e(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xe;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00509aa0
pub fn read_u8_at_4a(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x4a;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00509b20
pub fn write_u16_at_4c(e: &mut Engine, this: Ptr, value: u16) {
    const FIELD: u32 = 0x4c;
    e.mem.set_u16(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0050c820
pub fn member_address_at_bc(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0xbc;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 0050c9e0
pub fn write_u32_at_b8(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0xb8;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0050d100
pub fn teslight_member_address_at_9c(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x9c;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 0050d1d0
pub fn teslight_test_bit_3_at_a8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0050d1f0
pub fn teslight_test_bit_6_at_a8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 0x40;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0050d210
pub fn teslight_test_bit_7_at_a8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 0x80;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0050d230
pub fn teslight_test_bit_8_at_a8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 0x100;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0050dd90
pub fn test_bit_0_at_a8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa8;
    const MASK: u32 = 1;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0050de10
pub fn teslight_read_global_u32(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_620c;
    e.mem.u32(GLOBAL)
}

// Typed from 00510620
pub fn install_vtable_1(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0102_9ee0;
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00514450
pub fn test_bit_3_at_8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u8 = 8;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00514f30
pub fn tesobjectbook_member_address_at_c0(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0xc0;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00516bf0
pub fn tesobjectcont_read_u32_at_90(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x90;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00519020
pub fn write_u32_at_688(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x688;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0051a980
pub fn write_u32_at_a8(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0xa8;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 0051cf90
pub fn ni_billboard_node_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011f_4aa0;
    RESULT
}

// Typed from 0051d150
pub fn tesobjecttree_return_constant_1(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x0120_044c;
    RESULT
}

// Typed from 0051d1b0
pub fn tesobjecttree_return_constant_2(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x0120_0444;
    RESULT
}

// Typed from 00524cb0
pub fn tesobjectweap_read_global_u32_1(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_621c;
    e.mem.u32(GLOBAL)
}

// Typed from 00524cc0
pub fn tesobjectweap_read_global_u32_2(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_6220;
    e.mem.u32(GLOBAL)
}

// Typed from 00524cd0
pub fn tesobjectweap_read_u8_at_d(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xd;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00524d10
pub fn tesobjectweap_read_u8_at_64b(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x64b;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00524d30
pub fn tesobjectweap_write_u8_at_1f8(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x1f8;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00524d50
pub fn tesobjectweap_read_u8_at_1f8(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x1f8;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00525420
pub fn tesobjectweap_read_global_u8(e: &mut Engine) -> u8 {
    const GLOBAL: u32 = 0x011d_ea2a;
    e.mem.u8(GLOBAL)
}

// Typed from 00525be0
pub fn tesobjectweap_read_u8_at_b0(e: &mut Engine, this: Ptr) -> u8 {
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
pub fn teswaterform_member_address_at_84(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x84;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 0058b470
pub fn test_bit_7_at_28(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x28;
    const MASK: u8 = 0x80;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0058b4d0
pub fn test_bit_0_at_28(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x28;
    const MASK: u8 = 1;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0058b4f0
pub fn test_bit_1_at_28(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x28;
    const MASK: u8 = 2;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0058ccd0
pub fn test_bit_0_at_44_1(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x44;
    const MASK: u32 = 1;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0058ce30
pub fn test_bit_1_at_44(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x44;
    const MASK: u32 = 2;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0058de80
pub fn test_bit_0_at_44_2(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x44;
    const MASK: u8 = 1;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0058e430
pub fn write_u32_at_50(e: &mut Engine, this: Ptr, sound: u32) {
    const FIELD: u32 = 0x50;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), sound);
}

// Typed from 00593220
pub fn run_read_global_u32(e: &mut Engine) -> u32 {
    const VALUE: u32 = 0x011c_a898;
    e.mem.u32(VALUE)
}

// Typed from 005e6420
pub fn bgsentrypointfunction_write_function_data_vtable_1(e: &mut Engine, this: Ptr) -> Ptr {
    const FUNCTION_DATA_VTABLE: u32 = 0x0104_62e0;
    e.mem.set_u32(this.addr(), FUNCTION_DATA_VTABLE);
    this
}

// Typed from 005e6470
pub fn bgsentrypointfunction_write_function_data_vtable_2(e: &mut Engine, this: Ptr) {
    const FUNCTION_DATA_VTABLE: u32 = 0x0104_62e0;
    e.mem.set_u32(this.addr(), FUNCTION_DATA_VTABLE);
}

// Typed from 005e9fb0
pub fn bgs_entry_point_perk_entry_get_function(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 9;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005eb7e0
pub fn bgsperk_member_address_at_5fc(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x5fc;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 005f5760
pub fn member_address_at_54(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x54;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 005f5820
pub fn write_u32_at_6c(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x6c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 005f5f80
pub fn read_u32_at_60_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x60;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 005f5fa0
pub fn read_u16_at_64(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x64;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 005f5fc0
pub fn read_u16_at_66(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x66;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 005f5fe0
pub fn read_u16_at_68(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x68;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 005f60c0
pub fn read_u32_at_70(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x70;
    const MASK: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK
}

// Typed from 005f78e0
pub fn tescreature_install_vtable(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0104_9450;
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 005fa2c0
pub fn tescreature_write_u8_at_12d(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x12d;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005fbdb0
pub fn tescreature_write_u8_at_12c(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x12c;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005fc1b0
pub fn teseyes_write_u8_at_30(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x30;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 005fdc30
pub fn write_u8_at_48(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x48;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 005fdf60
pub fn test_bit_1_at_48(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x48;
    const MASK: u8 = 2;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK == 0
}

// Typed from 005fdf80
pub fn test_bit_2_at_48(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x48;
    const MASK: u8 = 4;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK == 0
}

// Typed from 005ff260
pub fn tesidleform_test_bit_0_at_3e(e: &mut Engine, this: Ptr) -> bool {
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
pub fn tesidlemanager_read_used_item_level(e: &mut Engine) -> u32 {
    const USED_ITEM_LEVEL: u32 = 0x0119_9c8c;
    e.mem.u32(USED_ITEM_LEVEL)
}

// Typed from 00600920
pub fn tes_idle_manager_set_used_item_level(e: &mut Engine, level: u32) {
    const USED_ITEM_LEVEL: u32 = 0x0119_9c8c;
    e.mem.set_u32(USED_ITEM_LEVEL, level);
}

// Typed from 00600930
pub fn tesidlemanager_read_used_item_activate(e: &mut Engine) -> u8 {
    const USED_ITEM_ACTIVATE: u32 = 0x011c_b6a8;
    e.mem.u8(USED_ITEM_ACTIVATE)
}

// Typed from 00600940
pub fn tes_idle_manager_set_used_item_activate(e: &mut Engine, activate: u8) {
    const USED_ITEM_ACTIVATE: u32 = 0x011c_b6a8;
    e.mem.set_u8(USED_ITEM_ACTIVATE, activate);
}

// Typed from 006041c0
pub fn tesnpc_read_global_u32_1(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_6210;
    e.mem.u32(GLOBAL)
}

// Typed from 006047a0
pub fn tesnpc_read_u8_at_7c5(e: &mut Engine, player: Ptr) -> u8 {
    const FIELD: u32 = 0x7c5;
    e.mem.u8(player.addr().wrapping_add(FIELD))
}

// Typed from 00606800
pub fn tesnpc_member_address_at_16c(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x16c;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00607340
pub fn tesnpc_read_global_u32_2(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011d_5b50;
    e.mem.u32(GLOBAL)
}

// Typed from 00607350
pub fn tesnpc_read_u16_at_4f8(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x4f8;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 00607830
pub fn tesnpc_write_f32_at_1a8(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x1a8;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 0060da90
pub fn member_address_at_6b0(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x6b0;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 006130e0
pub fn tesrace_member_address_at_80(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x80;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00613790
pub fn tesrace_member_address_at_50(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x50;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00613fb0
pub fn tesrace_write_u8_at_e1(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xe1;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00614630
pub fn tesrace_read_global_u32(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x0119_b4e4;
    e.mem.u32(GLOBAL)
}

// Typed from 006159e0
pub fn write_u32_at_e0c(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0xe0c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0061e5e0
pub fn testopicinfo_member_address_at_23(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x23;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00644640
pub fn combatformulas_read_i8_at_7c(e: &mut Engine, this: Ptr) -> i8 {
    const FIELD: u32 = 0x7c;
    e.mem.i8(this.addr().wrapping_add(FIELD))
}

// Typed from 00644660
pub fn combatformulas_read_f32_at_e0(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xe0;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00644790
pub fn combatformulas_read_f32_at_80(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x80;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 006447b0
pub fn combatformulas_read_f32_at_84(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x84;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 006447d0
pub fn combatformulas_read_f32_at_f4(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xf4;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 006447f0
pub fn combatformulas_read_f32_at_fc(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xfc;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00644930
pub fn combatformulas_read_f32_at_94(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x94;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00644950
pub fn combatformulas_read_f32_at_100(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x100;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00644970
pub fn combatformulas_read_f32_at_104(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x104;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00644a30
pub fn combatformulas_read_i8_at_58(e: &mut Engine, this: Ptr) -> i8 {
    const FIELD: u32 = 0x58;
    e.mem.i8(this.addr().wrapping_add(FIELD))
}

// Typed from 00644a50
pub fn combatformulas_read_f32_at_c4(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xc4;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00644cc0
pub fn combatformulas_read_i8_at_59(e: &mut Engine, this: Ptr) -> i8 {
    const FIELD: u32 = 0x59;
    e.mem.i8(this.addr().wrapping_add(FIELD))
}

// Typed from 00646230
pub fn combatformulas_test_bit_6_at_12c(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x12c;
    const MASK: u32 = 0x40;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00646f50
pub fn combatformulas_read_f32_at_124(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x124;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00647790
pub fn combatformulas_test_bit_5_at_12c(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x12c;
    const MASK: u32 = 0x20;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00647ac0
pub fn run_read_u8_at_62(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x62;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0067d920
pub fn actor_package_data_write_actor_package_data_vtable_1(e: &mut Engine, this: Ptr) -> Ptr {
    const ACTOR_PACKAGE_DATA_VTABLE: u32 = 0x0106_8aa4;
    e.mem.set_u32(this.addr(), ACTOR_PACKAGE_DATA_VTABLE);
    this
}

// Typed from 0067d970
pub fn actor_package_data_write_actor_package_data_vtable_2(e: &mut Engine, this: Ptr) {
    const ACTOR_PACKAGE_DATA_VTABLE: u32 = 0x0106_8aa4;
    e.mem.set_u32(this.addr(), ACTOR_PACKAGE_DATA_VTABLE);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_1500, read_byte_order_flag() -> u8),
        entry!(0x0040_2d30, construct_base_component(Ptr) -> Ptr),
        entry!(0x0044_dee0, construct_zero_word(Ptr) -> Ptr),
        entry!(0x0044_faa0, member_address_at_10c(Ptr) -> u32),
        entry!(0x0046_0170, tes_write_u32_at_88(Ptr)),
        entry!(0x0046_0250, tesdatahandler_test_bit_0_at_8(Ptr) -> bool),
        entry!(0x0046_0340, tesdatahandler_test_bit_1_at_8(Ptr) -> bool),
        entry!(0x0046_2270, tesdatahandler_member_address_at_240(Ptr) -> Ptr),
        entry!(0x0046_2e60, tesdatahandler_write_u8_at_428(Ptr, u8)),
        entry!(0x0046_2e80, tesdatahandler_member_address_at_124(Ptr) -> Ptr),
        entry!(0x0046_2ea0, tesdatahandler_member_address_at_29c(Ptr) -> Ptr),
        entry!(0x0046_4d30, tesdatahandler_write_u8_at_620(Ptr, u8)),
        entry!(0x0046_4db0, tesdatahandler_read_u8_at_428(Ptr) -> u8),
        entry!(0x0046_4dd0, tesdatahandler_read_u32_at_3e0(Ptr) -> u32),
        entry!(0x0046_4df0, tesdatahandler_member_address_at_3ec(Ptr) -> Ptr),
        entry!(0x0046_4e10, tesdatahandler_member_address_at_878(Ptr) -> Ptr),
        entry!(0x0046_4e30, tesdatahandler_member_address_at_6a8(Ptr) -> Ptr),
        entry!(0x0046_4f30, tesdatahandler_return_self(u32) -> u32),
        entry!(0x0046_7bb0, tesdatahandler_read_u32_at_264(Ptr) -> u32),
        entry!(0x0046_94c0, tesdatahandler_read_f32_at_3dc(Ptr) -> f32),
        entry!(0x0046_a060, tesdatahandler_test_bit_5_at_a8(Ptr) -> bool),
        entry!(0x0046_dcc0, tesdatahandler_write_u8_at_f4(Ptr, u8)),
        entry!(0x0046_dce0, tesdatahandler_write_f32_at_24(Ptr, f32)),
        entry!(0x0046_e8c0, tesdatahandler_test_bit_5_at_100(Ptr) -> bool),
        entry!(0x0046_f070, tesdatahandler_test_bit_1_at_a8(Ptr) -> bool),
        entry!(0x0046_fdf0, tesdatahandler_return_zero(Ptr) -> u32),
        entry!(0x0047_0bb0, tesfile_return_constant() -> u32),
        entry!(0x0047_1f70, tesfile_read_stream_object() -> u32),
        entry!(0x0047_2380, tesfile_read_u32_at_150(Ptr) -> u32),
        entry!(0x0047_3070, tesfile_read_save_buffer(Ptr) -> u32),
        entry!(0x0047_3080, tesfile_read_save_buffer_size(Ptr) -> u32),
        entry!(0x0047_3880, tesfile_return_false(Ptr) -> bool),
        entry!(0x0047_3d00, tesfile_return_true(Ptr, u32, u32) -> bool),
        entry!(
            0x0047_6c70,
            bgsdestructibleobjectform_write_u32_at_e0(Ptr, u32)
        ),
        entry!(0x0047_72e0, bgsdestructibleobjectform_read_global_u32() -> u32),
        entry!(0x0047_7ba0, test_bit_23_at_8(Ptr) -> bool),
        entry!(0x0047_a500, bgsopencloseform_read_open_sequence_name() -> u32),
        entry!(0x0047_a510, bgsopencloseform_read_close_sequence_name() -> u32),
        entry!(0x0047_bcf0, test_bit_7_at_100(Ptr) -> bool),
        entry!(
            0x0047_fe10,
            tes_attack_damage_form_initialize_data_component(Ptr)
        ),
        entry!(0x0047_ff30, tes_attack_damage_form_get_attack_damage(Ptr) -> u16),
        entry!(0x0048_0d10, tes_biped_model_form_is_power_armor(Ptr) -> bool),
        entry!(0x0048_0d30, tesbipedmodelform_test_bit_2_at_8(Ptr) -> bool),
        entry!(0x0048_0d90, tes_biped_model_form_get_playable(Ptr) -> bool),
        entry!(0x0048_2f20, tesdescription_read_u8_at_620(Ptr) -> u8),
        entry!(0x0048_3170, tesenchantableform_write_u16_at_8(Ptr, u16)),
        entry!(0x0048_7220, tes_health_form_initialize_data_component(Ptr)),
        entry!(0x0048_98e0, tesmodel_read_warn_flag_byte() -> u8),
        entry!(
            0x0048_bad0,
            tes_reaction_form_initialize_data_component(Ptr)
        ),
        entry!(0x0049_38c0, run_read_u8_at_384(Ptr) -> u8),
        entry!(0x004a_60f0, use_weapon_actor_package_data_get_package_type(Ptr) -> u32),
        entry!(0x004a_7cd0, bgssceneinfo_write_bgs_scene_info_vtable(Ptr)),
        entry!(0x004a_82c0, bgssceneinfo_read_clear_texture_tracker() -> bool),
        entry!(0x004b_5150, bhk_serializable_get_rtti(Ptr) -> u32),
        entry!(0x004b_5190, bhk_action_get_rtti(Ptr) -> u32),
        entry!(0x004b_51d0, bhk_unary_action_get_rtti(Ptr) -> u32),
        entry!(0x004b_5210, bhk_mouse_spring_action_get_rtti(Ptr) -> u32),
        entry!(0x004b_5220, globalfunc_return_constant(Ptr) -> u32),
        entry!(0x004b_5f60, globalfunc_read_marker_word_a() -> u32),
        entry!(0x004b_5f70, globalfunc_read_marker_word_b() -> u32),
        entry!(0x004b_5f80, globalfunc_read_marker_word_c() -> u32),
        entry!(0x004b_5f90, globalfunc_read_marker_word_d() -> u32),
        entry!(0x004b_9e00, grid_array_ctor(Ptr) -> Ptr),
        entry!(0x004b_c3d0, write_global_u32_1(u32)),
        entry!(0x004b_c3e0, read_global_u32_1() -> u32),
        entry!(0x004b_c440, write_value_single(f32)),
        entry!(0x004b_ca60, inventorychanges_read_u32_at_4(Ptr) -> bool),
        entry!(0x004b_e180, inventorychanges_read_f32_at_17c(Ptr) -> f32),
        entry!(0x004b_e580, inventorychanges_read_u8_at_240(Ptr) -> u8),
        entry!(0x004b_fd80, inventorychanges_test_bit_0_at_180(Ptr) -> bool),
        entry!(0x004c_0bd0, inventorychanges_test_bit_7_at_8(Ptr) -> bool),
        entry!(0x004c_0cd0, inventorychanges_write_u32_at_1f0(Ptr, u32)),
        entry!(0x004c_94d0, inventorychanges_test_bit_1_at_ac(Ptr) -> bool),
        entry!(0x004d_5e00, miscstats_return_constant() -> u32),
        entry!(0x004d_8a00, read_u16_at_3c(Ptr) -> u16),
        entry!(0x004d_e890, read_splatter_tag() -> Ptr),
        entry!(0x004d_e8a0, write_flare_offset_scale(f32)),
        entry!(0x004d_e8b0, write_flare_mult(f32)),
        entry!(0x004d_e8c0, write_flare_fade_in(f32)),
        entry!(0x004d_e8d0, read_flare_fade_in() -> f32),
        entry!(0x004e_20b0, write_water_byte_7b4(u8)),
        entry!(0x004e_20f0, write_water_byte_1c4(u8)),
        entry!(0x004e_2100, write_u8_at_166(Ptr, u8)),
        entry!(0x004e_2120, write_u8_at_167(Ptr, u8)),
        entry!(0x004e_2140, write_u32_at_168(Ptr, u32)),
        entry!(0x004e_2180, read_water_underwater() -> u8),
        entry!(0x004f_9230, read_sound_handle_extra_tag() -> Ptr),
        entry!(0x004f_b970, read_u8_at_d9(Ptr) -> u8),
        entry!(0x004f_bb50, write_u32_at_58(Ptr)),
        entry!(0x004f_bf00, bgsmovablestatic_write_u32_at_6c(Ptr, u32)),
        entry!(0x004f_cbd0, write_u8_at_79a(Ptr, u8)),
        entry!(0x004f_d3a0, read_u32_at_74(Ptr) -> u32),
        entry!(0x004f_d3c0, read_u32_at_84(Ptr) -> u32),
        entry!(0x004f_d400, read_u32_at_a0(Ptr) -> u32),
        entry!(0x004f_d4f0, read_u32_at_60_1(Ptr) -> u32),
        entry!(0x004f_ebb0, bgstalkingactivator_write_u32_at_74(Ptr, u32)),
        entry!(0x004f_ebd0, bgstalkingactivator_write_u32_at_7c(Ptr, u32)),
        entry!(0x004f_ebf0, bgstalkingactivator_write_u32_at_94(Ptr, u32)),
        entry!(0x004f_f7e0, write_save_game_vtable(Ptr) -> Ptr),
        entry!(0x0050_2cb0, tesammo_write_u32_at_bc(Ptr, u32)),
        entry!(0x0050_3650, tesammo_member_address_at_a8(Ptr) -> Ptr),
        entry!(0x0050_39e0, tesammo_read_global_u32() -> u32),
        entry!(0x0050_4e60, member_address_at_1e8(Ptr) -> u32),
        entry!(0x0050_5c00, read_u8_at_99(Ptr) -> u8),
        entry!(0x0050_5c20, read_u8_at_9a(Ptr) -> u8),
        entry!(0x0050_6370, teseffectshader_member_address_at_14c(Ptr) -> u32),
        entry!(0x0050_6390, tes_effect_shader_member_address_at_158(Ptr) -> u32),
        entry!(0x0050_63b0, teseffectshader_member_address_at_164(Ptr) -> u32),
        entry!(0x0050_7740, teseffectshader_write_u32_at_110(Ptr, u32)),
        entry!(0x0050_7760, teseffectshader_write_u32_at_114(Ptr, u32)),
        entry!(0x0050_7b00, teseffectshader_read_f32_at_4c(Ptr) -> f32),
        entry!(0x0050_7b20, teseffectshader_read_f32_at_118(Ptr) -> f32),
        entry!(0x0050_7e10, read_f32_at_8c(Ptr) -> f32),
        entry!(0x0050_8050, read_f32_at_44(Ptr) -> f32),
        entry!(0x0050_8070, read_f32_at_110(Ptr) -> f32),
        entry!(0x0050_8100, read_f32_at_30(Ptr) -> f32),
        entry!(0x0050_8120, read_f32_at_34(Ptr) -> f32),
        entry!(0x0050_81b0, read_f32_at_58(Ptr) -> f32),
        entry!(0x0050_8d70, test_bit_13_at_8(Ptr) -> bool),
        entry!(0x0050_94b0, tesfurniture_read_u8_at_e(Ptr) -> u8),
        entry!(0x0050_9aa0, read_u8_at_4a(Ptr) -> u8),
        entry!(0x0050_9b20, write_u16_at_4c(Ptr, u16)),
        entry!(0x0050_c820, member_address_at_bc(Ptr) -> u32),
        entry!(0x0050_c9e0, write_u32_at_b8(Ptr, u32)),
        entry!(0x0050_d100, teslight_member_address_at_9c(Ptr) -> u32),
        entry!(0x0050_d1d0, teslight_test_bit_3_at_a8(Ptr) -> bool),
        entry!(0x0050_d1f0, teslight_test_bit_6_at_a8(Ptr) -> bool),
        entry!(0x0050_d210, teslight_test_bit_7_at_a8(Ptr) -> bool),
        entry!(0x0050_d230, teslight_test_bit_8_at_a8(Ptr) -> bool),
        entry!(0x0050_dd90, test_bit_0_at_a8(Ptr) -> bool),
        entry!(0x0050_de10, teslight_read_global_u32() -> u32),
        entry!(0x0051_0620, install_vtable_1(Ptr) -> Ptr),
        entry!(0x0051_4450, test_bit_3_at_8(Ptr) -> bool),
        entry!(0x0051_4f30, tesobjectbook_member_address_at_c0(Ptr) -> u32),
        entry!(0x0051_6bf0, tesobjectcont_read_u32_at_90(Ptr) -> u32),
        entry!(0x0051_9020, write_u32_at_688(Ptr, u32)),
        entry!(0x0051_a980, write_u32_at_a8(Ptr)),
        entry!(0x0051_cf90, ni_billboard_node_get_rtti(Ptr) -> u32),
        entry!(0x0051_d150, tesobjecttree_return_constant_1(Ptr) -> u32),
        entry!(0x0051_d1b0, tesobjecttree_return_constant_2(Ptr) -> u32),
        entry!(0x0052_4cb0, tesobjectweap_read_global_u32_1() -> u32),
        entry!(0x0052_4cc0, tesobjectweap_read_global_u32_2() -> u32),
        entry!(0x0052_4cd0, tesobjectweap_read_u8_at_d(Ptr) -> u8),
        entry!(0x0052_4d10, tesobjectweap_read_u8_at_64b(Ptr) -> u8),
        entry!(0x0052_4d30, tesobjectweap_write_u8_at_1f8(Ptr, u8)),
        entry!(0x0052_4d50, tesobjectweap_read_u8_at_1f8(Ptr) -> u8),
        entry!(0x0052_5420, tesobjectweap_read_global_u8() -> u8),
        entry!(0x0052_5be0, tesobjectweap_read_u8_at_b0(Ptr) -> u8),
        entry!(0x0052_cf80, ni_float_data_get_rtti(Ptr) -> u32),
        entry!(0x0052_d120, ni_color_data_get_rtti(Ptr) -> u32),
        entry!(0x0057_eef0, teswaterform_member_address_at_84(Ptr) -> Ptr),
        entry!(0x0058_b470, test_bit_7_at_28(Ptr) -> bool),
        entry!(0x0058_b4d0, test_bit_0_at_28(Ptr) -> bool),
        entry!(0x0058_b4f0, test_bit_1_at_28(Ptr) -> bool),
        entry!(0x0058_ccd0, test_bit_0_at_44_1(Ptr) -> bool),
        entry!(0x0058_ce30, test_bit_1_at_44(Ptr) -> bool),
        entry!(0x0058_de80, test_bit_0_at_44_2(Ptr) -> bool),
        entry!(0x0058_e430, write_u32_at_50(Ptr, u32)),
        entry!(0x0059_3220, run_read_global_u32() -> u32),
        entry!(0x005e_6420, bgsentrypointfunction_write_function_data_vtable_1(Ptr) -> Ptr),
        entry!(
            0x005e_6470,
            bgsentrypointfunction_write_function_data_vtable_2(Ptr)
        ),
        entry!(0x005e_9fb0, bgs_entry_point_perk_entry_get_function(Ptr) -> u8),
        entry!(0x005e_b7e0, bgsperk_member_address_at_5fc(Ptr) -> u32),
        entry!(0x005f_5760, member_address_at_54(Ptr) -> Ptr),
        entry!(0x005f_5820, write_u32_at_6c(Ptr)),
        entry!(0x005f_5f80, read_u32_at_60_2(Ptr) -> u32),
        entry!(0x005f_5fa0, read_u16_at_64(Ptr) -> u16),
        entry!(0x005f_5fc0, read_u16_at_66(Ptr) -> u16),
        entry!(0x005f_5fe0, read_u16_at_68(Ptr) -> u16),
        entry!(0x005f_60c0, read_u32_at_70(Ptr) -> u32),
        entry!(0x005f_78e0, tescreature_install_vtable(Ptr) -> Ptr),
        entry!(0x005f_a2c0, tescreature_write_u8_at_12d(Ptr, u8)),
        entry!(0x005f_bdb0, tescreature_write_u8_at_12c(Ptr, u8)),
        entry!(0x005f_c1b0, teseyes_write_u8_at_30(Ptr)),
        entry!(0x005f_dc30, write_u8_at_48(Ptr)),
        entry!(0x005f_df60, test_bit_1_at_48(Ptr) -> bool),
        entry!(0x005f_df80, test_bit_2_at_48(Ptr) -> bool),
        entry!(0x005f_f260, tesidleform_test_bit_0_at_3e(Ptr) -> bool),
        entry!(0x0060_08f0, tes_idle_manager_get_used_item() -> u32),
        entry!(0x0060_0900, tes_idle_manager_set_used_item(u32)),
        entry!(0x0060_0910, tesidlemanager_read_used_item_level() -> u32),
        entry!(0x0060_0920, tes_idle_manager_set_used_item_level(u32)),
        entry!(0x0060_0930, tesidlemanager_read_used_item_activate() -> u8),
        entry!(0x0060_0940, tes_idle_manager_set_used_item_activate(u8)),
        entry!(0x0060_41c0, tesnpc_read_global_u32_1() -> u32),
        entry!(0x0060_47a0, tesnpc_read_u8_at_7c5(Ptr) -> u8),
        entry!(0x0060_6800, tesnpc_member_address_at_16c(Ptr) -> u32),
        entry!(0x0060_7340, tesnpc_read_global_u32_2() -> u32),
        entry!(0x0060_7350, tesnpc_read_u16_at_4f8(Ptr) -> u16),
        entry!(0x0060_7830, tesnpc_write_f32_at_1a8(Ptr, f32)),
        entry!(0x0060_da90, member_address_at_6b0(Ptr) -> Ptr),
        entry!(0x0061_30e0, tesrace_member_address_at_80(Ptr) -> Ptr),
        entry!(0x0061_3790, tesrace_member_address_at_50(Ptr) -> Ptr),
        entry!(0x0061_3fb0, tesrace_write_u8_at_e1(Ptr, u8)),
        entry!(0x0061_4630, tesrace_read_global_u32() -> u32),
        entry!(0x0061_59e0, write_u32_at_e0c(Ptr, u32)),
        entry!(0x0061_e5e0, testopicinfo_member_address_at_23(Ptr) -> Ptr),
        entry!(0x0064_4640, combatformulas_read_i8_at_7c(Ptr) -> i8),
        entry!(0x0064_4660, combatformulas_read_f32_at_e0(Ptr) -> f32),
        entry!(0x0064_4790, combatformulas_read_f32_at_80(Ptr) -> f32),
        entry!(0x0064_47b0, combatformulas_read_f32_at_84(Ptr) -> f32),
        entry!(0x0064_47d0, combatformulas_read_f32_at_f4(Ptr) -> f32),
        entry!(0x0064_47f0, combatformulas_read_f32_at_fc(Ptr) -> f32),
        entry!(0x0064_4930, combatformulas_read_f32_at_94(Ptr) -> f32),
        entry!(0x0064_4950, combatformulas_read_f32_at_100(Ptr) -> f32),
        entry!(0x0064_4970, combatformulas_read_f32_at_104(Ptr) -> f32),
        entry!(0x0064_4a30, combatformulas_read_i8_at_58(Ptr) -> i8),
        entry!(0x0064_4a50, combatformulas_read_f32_at_c4(Ptr) -> f32),
        entry!(0x0064_4cc0, combatformulas_read_i8_at_59(Ptr) -> i8),
        entry!(0x0064_6230, combatformulas_test_bit_6_at_12c(Ptr) -> bool),
        entry!(0x0064_6f50, combatformulas_read_f32_at_124(Ptr) -> f32),
        entry!(0x0064_7790, combatformulas_test_bit_5_at_12c(Ptr) -> bool),
        entry!(0x0064_7ac0, run_read_u8_at_62(Ptr) -> u8),
        entry!(0x0067_d920, actor_package_data_write_actor_package_data_vtable_1(Ptr) -> Ptr),
        entry!(
            0x0067_d970,
            actor_package_data_write_actor_package_data_vtable_2(Ptr)
        ),
    ]
}
