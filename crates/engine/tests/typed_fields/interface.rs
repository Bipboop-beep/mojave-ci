use super::{check_global, check_object, check_values};
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::interface::{fields, INTERFACE};

#[test]
fn object_from_0070a900() {
    check_object(
        Diff::new(entry!(0x0070_a900, fields::write_u8_0070a900(Ptr, u8))).family(&INTERFACE),
        2,
        0,
        0x32,
        false,
    );
    check_object(
        Diff::new(entry!(0x0070_ec50, fields::read_u8_0070ec50(Ptr) -> u8)).family(&INTERFACE),
        1,
        0,
        0x162,
        false,
    );
    check_object(
        Diff::new(entry!(0x0070_edc0, fields::read_u8_0070edc0(Ptr) -> u8)).family(&INTERFACE),
        1,
        0,
        0xd54,
        false,
    );
    check_object(
        Diff::new(entry!(0x0071_3ee0, fields::write_u8_00713ee0(Ptr))).family(&INTERFACE),
        1,
        0,
        0x34,
        false,
    );
    check_object(
        Diff::new(entry!(0x0071_9b00, fields::read_u8_00719b00(Ptr) -> bool)).family(&INTERFACE),
        1,
        0,
        0x66d,
        false,
    );
    check_object(
        Diff::new(entry!(0x0073_b460, fields::read_u8_0073b460(u32) -> bool)).family(&INTERFACE),
        1,
        0,
        0xc0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0075_7e80, fields::read_u8_00757e80(Ptr) -> bool)).family(&INTERFACE),
        1,
        0,
        0xa5,
        false,
    );
    check_object(
        Diff::new(entry!(0x0075_8390, fields::read_u8_00758390(Ptr) -> bool)).family(&INTERFACE),
        1,
        0,
        0x74,
        false,
    );
    check_object(
        Diff::new(entry!(0x0075_8a60, fields::read_u8_00758a60(Ptr) -> bool)).family(&INTERFACE),
        1,
        0,
        0x74,
        false,
    );
    check_object(
        Diff::new(entry!(0x0075_9450, fields::read_f32_00759450(Ptr) -> f32)).family(&INTERFACE),
        1,
        0,
        0x2c,
        true,
    );
    check_object(
        Diff::new(entry!(0x0075_9540, fields::read_u8_00759540(Ptr) -> bool)).family(&INTERFACE),
        1,
        0,
        0xa5,
        false,
    );
    check_object(
        Diff::new(entry!(0x0075_9d80, fields::read_u8_00759d80(Ptr) -> u8)).family(&INTERFACE),
        1,
        0,
        0x29,
        false,
    );
    check_object(
        Diff::new(entry!(0x0076_2130, fields::write_u8_00762130(Ptr, u8))).family(&INTERFACE),
        2,
        0,
        0xe2,
        false,
    );
    check_object(
        Diff::new(entry!(0x0077_00d0, fields::write_u8_007700d0(Ptr, u8))).family(&INTERFACE),
        2,
        0,
        0x91,
        false,
    );
    check_object(
        Diff::new(entry!(0x0077_21a0, fields::read_u32_007721a0(Ptr) -> Ptr)).family(&INTERFACE),
        1,
        0,
        0xe34,
        false,
    );
    check_object(
        Diff::new(entry!(0x0077_35b0, fields::read_u8_007735b0(Ptr) -> u8)).family(&INTERFACE),
        1,
        0,
        0x5f8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0077_8950, fields::read_u32_00778950(Ptr) -> u32)).family(&INTERFACE),
        1,
        0,
        0x188,
        false,
    );
    check_object(
        Diff::new(entry!(0x0077_8970, fields::read_u32_00778970(Ptr) -> u32)).family(&INTERFACE),
        1,
        0,
        0x18c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0078_0be0, fields::write_u8_00780be0(Ptr, u8))).family(&INTERFACE),
        2,
        0,
        0x13,
        false,
    );
    check_object(
        Diff::new(entry!(0x0079_2780, fields::write_u8_00792780(Ptr, u8))).family(&INTERFACE),
        2,
        0,
        0x30,
        false,
    );
    check_object(
        Diff::new(entry!(0x007a_dcc0, fields::write_u8_007adcc0(Ptr, u8))).family(&INTERFACE),
        2,
        0,
        0x75d,
        false,
    );
    check_object(
        Diff::new(entry!(0x007b_2550, fields::write_u8_007b2550(u32, u8))).family(&INTERFACE),
        2,
        0,
        0xe4,
        false,
    );
    check_object(
        Diff::new(entry!(0x007b_3720, fields::write_u32_007b3720(u32, u32))).family(&INTERFACE),
        2,
        0,
        0x1d8,
        false,
    );
    check_object(
        Diff::new(entry!(0x007b_8f10, fields::read_u32_007b8f10(Ptr) -> u32)).family(&INTERFACE),
        1,
        0,
        0x630,
        false,
    );
}

#[test]
fn object_from_007ce690() {
    check_object(
        Diff::new(entry!(0x007c_e690, fields::write_u32_007ce690(Ptr))).family(&INTERFACE),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x007c_fd00, fields::read_u8_007cfd00(Ptr) -> u8)).family(&INTERFACE),
        1,
        0,
        0x49,
        false,
    );
    check_object(
        Diff::new(entry!(0x007d_0b90, fields::write_u8_007d0b90(Ptr))).family(&INTERFACE),
        1,
        0,
        2,
        false,
    );
    check_object(
        Diff::new(entry!(0x007d_0bb0, fields::write_u8_007d0bb0(Ptr))).family(&INTERFACE),
        1,
        0,
        0x87,
        false,
    );
    check_object(
        Diff::new(entry!(0x007d_0bd0, fields::write_u8_007d0bd0(Ptr, u8))).family(&INTERFACE),
        2,
        0,
        0x88,
        false,
    );
    check_object(
        Diff::new(entry!(0x007d_1240, fields::write_u32_007d1240(Ptr, u32))).family(&INTERFACE),
        2,
        0,
        0x7b8,
        false,
    );
    check_object(
        Diff::new(entry!(0x007d_1320, fields::write_u32_007d1320(Ptr, u32))).family(&INTERFACE),
        2,
        0,
        0x7c0,
        false,
    );
    check_object(
        Diff::new(entry!(0x007d_1340, fields::read_u32_007d1340(Ptr) -> u32)).family(&INTERFACE),
        1,
        0,
        0x7c0,
        false,
    );
    check_object(
        Diff::new(entry!(0x007d_3170, fields::read_u8_007d3170(Ptr) -> u8)).family(&INTERFACE),
        1,
        0,
        0x85,
        false,
    );
    check_object(
        Diff::new(entry!(0x007d_5f10, fields::read_u32_007d5f10(Ptr) -> bool)).family(&INTERFACE),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x007d_5f30, fields::read_u32_007d5f30(Ptr) -> bool)).family(&INTERFACE),
        1,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(entry!(0x007d_6100, fields::read_u32_007d6100(Ptr) -> u32)).family(&INTERFACE),
        1,
        0,
        0x18f4,
        false,
    );
    check_object(
        Diff::new(entry!(0x007e_6580, fields::write_u8_007e6580(Ptr, u8))).family(&INTERFACE),
        2,
        0,
        0x22,
        false,
    );
    check_object(
        Diff::new(entry!(0x007f_4810, fields::read_u8_007f4810(u32) -> u8)).family(&INTERFACE),
        1,
        0,
        0x2b4,
        false,
    );
    check_object(
        Diff::new(entry!(0x007f_5190, fields::read_u32_007f5190(u32) -> bool)).family(&INTERFACE),
        1,
        0,
        0x12c,
        false,
    );
    check_object(
        Diff::new(entry!(0x007f_7c90, fields::write_u8_007f7c90(Ptr, u8))).family(&INTERFACE),
        2,
        0,
        0x2a,
        false,
    );
}

#[test]
fn values_from_0070b670() {
    check_values(
        Diff::new(entry!(0x0070_b670, fields::tile_image_get_type(Ptr) -> u32)).family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0070_b680, fields::tile_image_get_type_name(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0071_3d70, fields::constant_00713d70() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0072_6f00, fields::recipe_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0072_6f10, fields::constant_00726f10() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0072_73e0, fields::constant_007273e0() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0072_ba80, fields::ignore_0072ba80(Ptr, u32, u32))).family(&INTERFACE),
        3,
        false,
    );
    check_values(
        Diff::new(entry!(0x0073_acf0, fields::book_menu_get_class(Ptr) -> u32)).family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0075_3760, fields::constant_00753760() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0075_7a10, fields::computers_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0075_7e20, fields::constant_00757e20() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0075_b200, fields::container_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0075_b700, fields::constant_0075b700() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0075_cc70, fields::member_address_0075cc70(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0075_f1c0, fields::credits_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0075_f5f0, fields::constant_0075f5f0() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0076_18f0, fields::dialog_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0076_20e0, fields::constant_007620e0() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0076_5870, fields::hacking_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0076_6a40, fields::constant_00766a40() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0076_bdc0, fields::hud_main_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0077_fb40, fields::inventory_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0077_ff80, fields::constant_0077ff80() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0078_4b80, fields::level_up_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
}

#[test]
fn values_from_00785180() {
    check_values(
        Diff::new(entry!(0x0078_5180, fields::constant_00785180() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0078_8730, fields::loading_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0078_8f20, fields::constant_00788f20() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0079_1740, fields::constant_00791740() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x007a_8aa0, fields::message_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x007a_8de0, fields::constant_007a8de0() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x007a_c4f0, fields::race_sex_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x007a_c9c0, fields::constant_007ac9c0() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x007b_fbc0, fields::sleep_wait_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x007c_0800, fields::slot_machine_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x007c_1440, fields::constant_007c1440() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x007c_6110, fields::constant_007c6110() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x007c_b4d0, fields::start_menu_get_class(Ptr) -> u32)).family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x007c_c6d0, fields::constant_007cc6d0() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x007e_1970, fields::constant_007e1970() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x007e_68a0, fields::trait_menu_get_class(Ptr) -> u32)).family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x007e_6dc0, fields::constant_007e6dc0() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x007e_7ac0, fields::trait_select_menu_get_class(Ptr) -> u32))
            .family(&INTERFACE),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x007e_7d90, fields::constant_007e7d90() -> u32)).family(&INTERFACE),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x007e_8e60, fields::constant_007e8e60(Ptr, u32, u32) -> bool))
            .family(&INTERFACE),
        3,
        false,
    );
    check_values(
        Diff::new(entry!(0x007e_b8c0, fields::constant_007eb8c0() -> u32)).family(&INTERFACE),
        0,
        false,
    );
}

#[test]
fn global_from_00716440() {
    check_global(
        Diff::new(entry!(0x0071_6440, fields::read_f32_00716440() -> f32)).family(&INTERFACE),
        0,
        0x011a_c3a0,
        true,
    );
    check_global(
        Diff::new(entry!(0x0071_7890, fields::read_i32_00717890() -> i32)).family(&INTERFACE),
        0,
        0x011a_0190,
        false,
    );
    check_global(
        Diff::new(entry!(0x0076_1460, fields::write_u8_00761460(u8))).family(&INTERFACE),
        1,
        0x011d_cfa5,
        false,
    );
    check_global(
        Diff::new(entry!(0x0078_8a90, fields::write_u8_00788a90(u8))).family(&INTERFACE),
        1,
        0x011d_cfb2,
        false,
    );
    check_global(
        Diff::new(entry!(0x0078_8aa0, fields::read_u8_00788aa0() -> u8)).family(&INTERFACE),
        0,
        0x011d_cfb2,
        false,
    );
    check_global(
        Diff::new(entry!(0x0078_a930, fields::read_u8_0078a930() -> bool)).family(&INTERFACE),
        0,
        0x011c_abb8,
        false,
    );
    check_global(
        Diff::new(entry!(0x007a_a6a0, fields::write_u8_007aa6a0(u8))).family(&INTERFACE),
        1,
        0x0120_2d54,
        false,
    );
    check_global(
        Diff::new(entry!(0x007f_df30, fields::controls_get_instance() -> u32)).family(&INTERFACE),
        0,
        0x011f_35cc,
        false,
    );
}
