//! Leaf methods for Bethesda engine objects, including their fixed vtable answers.
use engine_core::prelude::*;

/// The low byte of a word, as the exe stores a `BYTE`.
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn low8(value: u32) -> u8 {
    value as u8
}

pub(super) fn line_address(this: Ptr, column: i32) -> u32 {
    this.addr()
        .wrapping_add(0x2284)
        .wrapping_add(u32::from_le_bytes(column.to_le_bytes()).wrapping_mul(4))
}

// Typed from 00a0bae0
pub fn tile_special_bounds_check(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> bool {
    true
}

// Typed from 00a0e750
pub fn current_line(e: &mut Engine, this: Ptr, column: i32) -> i32 {
    e.mem.i32(line_address(this, column))
}

// Typed from 00a11860
pub fn set_current_line(e: &mut Engine, this: Ptr, column: i32, line: i32) {
    e.mem.set_i32(line_address(this, column), line);
}

// Typed from 00a1e720
pub fn store_map_item(e: &mut Engine, _this: Ptr, node: u32, key: u32, value: u32) {
    e.mem.set_u32(node + 4, key);
    e.mem.set_u32(node + 8, value);
}

// Typed from 00af23d0
pub fn init_award_pair(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, 0);
    e.mem.set_u32(this.wrapping_add(4), 0);
    this
}

// Typed from 00af2c40
pub fn dlc_ready(_e: &mut Engine, _this: u32) -> u8 {
    1
}

// Typed from 00af2d20
pub fn utility_ready(_e: &mut Engine) -> u8 {
    1
}

// Typed from 00af2f60
pub fn clear_save_word(e: &mut Engine, this: u32) {
    e.mem.set_u32(this.wrapping_add(8), 0);
}

// Typed from 00af3000
pub fn set_save_word(e: &mut Engine, this: u32, value: u32) {
    e.mem.set_u32(this.wrapping_add(8), value);
}

// Typed from 00af3120
pub fn destroy_system_utility(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010a_42b4);
}

// Typed from 00af3420
pub fn destroy_message_dialog(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010a_42cc);
}

// Typed from 00af35c0
pub fn destroy_strings(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010a_42dc);
}

// Typed from 00af38d0
pub fn init_cache_drive(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, 0x010a_42ec);
    e.mem.set_u8(this.wrapping_add(4), 0);
    e.mem.set_u32(this.wrapping_add(8), 0);
    this
}

// Typed from 00af3900
pub fn destroy_cache_drive(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010a_42ec);
}

// Typed from 00af3980
pub fn init_game_data(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, 0x010a_42fc);
    e.mem.set_u8(this.wrapping_add(4), 0);
    e.mem.set_u8(this.wrapping_add(5), 0);
    e.mem.set_u32(this.wrapping_add(8), 0);
    e.mem.set_u32(this.wrapping_add(0x84c), 0);
    this
}

// Typed from 00af39c0
pub fn destroy_game_data(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010a_42fc);
}

// Typed from 00af3a40
pub fn init_disc_boot(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, 0x010a_4318);
    e.mem.set_u32(this.wrapping_add(0x44), 0);
    e.mem.set_u8(this.wrapping_add(0x48), 0);
    e.mem.set_u32(this.wrapping_add(0x4c), 0);
    e.mem.set_u8(this.wrapping_add(4), 0);
    this
}

// Typed from 00af3a80
pub fn destroy_disc_boot(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010a_4318);
}

// Typed from 00af3b20
pub fn init_system_info(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, 0x010a_4328);
    e.mem.set_u32(this.wrapping_add(4), 0x10);
    this
}

// Typed from 00af3b50
pub fn destroy_system_info(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010a_4328);
}

// Typed from 00af3b80
pub fn reset_system_info(e: &mut Engine, this: u32) {
    e.mem.set_u32(this.wrapping_add(4), 0x10);
}

// Typed from 00b00880
pub fn init_package(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u8(this.addr().wrapping_add(4), 0);
    this
}

// Typed from 00b008b0
pub fn set_package_word(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    e.mem.set_u32(this.addr(), value);
    this
}

// Typed from 00b00970
pub fn set_package_global(e: &mut Engine, value: u32) -> u32 {
    e.set_global(0x011f_8250, value);
    value
}

// Typed from 00b01c40
pub fn set_file_flag(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x45), value);
}

// Typed from 00b01cf0
pub fn file_cache_slot_2c(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00b029a0
pub fn init_cache_entry(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010a_48e8);
    this
}

// Typed from 00c43d60
pub fn open_settings(e: &mut Engine, this: Ptr, _unused_1: u32) -> bool {
    e.mem.set_u32(this.addr().wrapping_add(0x108), this.addr());
    true
}

// Typed from 00c43d80
pub fn close_settings(e: &mut Engine, this: Ptr) -> bool {
    e.mem.set_u32(this.addr().wrapping_add(0x108), 0);
    true
}

// Typed from 00b4f5d0
pub fn second_accumulator(e: &mut Engine) -> u32 {
    e.global::<u32>(0x011f_95f0)
}

// Typed from 00b54620
pub fn init_pointer(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 00b57fc0
pub fn distant_lod_status(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    0
}

// Typed from 00b60330
pub fn extra_lighting_enabled(e: &mut Engine) -> u32 {
    let enabled = e.global::<u8>(0x011f_9427) == 0
        && e.global::<u32>(0x011f_95e4) != 0
        && e.global::<u8>(0x011f_91d8) & 0x20 != 0
        && e.global::<i32>(0x011f_91c0) >= 2;
    u32::from(enabled)
}

// Typed from 00b60d70
pub fn set_shader_word(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x90, value);
}

// Typed from 00b63bd0
pub fn set_accumulator_item(e: &mut Engine, _this: u32, target: u32, value: u32, flag: u8) {
    e.mem.set_u32(target.wrapping_add(4), value);
    e.mem.set_u8(target.wrapping_add(8), flag);
}

// Typed from 00b671d0
pub fn set_clamp_mode(e: &mut Engine, this: Ptr, mode: u32) {
    e.mem.set_u32(this.addr() + 0xd8, mode);
}

// Typed from 00b671e0
pub fn lighting_count(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr() + 0xa8)
}

// Typed from 00b671f0
pub fn lighting_index(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr() + 0xc8)
}

// Typed from 00b67260
pub fn lighting_texture(e: &mut Engine, this: Ptr, kind: u32, index: u32) -> u32 {
    let array = e.mem.u32(
        this.addr()
            .wrapping_add(kind.wrapping_mul(4))
            .wrapping_add(0xac),
    );
    e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00b67280
pub fn first_texture(e: &mut Engine, this: Ptr) -> u32 {
    let array = e.mem.u32(this.addr() + 0xac);
    e.mem.u32(array)
}

// Typed from 00b6d120
pub fn shadow_texture(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0xa8))
}

// Typed from 00b988c0
pub fn init_persistent_list(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0x010b_7dc0);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, 0);
    this
}

// Typed from 00bb6050
pub fn distant_tree_declaration(e: &mut Engine, this: Ptr, _unused_0: u32, _unused_1: u32) -> u32 {
    e.mem.u32(this.addr() + 0x80)
}

// Typed from 00bb79d0
pub fn set_tree_flag(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0xac), value);
}

// Typed from 00ba4250
pub fn set_effect_word(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x58, value);
}

// Typed from 00ba4260
pub fn set_effect_flag(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x5c, value);
}

// Typed from 00bad4d0
pub fn hdr_active(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.global::<u8>(0x011f_941e) != 0 && e.mem.u32(this.addr() + 0x6c) != 0)
}

// Typed from 00bad4f0
pub fn set_hdr_data(e: &mut Engine, this: Ptr, data: u32) {
    e.mem.set_u8(this.addr() + 5, 1);
    e.mem.set_u32(this.addr() + 0x6c, data);
}

// Typed from 00bc2b20
pub fn set_texture_word(e: &mut Engine, this: Ptr, value: u32, _unused_2: u32, _unused_3: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0xc), value);
}

// Typed from 00bc4980
pub fn set_beam_state(e: &mut Engine, this: Ptr, word: u32, flag: u32) {
    e.mem.set_u32(this.addr() + 0x6c, word);
    e.mem.set_u8(this.addr() + 0x64, low8(flag));
}

// Typed from 00bd5470
pub fn set_shader_state(e: &mut Engine, this: Ptr, word: u32, flag: u32) {
    e.mem.set_u32(this.addr() + 0x74, word);
    e.mem.set_u8(this.addr() + 0x78, low8(flag));
}

// Typed from 00c03340
pub fn effect_active(e: &mut Engine, _this: Ptr) -> u8 {
    e.global::<u8>(0x0120_23f0)
}

// Typed from 00c036e0
pub fn set_effect_data(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u8(this.addr() + 5, 1);
    e.mem.set_u32(this.addr() + 0x58, value);
}

// Typed from 00a99940
pub fn integers_extra_data_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(0x011f_5f24)
}

// Typed from 00a99c60
pub fn integer_extra_data_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(0x011f_5f2c)
}

// Typed from 00b827b0
pub fn effect_record_a(_e: &mut Engine) -> Ptr {
    Ptr::new(0x011f_f498)
}

// Typed from 00b887b0
pub fn effect_record_b(_e: &mut Engine) -> Ptr {
    Ptr::new(0x011f_f8d8)
}

// Typed from 00bb1d30
pub fn decal_record(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(0x0120_0610)
}

// Typed from 00bb7d60
pub fn tile_shader_property_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(0x0120_07d8)
}

// Typed from 00bb8170
pub fn tile_shader_record(_e: &mut Engine) -> Ptr {
    Ptr::new(0x0120_07e0)
}

// Typed from 00bc1f90
pub fn bolt_shader_property_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(0x0120_1f68)
}

// Typed from 00bc29d0
pub fn bolt_shader_record(_e: &mut Engine) -> Ptr {
    Ptr::new(0x0120_1f74)
}

// Typed from 00bc2bc0
pub fn texture_record(_e: &mut Engine) -> Ptr {
    Ptr::new(0x0120_1f84)
}

// Typed from 00bc4970
pub fn beam_shader_record(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(0x0120_1fc8)
}

// Typed from 00bc5440
pub fn fog_shader_record(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(0x0120_1fd8)
}

// Typed from 00bd2c30
pub fn pass_record(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(0x0120_233c)
}

// Typed from 00bd4560
pub fn environment_record(_e: &mut Engine) -> Ptr {
    Ptr::new(0x0120_2348)
}

// Typed from 00bd5460
pub fn lighting_record(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(0x0120_23c8)
}

// Typed from 00c1f4e0
pub fn set_modifier_active(e: &mut Engine, this: Ptr, active: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x14), active);
}

// Typed from 00c3be40
pub fn message_v_send(_e: &mut Engine, _unused_0: u32, _unused_1: u32, _unused_2: u32) -> u32 {
    0
}

// Typed from 00c3be50
pub fn message_ready(_e: &mut Engine) -> bool {
    true
}

// Typed from 00c45820
pub fn set_time_budget(e: &mut Engine, value: u32) {
    e.mem.set_u32(0x011a_f758, value);
}

// Typed from 00c46230
pub fn clear_handle(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 00c4f420
pub fn copy_portal_sides(e: &mut Engine, this: Ptr, clone: Ptr, _unused_2: Ptr) {
    let a = e.mem.u32(this.addr() + 0xfc);
    e.mem.set_u32(clone.addr().wrapping_add(0xfc), a);
    let b = e.mem.u32(this.addr() + 0x100);
    e.mem.set_u32(clone.addr().wrapping_add(0x100), b);
}

// Typed from 00c50ec0
pub fn find_child_index(e: &mut Engine, this: Ptr, child: u32) -> u32 {
    let base = this.addr();
    let count = u32::from(e.mem.u16(base + 0xa8));
    (0..count)
        .find(|index| e.mem.u32(e.mem.u32(base + 0xa0) + 4 * index) == child)
        .unwrap_or(0xffff_ffff)
}

// Typed from 00c5dcb0
pub fn set_texture_index(e: &mut Engine, this: Ptr, value: u16) {
    e.mem.set_u16(this.addr() + 0xba, value);
}

// Typed from 00c5ede0
pub fn texture_buffer_entry(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let buffer = e.mem.u32(this.addr() + 0x10);
    e.mem.u32(buffer.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00c3f650
pub fn key_bucket(e: &mut Engine, this: Ptr, key_low: u32, _unused_high: u32) -> u32 {
    key_low % e.mem.u32(this.addr().wrapping_add(8))
}

// Typed from 00c3f670
pub fn key_word_pair(_e: &mut Engine, _this: Ptr, low: u32, high: u32) -> u64 {
    u64::from(low) | (u64::from(high) << 32)
}

// Typed from 00c3f690
pub fn store_key(e: &mut Engine, _this: Ptr, low: u32, high: u32, out: Ptr) {
    e.mem.set_u32(out.addr(), low);
    e.mem.set_u32(out.addr().wrapping_add(4), high);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a0_bae0, tile_special_bounds_check(Ptr, u32, u32) -> bool),
        entry!(0x00a0_e750, current_line(Ptr, i32) -> i32),
        entry!(0x00a1_1860, set_current_line(Ptr, i32, i32)),
        entry!(0x00a1_e720, store_map_item(Ptr, u32, u32, u32)),
        entry!(0x00af_23d0, init_award_pair(u32) -> u32),
        entry!(0x00af_2c40, dlc_ready(u32) -> u8),
        entry!(0x00af_2d20, utility_ready() -> u8),
        entry!(0x00af_2f60, clear_save_word(u32)),
        entry!(0x00af_3000, set_save_word(u32, u32)),
        entry!(0x00af_3120, destroy_system_utility(u32)),
        entry!(0x00af_3420, destroy_message_dialog(u32)),
        entry!(0x00af_35c0, destroy_strings(u32)),
        entry!(0x00af_38d0, init_cache_drive(u32) -> u32),
        entry!(0x00af_3900, destroy_cache_drive(u32)),
        entry!(0x00af_3980, init_game_data(u32) -> u32),
        entry!(0x00af_39c0, destroy_game_data(u32)),
        entry!(0x00af_3a40, init_disc_boot(u32) -> u32),
        entry!(0x00af_3a80, destroy_disc_boot(u32)),
        entry!(0x00af_3b20, init_system_info(u32) -> u32),
        entry!(0x00af_3b50, destroy_system_info(u32)),
        entry!(0x00af_3b80, reset_system_info(u32)),
        entry!(0x00b0_0880, init_package(Ptr) -> Ptr),
        entry!(0x00b0_08b0, set_package_word(Ptr, u32) -> Ptr),
        entry!(0x00b0_0970, set_package_global(u32) -> u32),
        entry!(0x00b0_1c40, set_file_flag(Ptr, u8)),
        entry!(0x00b0_1cf0, file_cache_slot_2c(Ptr, u32, u32, u32, u32)),
        entry!(0x00b0_29a0, init_cache_entry(Ptr) -> Ptr),
        entry!(0x00c4_3d60, open_settings(Ptr, u32) -> bool),
        entry!(0x00c4_3d80, close_settings(Ptr) -> bool),
        entry!(0x00b4_f5d0, second_accumulator() -> u32),
        entry!(0x00b5_4620, init_pointer(Ptr)),
        entry!(0x00b5_7fc0, distant_lod_status(Ptr, u32, u32, u32) -> u32),
        entry!(0x00b6_0330, extra_lighting_enabled() -> u32),
        entry!(0x00b6_0d70, set_shader_word(Ptr, u32)),
        entry!(0x00b6_3bd0, set_accumulator_item(u32, u32, u32, u8)),
        entry!(0x00b6_71d0, set_clamp_mode(Ptr, u32)),
        entry!(0x00b6_71e0, lighting_count(Ptr) -> u16),
        entry!(0x00b6_71f0, lighting_index(Ptr) -> u16),
        entry!(0x00b6_7260, lighting_texture(Ptr, u32, u32) -> u32),
        entry!(0x00b6_7280, first_texture(Ptr) -> u32),
        entry!(0x00b6_d120, shadow_texture(Ptr) -> u32),
        entry!(0x00b9_88c0, init_persistent_list(Ptr) -> Ptr),
        entry!(0x00bb_6050, distant_tree_declaration(Ptr, u32, u32) -> u32),
        entry!(0x00bb_79d0, set_tree_flag(Ptr, u8)),
        entry!(0x00ba_4250, set_effect_word(Ptr, u32)),
        entry!(0x00ba_4260, set_effect_flag(Ptr, u8)),
        entry!(0x00ba_d4d0, hdr_active(Ptr) -> u32),
        entry!(0x00ba_d4f0, set_hdr_data(Ptr, u32)),
        entry!(0x00bc_2b20, set_texture_word(Ptr, u32, u32, u32)),
        entry!(0x00bc_4980, set_beam_state(Ptr, u32, u32)),
        entry!(0x00bd_5470, set_shader_state(Ptr, u32, u32)),
        entry!(0x00c0_3340, effect_active(Ptr) -> u8),
        entry!(0x00c0_36e0, set_effect_data(Ptr, u32)),
        entry!(0x00a9_9940, integers_extra_data_rtti() -> Ptr),
        entry!(0x00a9_9c60, integer_extra_data_rtti() -> Ptr),
        entry!(0x00b8_27b0, effect_record_a() -> Ptr),
        entry!(0x00b8_87b0, effect_record_b() -> Ptr),
        entry!(0x00bb_1d30, decal_record(Ptr) -> Ptr),
        entry!(0x00bb_7d60, tile_shader_property_rtti() -> Ptr),
        entry!(0x00bb_8170, tile_shader_record() -> Ptr),
        entry!(0x00bc_1f90, bolt_shader_property_rtti() -> Ptr),
        entry!(0x00bc_29d0, bolt_shader_record() -> Ptr),
        entry!(0x00bc_2bc0, texture_record() -> Ptr),
        entry!(0x00bc_4970, beam_shader_record(Ptr) -> Ptr),
        entry!(0x00bc_5440, fog_shader_record(Ptr) -> Ptr),
        entry!(0x00bd_2c30, pass_record(Ptr) -> Ptr),
        entry!(0x00bd_4560, environment_record() -> Ptr),
        entry!(0x00bd_5460, lighting_record(Ptr) -> Ptr),
        entry!(0x00c1_f4e0, set_modifier_active(Ptr, u8)),
        entry!(0x00c3_be40, message_v_send(u32, u32, u32) -> u32),
        entry!(0x00c3_be50, message_ready() -> bool),
        entry!(0x00c4_5820, set_time_budget(u32)),
        entry!(0x00c4_6230, clear_handle(Ptr)),
        entry!(0x00c4_f420, copy_portal_sides(Ptr, Ptr, Ptr)),
        entry!(0x00c5_0ec0, find_child_index(Ptr, u32) -> u32),
        entry!(0x00c5_dcb0, set_texture_index(Ptr, u16)),
        entry!(0x00c5_ede0, texture_buffer_entry(Ptr, u32) -> u32),
        entry!(0x00c3_f650, key_bucket(Ptr, u32, u32) -> u32),
        entry!(0x00c3_f670, key_word_pair(Ptr, u32, u32) -> u64),
        entry!(0x00c3_f690, store_key(Ptr, u32, u32, Ptr)),
    ]
}
