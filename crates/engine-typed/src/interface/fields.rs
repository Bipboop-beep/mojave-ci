//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 0070a900
pub fn write_u8_0070a900(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x32;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0070b670
pub fn tile_image_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const TILE_IMAGE_TYPE: u32 = 0x386;
    TILE_IMAGE_TYPE
}

// Typed from 0070b680
pub fn tile_image_get_type_name(_e: &mut Engine, _this: Ptr) -> u32 {
    const TILE_IMAGE_TYPE_NAME: u32 = 0x0106_f044;
    TILE_IMAGE_TYPE_NAME
}

// Typed from 0070ec50
pub fn read_u8_0070ec50(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x162;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0070edc0
pub fn read_u8_0070edc0(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xd54;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00713d70
pub fn constant_00713d70(_e: &mut Engine) -> u32 {
    const UPDATE_LOCK: u32 = 0x011f_3330;
    UPDATE_LOCK
}

// Typed from 00713ee0
pub fn write_u8_00713ee0(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x34;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 00716440
pub fn read_f32_00716440(e: &mut Engine) -> f32 {
    const TIMER_RATE: u32 = 0x011a_c3a0;
    e.mem.f32(TIMER_RATE)
}

// Typed from 00717890
pub fn read_i32_00717890(e: &mut Engine) -> i32 {
    const INTEGER_011A0190: u32 = 0x011a_0190;
    e.mem.i32(INTEGER_011A0190)
}

// Typed from 00719b00
pub fn read_u8_00719b00(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x66d;
    const MASK: u8 = 4;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00726f00
pub fn recipe_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const RECIPE_MENU_CLASS: u32 = 0x435;
    RECIPE_MENU_CLASS
}

// Typed from 00726f10
pub fn constant_00726f10(_e: &mut Engine) -> u32 {
    const CATEGORY_ARRAY: u32 = 0x011d_8f08;
    CATEGORY_ARRAY
}

// Typed from 007273e0
pub fn constant_007273e0(_e: &mut Engine) -> u32 {
    const RECIPE_MENU_CLASS: u32 = 0x435;
    RECIPE_MENU_CLASS
}

// Typed from 0072ba80
pub fn ignore_0072ba80(_e: &mut Engine, _this: Ptr, _address: u32, _count: u32) {}

// Typed from 0073acf0
pub fn book_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const BOOK_MENU_CLASS: u32 = 0x402;
    BOOK_MENU_CLASS
}

// Typed from 0073b460
pub fn read_u8_0073b460(e: &mut Engine, book: u32) -> bool {
    const FIELD: u32 = 0xc0;
    const MASK: u8 = 2;
    e.mem.u8(book.wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00753760
pub fn constant_00753760(_e: &mut Engine) -> u32 {
    const CHAR_GEN_MENU_CLASS: u32 = 0x418;
    CHAR_GEN_MENU_CLASS
}

// Typed from 00757a10
pub fn computers_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const COMPUTERS_MENU_CLASS: u32 = 0x421;
    COMPUTERS_MENU_CLASS
}

// Typed from 00757e20
pub fn constant_00757e20(_e: &mut Engine) -> u32 {
    const COMPUTERS_MENU_CLASS: u32 = 0x421;
    COMPUTERS_MENU_CLASS
}

// Typed from 00757e80
pub fn read_u8_00757e80(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa5;
    const MASK: u8 = 4;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00758390
pub fn read_u8_00758390(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x74;
    const MASK: u8 = 2;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00758a60
pub fn read_u8_00758a60(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x74;
    const MASK: u8 = 4;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00759450
pub fn read_f32_00759450(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x2c;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00759540
pub fn read_u8_00759540(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa5;
    const MASK: u8 = 8;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00759d80
pub fn read_u8_00759d80(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x29;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0075b200
pub fn container_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const CONTAINER_MENU_CLASS: u32 = 0x3f0;
    CONTAINER_MENU_CLASS
}

// Typed from 0075b700
pub fn constant_0075b700(_e: &mut Engine) -> u32 {
    const CONTAINER_MENU_CLASS: u32 = 0x3f0;
    CONTAINER_MENU_CLASS
}

// Typed from 0075cc70
pub fn member_address_0075cc70(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0xdf4;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 0075f1c0
pub fn credits_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const CREDITS_MENU_CLASS: u32 = 0x417;
    CREDITS_MENU_CLASS
}

// Typed from 0075f5f0
pub fn constant_0075f5f0(_e: &mut Engine) -> u32 {
    const CREDITS_MENU_CLASS: u32 = 0x417;
    CREDITS_MENU_CLASS
}

// Typed from 00761460
pub fn write_u8_00761460(e: &mut Engine, value: u8) {
    const FLAG_011DCFA5: u32 = 0x011d_cfa5;
    e.mem.set_u8(FLAG_011DCFA5, value);
}

// Typed from 007618f0
pub fn dialog_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const DIALOG_MENU_CLASS: u32 = 0x3f1;
    DIALOG_MENU_CLASS
}

// Typed from 007620e0
pub fn constant_007620e0(_e: &mut Engine) -> u32 {
    const DIALOG_MENU_CLASS: u32 = 0x3f1;
    DIALOG_MENU_CLASS
}

// Typed from 00762130
pub fn write_u8_00762130(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xe2;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00765870
pub fn hacking_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const HACKING_MENU_CLASS: u32 = 0x41f;
    HACKING_MENU_CLASS
}

// Typed from 00766a40
pub fn constant_00766a40(_e: &mut Engine) -> u32 {
    const HACKING_MENU_CLASS: u32 = 0x41f;
    HACKING_MENU_CLASS
}

// Typed from 0076bdc0
pub fn hud_main_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x3ec;
    RESULT
}

// Typed from 007700d0
pub fn write_u8_007700d0(e: &mut Engine, this: Ptr, visible: u8) {
    const FIELD: u32 = 0x91;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), visible);
}

// Typed from 007721a0
pub fn read_u32_007721a0(e: &mut Engine, object: Ptr) -> Ptr {
    const FIELD: u32 = 0xe34;
    Ptr::new(e.mem.u32(object.addr().wrapping_add(FIELD)))
}

// Typed from 007735b0
pub fn read_u8_007735b0(e: &mut Engine, player: Ptr) -> u8 {
    const FIELD: u32 = 0x5f8;
    e.mem.u8(player.addr().wrapping_add(FIELD))
}

// Typed from 00778950
pub fn read_u32_00778950(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x188;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00778970
pub fn read_u32_00778970(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x18c;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 0077fb40
pub fn inventory_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const INVENTORY_MENU_CLASS: u32 = 0x3ea;
    INVENTORY_MENU_CLASS
}

// Typed from 0077ff80
pub fn constant_0077ff80(_e: &mut Engine) -> u32 {
    const INVENTORY_MENU_CLASS: u32 = 0x3ea;
    INVENTORY_MENU_CLASS
}

// Typed from 00780be0
pub fn write_u8_00780be0(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x13;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00784b80
pub fn level_up_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const LEVEL_UP_MENU_CLASS: u32 = 0x403;
    LEVEL_UP_MENU_CLASS
}

// Typed from 00785180
pub fn constant_00785180(_e: &mut Engine) -> u32 {
    const LEVEL_UP_MENU_CLASS: u32 = 0x403;
    LEVEL_UP_MENU_CLASS
}

// Typed from 00788730
pub fn loading_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const LOADING_MENU_CLASS: u32 = 0x3ef;
    LOADING_MENU_CLASS
}

// Typed from 00788a90
pub fn write_u8_00788a90(e: &mut Engine, value: u8) {
    const SWITCH_BYTE: u32 = 0x011d_cfb2;
    e.mem.set_u8(SWITCH_BYTE, value);
}

// Typed from 00788aa0
pub fn read_u8_00788aa0(e: &mut Engine) -> u8 {
    const SWITCH_BYTE: u32 = 0x011d_cfb2;
    e.mem.u8(SWITCH_BYTE)
}

// Typed from 00788f20
pub fn constant_00788f20(_e: &mut Engine) -> u32 {
    const LOADING_MENU_CLASS: u32 = 0x3ef;
    LOADING_MENU_CLASS
}

// Typed from 0078a930
pub fn read_u8_0078a930(e: &mut Engine) -> bool {
    const LIST_LOCKED: u32 = 0x011c_abb8;
    e.mem.u8(LIST_LOCKED) != 0
}

// Typed from 00791740
pub fn constant_00791740(_e: &mut Engine) -> u32 {
    const MENU_ID: u32 = 0x432;
    MENU_ID
}

// Typed from 00792780
pub fn write_u8_00792780(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x30;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007a8aa0
pub fn message_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x3e9;
    RESULT
}

// Typed from 007a8de0
pub fn constant_007a8de0(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 0x3e9;
    RESULT
}

// Typed from 007aa6a0
pub fn write_u8_007aa6a0(e: &mut Engine, value: u8) {
    const STATE_FLAG_01202D54: u32 = 0x0120_2d54;
    e.mem.set_u8(STATE_FLAG_01202D54, value);
}

// Typed from 007ac4f0
pub fn race_sex_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const RACE_SEX_MENU_CLASS: u32 = 0x40c;
    RACE_SEX_MENU_CLASS
}

// Typed from 007ac9c0
pub fn constant_007ac9c0(_e: &mut Engine) -> u32 {
    const RACE_SEX_MENU_CLASS: u32 = 0x40c;
    RACE_SEX_MENU_CLASS
}

// Typed from 007adcc0
pub fn write_u8_007adcc0(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x75d;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007b2550
pub fn write_u8_007b2550(e: &mut Engine, this: u32, value: u8) {
    const FIELD: u32 = 0xe4;
    e.mem.set_u8(this.wrapping_add(FIELD), value);
}

// Typed from 007b3720
pub fn write_u32_007b3720(e: &mut Engine, this: u32, value: u32) {
    const FIELD: u32 = 0x1d8;
    e.mem.set_u32(this.wrapping_add(FIELD), value);
}

// Typed from 007b8f10
pub fn read_u32_007b8f10(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x630;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 007bfbc0
pub fn sleep_wait_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const SLEEP_WAIT_MENU_CLASS: u32 = 0x3f4;
    SLEEP_WAIT_MENU_CLASS
}

// Typed from 007c0800
pub fn slot_machine_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x438;
    RESULT
}

// Typed from 007c1440
pub fn constant_007c1440(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 0x438;
    RESULT
}

// Typed from 007c6110
pub fn constant_007c6110(_e: &mut Engine) -> u32 {
    const SPECIAL_BOOK_MENU_CLASS: u32 = 0x424;
    SPECIAL_BOOK_MENU_CLASS
}

// Typed from 007cb4d0
pub fn start_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const START_MENU_CLASS: u32 = 0x3f5;
    START_MENU_CLASS
}

// Typed from 007cc6d0
pub fn constant_007cc6d0(_e: &mut Engine) -> u32 {
    const HELP_MENU_CLASS: u32 = 0x423;
    HELP_MENU_CLASS
}

// Typed from 007ce690
pub fn write_u32_007ce690(e: &mut Engine, this: Ptr) {
    const VTABLE_OPTION: u32 = 0x0107_6ee0;
    e.mem.set_u32(this.addr(), VTABLE_OPTION);
}

// Typed from 007cfd00
pub fn read_u8_007cfd00(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x49;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 007d0b90
pub fn write_u8_007d0b90(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 2;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 007d0bb0
pub fn write_u8_007d0bb0(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x87;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 007d0bd0
pub fn write_u8_007d0bd0(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x88;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007d1240
pub fn write_u32_007d1240(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x7b8;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007d1320
pub fn write_u32_007d1320(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x7c0;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007d1340
pub fn read_u32_007d1340(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x7c0;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 007d3170
pub fn read_u8_007d3170(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x85;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 007d5f10
pub fn read_u32_007d5f10(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr()) != 0
}

// Typed from 007d5f30
pub fn read_u32_007d5f30(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD)) != 0
}

// Typed from 007d6100
pub fn read_u32_007d6100(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x18f4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 007e1970
pub fn constant_007e1970(_e: &mut Engine) -> u32 {
    const SURGERY_MENU_CLASS: u32 = 0x41e;
    SURGERY_MENU_CLASS
}

// Typed from 007e6580
pub fn write_u8_007e6580(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x22;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007e68a0
pub fn trait_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const TRAIT_MENU_CLASS: u32 = 0x43c;
    TRAIT_MENU_CLASS
}

// Typed from 007e6dc0
pub fn constant_007e6dc0(_e: &mut Engine) -> u32 {
    const TRAIT_MENU_CLASS: u32 = 0x43c;
    TRAIT_MENU_CLASS
}

// Typed from 007e7ac0
pub fn trait_select_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const TRAIT_SELECT_MENU_CLASS: u32 = 0x434;
    TRAIT_SELECT_MENU_CLASS
}

// Typed from 007e7d90
pub fn constant_007e7d90(_e: &mut Engine) -> u32 {
    const TRAIT_SELECT_MENU_CLASS: u32 = 0x434;
    TRAIT_SELECT_MENU_CLASS
}

// Typed from 007e8e60
pub fn constant_007e8e60(_e: &mut Engine, _this: Ptr, _unused_0: u32, _unused_1: u32) -> bool {
    false
}

// Typed from 007eb8c0
pub fn constant_007eb8c0(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 0x420;
    RESULT
}

// Typed from 007f4810
pub fn read_u8_007f4810(e: &mut Engine, this: u32) -> u8 {
    const FIELD: u32 = 0x2b4;
    e.mem.u8(this.wrapping_add(FIELD))
}

// Typed from 007f5190
pub fn read_u32_007f5190(e: &mut Engine, this: u32) -> bool {
    const FIELD: u32 = 0x12c;
    const MASK: u32 = 0x800;
    e.mem.u32(this.wrapping_add(FIELD)) & MASK != 0
}

// Typed from 007f7c90
pub fn write_u8_007f7c90(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x2a;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007fdf30
pub fn controls_get_instance(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011f_35cc;
    e.mem.u32(GLOBAL)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_a900, write_u8_0070a900(Ptr, u8)),
        entry!(0x0070_b670, tile_image_get_type(Ptr) -> u32),
        entry!(0x0070_b680, tile_image_get_type_name(Ptr) -> u32),
        entry!(0x0070_ec50, read_u8_0070ec50(Ptr) -> u8),
        entry!(0x0070_edc0, read_u8_0070edc0(Ptr) -> u8),
        entry!(0x0071_3d70, constant_00713d70() -> u32),
        entry!(0x0071_3ee0, write_u8_00713ee0(Ptr)),
        entry!(0x0071_6440, read_f32_00716440() -> f32),
        entry!(0x0071_7890, read_i32_00717890() -> i32),
        entry!(0x0071_9b00, read_u8_00719b00(Ptr) -> bool),
        entry!(0x0072_6f00, recipe_menu_get_class(Ptr) -> u32),
        entry!(0x0072_6f10, constant_00726f10() -> u32),
        entry!(0x0072_73e0, constant_007273e0() -> u32),
        entry!(0x0072_ba80, ignore_0072ba80(Ptr, u32, u32)),
        entry!(0x0073_acf0, book_menu_get_class(Ptr) -> u32),
        entry!(0x0073_b460, read_u8_0073b460(u32) -> bool),
        entry!(0x0075_3760, constant_00753760() -> u32),
        entry!(0x0075_7a10, computers_menu_get_class(Ptr) -> u32),
        entry!(0x0075_7e20, constant_00757e20() -> u32),
        entry!(0x0075_7e80, read_u8_00757e80(Ptr) -> bool),
        entry!(0x0075_8390, read_u8_00758390(Ptr) -> bool),
        entry!(0x0075_8a60, read_u8_00758a60(Ptr) -> bool),
        entry!(0x0075_9450, read_f32_00759450(Ptr) -> f32),
        entry!(0x0075_9540, read_u8_00759540(Ptr) -> bool),
        entry!(0x0075_9d80, read_u8_00759d80(Ptr) -> u8),
        entry!(0x0075_b200, container_menu_get_class(Ptr) -> u32),
        entry!(0x0075_b700, constant_0075b700() -> u32),
        entry!(0x0075_cc70, member_address_0075cc70(Ptr) -> u32),
        entry!(0x0075_f1c0, credits_menu_get_class(Ptr) -> u32),
        entry!(0x0075_f5f0, constant_0075f5f0() -> u32),
        entry!(0x0076_1460, write_u8_00761460(u8)),
        entry!(0x0076_18f0, dialog_menu_get_class(Ptr) -> u32),
        entry!(0x0076_20e0, constant_007620e0() -> u32),
        entry!(0x0076_2130, write_u8_00762130(Ptr, u8)),
        entry!(0x0076_5870, hacking_menu_get_class(Ptr) -> u32),
        entry!(0x0076_6a40, constant_00766a40() -> u32),
        entry!(0x0076_bdc0, hud_main_menu_get_class(Ptr) -> u32),
        entry!(0x0077_00d0, write_u8_007700d0(Ptr, u8)),
        entry!(0x0077_21a0, read_u32_007721a0(Ptr) -> Ptr),
        entry!(0x0077_35b0, read_u8_007735b0(Ptr) -> u8),
        entry!(0x0077_8950, read_u32_00778950(Ptr) -> u32),
        entry!(0x0077_8970, read_u32_00778970(Ptr) -> u32),
        entry!(0x0077_fb40, inventory_menu_get_class(Ptr) -> u32),
        entry!(0x0077_ff80, constant_0077ff80() -> u32),
        entry!(0x0078_0be0, write_u8_00780be0(Ptr, u8)),
        entry!(0x0078_4b80, level_up_menu_get_class(Ptr) -> u32),
        entry!(0x0078_5180, constant_00785180() -> u32),
        entry!(0x0078_8730, loading_menu_get_class(Ptr) -> u32),
        entry!(0x0078_8a90, write_u8_00788a90(u8)),
        entry!(0x0078_8aa0, read_u8_00788aa0() -> u8),
        entry!(0x0078_8f20, constant_00788f20() -> u32),
        entry!(0x0078_a930, read_u8_0078a930() -> bool),
        entry!(0x0079_1740, constant_00791740() -> u32),
        entry!(0x0079_2780, write_u8_00792780(Ptr, u8)),
        entry!(0x007a_8aa0, message_menu_get_class(Ptr) -> u32),
        entry!(0x007a_8de0, constant_007a8de0() -> u32),
        entry!(0x007a_a6a0, write_u8_007aa6a0(u8)),
        entry!(0x007a_c4f0, race_sex_menu_get_class(Ptr) -> u32),
        entry!(0x007a_c9c0, constant_007ac9c0() -> u32),
        entry!(0x007a_dcc0, write_u8_007adcc0(Ptr, u8)),
        entry!(0x007b_2550, write_u8_007b2550(u32, u8)),
        entry!(0x007b_3720, write_u32_007b3720(u32, u32)),
        entry!(0x007b_8f10, read_u32_007b8f10(Ptr) -> u32),
        entry!(0x007b_fbc0, sleep_wait_menu_get_class(Ptr) -> u32),
        entry!(0x007c_0800, slot_machine_menu_get_class(Ptr) -> u32),
        entry!(0x007c_1440, constant_007c1440() -> u32),
        entry!(0x007c_6110, constant_007c6110() -> u32),
        entry!(0x007c_b4d0, start_menu_get_class(Ptr) -> u32),
        entry!(0x007c_c6d0, constant_007cc6d0() -> u32),
        entry!(0x007c_e690, write_u32_007ce690(Ptr)),
        entry!(0x007c_fd00, read_u8_007cfd00(Ptr) -> u8),
        entry!(0x007d_0b90, write_u8_007d0b90(Ptr)),
        entry!(0x007d_0bb0, write_u8_007d0bb0(Ptr)),
        entry!(0x007d_0bd0, write_u8_007d0bd0(Ptr, u8)),
        entry!(0x007d_1240, write_u32_007d1240(Ptr, u32)),
        entry!(0x007d_1320, write_u32_007d1320(Ptr, u32)),
        entry!(0x007d_1340, read_u32_007d1340(Ptr) -> u32),
        entry!(0x007d_3170, read_u8_007d3170(Ptr) -> u8),
        entry!(0x007d_5f10, read_u32_007d5f10(Ptr) -> bool),
        entry!(0x007d_5f30, read_u32_007d5f30(Ptr) -> bool),
        entry!(0x007d_6100, read_u32_007d6100(Ptr) -> u32),
        entry!(0x007e_1970, constant_007e1970() -> u32),
        entry!(0x007e_6580, write_u8_007e6580(Ptr, u8)),
        entry!(0x007e_68a0, trait_menu_get_class(Ptr) -> u32),
        entry!(0x007e_6dc0, constant_007e6dc0() -> u32),
        entry!(0x007e_7ac0, trait_select_menu_get_class(Ptr) -> u32),
        entry!(0x007e_7d90, constant_007e7d90() -> u32),
        entry!(0x007e_8e60, constant_007e8e60(Ptr, u32, u32) -> bool),
        entry!(0x007e_b8c0, constant_007eb8c0() -> u32),
        entry!(0x007f_4810, read_u8_007f4810(u32) -> u8),
        entry!(0x007f_5190, read_u32_007f5190(u32) -> bool),
        entry!(0x007f_7c90, write_u8_007f7c90(Ptr, u8)),
        entry!(0x007f_df30, controls_get_instance() -> u32),
    ]
}
