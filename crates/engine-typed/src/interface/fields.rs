//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 0070a900
pub fn interfacemanager_write_u8_at_32(e: &mut Engine, this: Ptr, value: u8) {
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
pub fn interfacemanager_read_u8_at_162(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x162;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0070edc0
pub fn interfacemanager_read_u8_at_d54(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xd54;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00713d70
pub fn interfacemanager_return_constant(_e: &mut Engine) -> u32 {
    const UPDATE_LOCK: u32 = 0x011f_3330;
    UPDATE_LOCK
}

// Typed from 00713ee0
pub fn interfacemanager_write_u8_at_34(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x34;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 00716440
pub fn interfacemanager_read_timer_rate(e: &mut Engine) -> f32 {
    const TIMER_RATE: u32 = 0x011a_c3a0;
    e.mem.f32(TIMER_RATE)
}

// Typed from 00717890
pub fn interfacemanager_read_integer(e: &mut Engine) -> i32 {
    const INTEGER: u32 = 0x011a_0190;
    e.mem.i32(INTEGER)
}

// Typed from 00719b00
pub fn interfacemanager_test_bit_2_at_66d(e: &mut Engine, this: Ptr) -> bool {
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
pub fn recipemenu_return_constant_1(_e: &mut Engine) -> u32 {
    const CATEGORY_ARRAY: u32 = 0x011d_8f08;
    CATEGORY_ARRAY
}

// Typed from 007273e0
pub fn recipemenu_return_constant_2(_e: &mut Engine) -> u32 {
    const RECIPE_MENU_CLASS: u32 = 0x435;
    RECIPE_MENU_CLASS
}

// Typed from 0072ba80
pub fn recipemenu_empty_callback(_e: &mut Engine, _this: Ptr, _address: u32, _count: u32) {}

// Typed from 0073acf0
pub fn book_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const BOOK_MENU_CLASS: u32 = 0x402;
    BOOK_MENU_CLASS
}

// Typed from 0073b460
pub fn bookmenu_test_bit_1_at_c0(e: &mut Engine, book: u32) -> bool {
    const FIELD: u32 = 0xc0;
    const MASK: u8 = 2;
    e.mem.u8(book.wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00753760
pub fn chargenmenu_return_constant(_e: &mut Engine) -> u32 {
    const CHAR_GEN_MENU_CLASS: u32 = 0x418;
    CHAR_GEN_MENU_CLASS
}

// Typed from 00757a10
pub fn computers_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const COMPUTERS_MENU_CLASS: u32 = 0x421;
    COMPUTERS_MENU_CLASS
}

// Typed from 00757e20
pub fn computersmenu_return_constant(_e: &mut Engine) -> u32 {
    const COMPUTERS_MENU_CLASS: u32 = 0x421;
    COMPUTERS_MENU_CLASS
}

// Typed from 00757e80
pub fn computersmenu_test_bit_2_at_a5(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa5;
    const MASK: u8 = 4;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00758390
pub fn computersmenu_test_bit_1_at_74(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x74;
    const MASK: u8 = 2;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00758a60
pub fn computersmenu_test_bit_2_at_74(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x74;
    const MASK: u8 = 4;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00759450
pub fn computersmenu_read_f32_at_2c(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x2c;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00759540
pub fn computersmenu_test_bit_3_at_a5(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0xa5;
    const MASK: u8 = 8;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00759d80
pub fn computersmenu_read_u8_at_29(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x29;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0075b200
pub fn container_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const CONTAINER_MENU_CLASS: u32 = 0x3f0;
    CONTAINER_MENU_CLASS
}

// Typed from 0075b700
pub fn containermenu_return_constant(_e: &mut Engine) -> u32 {
    const CONTAINER_MENU_CLASS: u32 = 0x3f0;
    CONTAINER_MENU_CLASS
}

// Typed from 0075cc70
pub fn containermenu_member_address_at_df4(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0xdf4;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 0075f1c0
pub fn credits_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const CREDITS_MENU_CLASS: u32 = 0x417;
    CREDITS_MENU_CLASS
}

// Typed from 0075f5f0
pub fn creditsmenu_return_constant(_e: &mut Engine) -> u32 {
    const CREDITS_MENU_CLASS: u32 = 0x417;
    CREDITS_MENU_CLASS
}

// Typed from 00761460
pub fn creditsmenu_write_global_u8(e: &mut Engine, value: u8) {
    const FLAG: u32 = 0x011d_cfa5;
    e.mem.set_u8(FLAG, value);
}

// Typed from 007618f0
pub fn dialog_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const DIALOG_MENU_CLASS: u32 = 0x3f1;
    DIALOG_MENU_CLASS
}

// Typed from 007620e0
pub fn dialogmenu_return_constant(_e: &mut Engine) -> u32 {
    const DIALOG_MENU_CLASS: u32 = 0x3f1;
    DIALOG_MENU_CLASS
}

// Typed from 00762130
pub fn dialogmenu_write_u8_at_e2(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xe2;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00765870
pub fn hacking_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const HACKING_MENU_CLASS: u32 = 0x41f;
    HACKING_MENU_CLASS
}

// Typed from 00766a40
pub fn hackingmenu_return_constant(_e: &mut Engine) -> u32 {
    const HACKING_MENU_CLASS: u32 = 0x41f;
    HACKING_MENU_CLASS
}

// Typed from 0076bdc0
pub fn hud_main_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x3ec;
    RESULT
}

// Typed from 007700d0
pub fn hudmainmenu_write_u8_at_91(e: &mut Engine, this: Ptr, visible: u8) {
    const FIELD: u32 = 0x91;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), visible);
}

// Typed from 007721a0
pub fn hudmainmenu_read_u32_at_e34(e: &mut Engine, object: Ptr) -> Ptr {
    const FIELD: u32 = 0xe34;
    Ptr::new(e.mem.u32(object.addr().wrapping_add(FIELD)))
}

// Typed from 007735b0
pub fn hudmainmenu_read_u8_at_5f8(e: &mut Engine, player: Ptr) -> u8 {
    const FIELD: u32 = 0x5f8;
    e.mem.u8(player.addr().wrapping_add(FIELD))
}

// Typed from 00778950
pub fn hudmainmenu_read_u32_at_188(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x188;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00778970
pub fn hudmainmenu_read_u32_at_18c(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x18c;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 0077fb40
pub fn inventory_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const INVENTORY_MENU_CLASS: u32 = 0x3ea;
    INVENTORY_MENU_CLASS
}

// Typed from 0077ff80
pub fn inventorymenu_return_constant(_e: &mut Engine) -> u32 {
    const INVENTORY_MENU_CLASS: u32 = 0x3ea;
    INVENTORY_MENU_CLASS
}

// Typed from 00780be0
pub fn inventorymenu_write_u8_at_13(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x13;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00784b80
pub fn level_up_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const LEVEL_UP_MENU_CLASS: u32 = 0x403;
    LEVEL_UP_MENU_CLASS
}

// Typed from 00785180
pub fn levelupmenu_return_constant(_e: &mut Engine) -> u32 {
    const LEVEL_UP_MENU_CLASS: u32 = 0x403;
    LEVEL_UP_MENU_CLASS
}

// Typed from 00788730
pub fn loading_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const LOADING_MENU_CLASS: u32 = 0x3ef;
    LOADING_MENU_CLASS
}

// Typed from 00788a90
pub fn loadingmenu_write_switch_byte(e: &mut Engine, value: u8) {
    const SWITCH_BYTE: u32 = 0x011d_cfb2;
    e.mem.set_u8(SWITCH_BYTE, value);
}

// Typed from 00788aa0
pub fn loadingmenu_read_switch_byte(e: &mut Engine) -> u8 {
    const SWITCH_BYTE: u32 = 0x011d_cfb2;
    e.mem.u8(SWITCH_BYTE)
}

// Typed from 00788f20
pub fn loadingmenu_return_constant(_e: &mut Engine) -> u32 {
    const LOADING_MENU_CLASS: u32 = 0x3ef;
    LOADING_MENU_CLASS
}

// Typed from 0078a930
pub fn loadingmenu_read_list_locked(e: &mut Engine) -> bool {
    const LIST_LOCKED: u32 = 0x011c_abb8;
    e.mem.u8(LIST_LOCKED) != 0
}

// Typed from 00791740
pub fn lovetestermenu_return_constant(_e: &mut Engine) -> u32 {
    const MENU_ID: u32 = 0x432;
    MENU_ID
}

// Typed from 00792780
pub fn lovetestermenu_write_u8_at_30(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x30;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007a8aa0
pub fn message_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x3e9;
    RESULT
}

// Typed from 007a8de0
pub fn messagemenu_return_constant(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 0x3e9;
    RESULT
}

// Typed from 007aa6a0
pub fn messagemenu_write_state_flag(e: &mut Engine, value: u8) {
    const STATE_FLAG: u32 = 0x0120_2d54;
    e.mem.set_u8(STATE_FLAG, value);
}

// Typed from 007ac4f0
pub fn race_sex_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const RACE_SEX_MENU_CLASS: u32 = 0x40c;
    RACE_SEX_MENU_CLASS
}

// Typed from 007ac9c0
pub fn get_class_return_constant(_e: &mut Engine) -> u32 {
    const RACE_SEX_MENU_CLASS: u32 = 0x40c;
    RACE_SEX_MENU_CLASS
}

// Typed from 007adcc0
pub fn racesexmenu_write_u8_at_75d(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x75d;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007b2550
pub fn racesexmenu_write_u8_at_e4(e: &mut Engine, this: u32, value: u8) {
    const FIELD: u32 = 0xe4;
    e.mem.set_u8(this.wrapping_add(FIELD), value);
}

// Typed from 007b3720
pub fn racesexmenu_write_u32_at_1d8(e: &mut Engine, this: u32, value: u32) {
    const FIELD: u32 = 0x1d8;
    e.mem.set_u32(this.wrapping_add(FIELD), value);
}

// Typed from 007b8f10
pub fn read_u32_at_630(e: &mut Engine, this: Ptr) -> u32 {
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
pub fn slotmachinemenu_return_constant(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 0x438;
    RESULT
}

// Typed from 007c6110
pub fn specialbookmenu_return_constant(_e: &mut Engine) -> u32 {
    const SPECIAL_BOOK_MENU_CLASS: u32 = 0x424;
    SPECIAL_BOOK_MENU_CLASS
}

// Typed from 007cb4d0
pub fn start_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const START_MENU_CLASS: u32 = 0x3f5;
    START_MENU_CLASS
}

// Typed from 007cc6d0
pub fn startmenu_return_constant(_e: &mut Engine) -> u32 {
    const HELP_MENU_CLASS: u32 = 0x423;
    HELP_MENU_CLASS
}

// Typed from 007ce690
pub fn start_menu_option_write_vtable_option(e: &mut Engine, this: Ptr) {
    const VTABLE_OPTION: u32 = 0x0107_6ee0;
    e.mem.set_u32(this.addr(), VTABLE_OPTION);
}

// Typed from 007cfd00
pub fn startmenu_read_u8_at_49(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x49;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 007d0b90
pub fn startmenu_write_u8_at_2(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 2;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 007d0bb0
pub fn startmenu_write_u8_at_87(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x87;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 007d0bd0
pub fn startmenu_write_u8_at_88(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x88;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007d1240
pub fn startmenu_write_u32_at_7b8(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x7b8;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007d1320
pub fn startmenu_write_u32_at_7c0(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x7c0;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007d1340
pub fn startmenu_read_u32_at_7c0(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x7c0;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 007d3170
pub fn startmenu_read_u8_at_85(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x85;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 007d5f10
pub fn startmenu_read_u32(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr()) != 0
}

// Typed from 007d5f30
pub fn startmenu_read_u32_at_4(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD)) != 0
}

// Typed from 007d6100
pub fn startmenu_read_u32_at_18f4(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x18f4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 007e1970
pub fn surgerymenu_return_constant(_e: &mut Engine) -> u32 {
    const SURGERY_MENU_CLASS: u32 = 0x41e;
    SURGERY_MENU_CLASS
}

// Typed from 007e6580
pub fn write_u8_at_22(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x22;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007e68a0
pub fn trait_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const TRAIT_MENU_CLASS: u32 = 0x43c;
    TRAIT_MENU_CLASS
}

// Typed from 007e6dc0
pub fn traitmenu_return_constant(_e: &mut Engine) -> u32 {
    const TRAIT_MENU_CLASS: u32 = 0x43c;
    TRAIT_MENU_CLASS
}

// Typed from 007e7ac0
pub fn trait_select_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    const TRAIT_SELECT_MENU_CLASS: u32 = 0x434;
    TRAIT_SELECT_MENU_CLASS
}

// Typed from 007e7d90
pub fn traitselectmenu_return_constant(_e: &mut Engine) -> u32 {
    const TRAIT_SELECT_MENU_CLASS: u32 = 0x434;
    TRAIT_SELECT_MENU_CLASS
}

// Typed from 007e8e60
pub fn tutorialmenu_return_false(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) -> bool {
    false
}

// Typed from 007eb8c0
pub fn vatsmenu_return_constant(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 0x420;
    RESULT
}

// Typed from 007f4810
pub fn vatsmenu_read_u8_at_2b4(e: &mut Engine, this: u32) -> u8 {
    const FIELD: u32 = 0x2b4;
    e.mem.u8(this.wrapping_add(FIELD))
}

// Typed from 007f5190
pub fn vatsmenu_test_bit_11_at_12c(e: &mut Engine, this: u32) -> bool {
    const FIELD: u32 = 0x12c;
    const MASK: u32 = 0x800;
    e.mem.u32(this.wrapping_add(FIELD)) & MASK != 0
}

// Typed from 007f7c90
pub fn write_u8_at_2a(e: &mut Engine, this: Ptr, value: u8) {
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
        entry!(0x0070_a900, interfacemanager_write_u8_at_32(Ptr, u8)),
        entry!(0x0070_b670, tile_image_get_type(Ptr) -> u32),
        entry!(0x0070_b680, tile_image_get_type_name(Ptr) -> u32),
        entry!(0x0070_ec50, interfacemanager_read_u8_at_162(Ptr) -> u8),
        entry!(0x0070_edc0, interfacemanager_read_u8_at_d54(Ptr) -> u8),
        entry!(0x0071_3d70, interfacemanager_return_constant() -> u32),
        entry!(0x0071_3ee0, interfacemanager_write_u8_at_34(Ptr)),
        entry!(0x0071_6440, interfacemanager_read_timer_rate() -> f32),
        entry!(0x0071_7890, interfacemanager_read_integer() -> i32),
        entry!(0x0071_9b00, interfacemanager_test_bit_2_at_66d(Ptr) -> bool),
        entry!(0x0072_6f00, recipe_menu_get_class(Ptr) -> u32),
        entry!(0x0072_6f10, recipemenu_return_constant_1() -> u32),
        entry!(0x0072_73e0, recipemenu_return_constant_2() -> u32),
        entry!(0x0072_ba80, recipemenu_empty_callback(Ptr, u32, u32)),
        entry!(0x0073_acf0, book_menu_get_class(Ptr) -> u32),
        entry!(0x0073_b460, bookmenu_test_bit_1_at_c0(u32) -> bool),
        entry!(0x0075_3760, chargenmenu_return_constant() -> u32),
        entry!(0x0075_7a10, computers_menu_get_class(Ptr) -> u32),
        entry!(0x0075_7e20, computersmenu_return_constant() -> u32),
        entry!(0x0075_7e80, computersmenu_test_bit_2_at_a5(Ptr) -> bool),
        entry!(0x0075_8390, computersmenu_test_bit_1_at_74(Ptr) -> bool),
        entry!(0x0075_8a60, computersmenu_test_bit_2_at_74(Ptr) -> bool),
        entry!(0x0075_9450, computersmenu_read_f32_at_2c(Ptr) -> f32),
        entry!(0x0075_9540, computersmenu_test_bit_3_at_a5(Ptr) -> bool),
        entry!(0x0075_9d80, computersmenu_read_u8_at_29(Ptr) -> u8),
        entry!(0x0075_b200, container_menu_get_class(Ptr) -> u32),
        entry!(0x0075_b700, containermenu_return_constant() -> u32),
        entry!(0x0075_cc70, containermenu_member_address_at_df4(Ptr) -> u32),
        entry!(0x0075_f1c0, credits_menu_get_class(Ptr) -> u32),
        entry!(0x0075_f5f0, creditsmenu_return_constant() -> u32),
        entry!(0x0076_1460, creditsmenu_write_global_u8(u8)),
        entry!(0x0076_18f0, dialog_menu_get_class(Ptr) -> u32),
        entry!(0x0076_20e0, dialogmenu_return_constant() -> u32),
        entry!(0x0076_2130, dialogmenu_write_u8_at_e2(Ptr, u8)),
        entry!(0x0076_5870, hacking_menu_get_class(Ptr) -> u32),
        entry!(0x0076_6a40, hackingmenu_return_constant() -> u32),
        entry!(0x0076_bdc0, hud_main_menu_get_class(Ptr) -> u32),
        entry!(0x0077_00d0, hudmainmenu_write_u8_at_91(Ptr, u8)),
        entry!(0x0077_21a0, hudmainmenu_read_u32_at_e34(Ptr) -> Ptr),
        entry!(0x0077_35b0, hudmainmenu_read_u8_at_5f8(Ptr) -> u8),
        entry!(0x0077_8950, hudmainmenu_read_u32_at_188(Ptr) -> u32),
        entry!(0x0077_8970, hudmainmenu_read_u32_at_18c(Ptr) -> u32),
        entry!(0x0077_fb40, inventory_menu_get_class(Ptr) -> u32),
        entry!(0x0077_ff80, inventorymenu_return_constant() -> u32),
        entry!(0x0078_0be0, inventorymenu_write_u8_at_13(Ptr, u8)),
        entry!(0x0078_4b80, level_up_menu_get_class(Ptr) -> u32),
        entry!(0x0078_5180, levelupmenu_return_constant() -> u32),
        entry!(0x0078_8730, loading_menu_get_class(Ptr) -> u32),
        entry!(0x0078_8a90, loadingmenu_write_switch_byte(u8)),
        entry!(0x0078_8aa0, loadingmenu_read_switch_byte() -> u8),
        entry!(0x0078_8f20, loadingmenu_return_constant() -> u32),
        entry!(0x0078_a930, loadingmenu_read_list_locked() -> bool),
        entry!(0x0079_1740, lovetestermenu_return_constant() -> u32),
        entry!(0x0079_2780, lovetestermenu_write_u8_at_30(Ptr, u8)),
        entry!(0x007a_8aa0, message_menu_get_class(Ptr) -> u32),
        entry!(0x007a_8de0, messagemenu_return_constant() -> u32),
        entry!(0x007a_a6a0, messagemenu_write_state_flag(u8)),
        entry!(0x007a_c4f0, race_sex_menu_get_class(Ptr) -> u32),
        entry!(0x007a_c9c0, get_class_return_constant() -> u32),
        entry!(0x007a_dcc0, racesexmenu_write_u8_at_75d(Ptr, u8)),
        entry!(0x007b_2550, racesexmenu_write_u8_at_e4(u32, u8)),
        entry!(0x007b_3720, racesexmenu_write_u32_at_1d8(u32, u32)),
        entry!(0x007b_8f10, read_u32_at_630(Ptr) -> u32),
        entry!(0x007b_fbc0, sleep_wait_menu_get_class(Ptr) -> u32),
        entry!(0x007c_0800, slot_machine_menu_get_class(Ptr) -> u32),
        entry!(0x007c_1440, slotmachinemenu_return_constant() -> u32),
        entry!(0x007c_6110, specialbookmenu_return_constant() -> u32),
        entry!(0x007c_b4d0, start_menu_get_class(Ptr) -> u32),
        entry!(0x007c_c6d0, startmenu_return_constant() -> u32),
        entry!(0x007c_e690, start_menu_option_write_vtable_option(Ptr)),
        entry!(0x007c_fd00, startmenu_read_u8_at_49(Ptr) -> u8),
        entry!(0x007d_0b90, startmenu_write_u8_at_2(Ptr)),
        entry!(0x007d_0bb0, startmenu_write_u8_at_87(Ptr)),
        entry!(0x007d_0bd0, startmenu_write_u8_at_88(Ptr, u8)),
        entry!(0x007d_1240, startmenu_write_u32_at_7b8(Ptr, u32)),
        entry!(0x007d_1320, startmenu_write_u32_at_7c0(Ptr, u32)),
        entry!(0x007d_1340, startmenu_read_u32_at_7c0(Ptr) -> u32),
        entry!(0x007d_3170, startmenu_read_u8_at_85(Ptr) -> u8),
        entry!(0x007d_5f10, startmenu_read_u32(Ptr) -> bool),
        entry!(0x007d_5f30, startmenu_read_u32_at_4(Ptr) -> bool),
        entry!(0x007d_6100, startmenu_read_u32_at_18f4(Ptr) -> u32),
        entry!(0x007e_1970, surgerymenu_return_constant() -> u32),
        entry!(0x007e_6580, write_u8_at_22(Ptr, u8)),
        entry!(0x007e_68a0, trait_menu_get_class(Ptr) -> u32),
        entry!(0x007e_6dc0, traitmenu_return_constant() -> u32),
        entry!(0x007e_7ac0, trait_select_menu_get_class(Ptr) -> u32),
        entry!(0x007e_7d90, traitselectmenu_return_constant() -> u32),
        entry!(0x007e_8e60, tutorialmenu_return_false(Ptr, u32, u32) -> bool),
        entry!(0x007e_b8c0, vatsmenu_return_constant() -> u32),
        entry!(0x007f_4810, vatsmenu_read_u8_at_2b4(u32) -> u8),
        entry!(0x007f_5190, vatsmenu_test_bit_11_at_12c(u32) -> bool),
        entry!(0x007f_7c90, write_u8_at_2a(Ptr, u8)),
        entry!(0x007f_df30, controls_get_instance() -> u32),
    ]
}
