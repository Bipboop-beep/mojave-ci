use super::FieldDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::interface::{fields, INTERFACE};

#[test]
fn object_from_0070a900() {
    Diff::new(entry!(
        0x0070_a900,
        fields::interfacemanager_write_u8_at_32(Ptr, u8)
    ))
    .family(&INTERFACE)
    .with_object(2, 0, 0x32, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0070_ec50, fields::interfacemanager_read_u8_at_162(Ptr) -> u8))
        .family(&INTERFACE)
        .with_object(1, 0, 0x162, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_edc0, fields::interfacemanager_read_u8_at_d54(Ptr) -> u8))
        .family(&INTERFACE)
        .with_object(1, 0, 0xd54, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0071_3ee0,
        fields::interfacemanager_write_u8_at_34(Ptr)
    ))
    .family(&INTERFACE)
    .with_object(1, 0, 0x34, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0071_9b00, fields::interfacemanager_test_bit_2_at_66d(Ptr) -> bool))
        .family(&INTERFACE)
        .with_object(1, 0, 0x66d, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0073_b460, fields::bookmenu_test_bit_1_at_c0(u32) -> bool))
        .family(&INTERFACE)
        .with_object(1, 0, 0xc0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_7e80, fields::computersmenu_test_bit_2_at_a5(Ptr) -> bool))
        .family(&INTERFACE)
        .with_object(1, 0, 0xa5, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_8390, fields::computersmenu_test_bit_1_at_74(Ptr) -> bool))
        .family(&INTERFACE)
        .with_object(1, 0, 0x74, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_8a60, fields::computersmenu_test_bit_2_at_74(Ptr) -> bool))
        .family(&INTERFACE)
        .with_object(1, 0, 0x74, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_9450, fields::computersmenu_read_f32_at_2c(Ptr) -> f32))
        .family(&INTERFACE)
        .with_object(1, 0, 0x2c, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_9540, fields::computersmenu_test_bit_3_at_a5(Ptr) -> bool))
        .family(&INTERFACE)
        .with_object(1, 0, 0xa5, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_9d80, fields::computersmenu_read_u8_at_29(Ptr) -> u8))
        .family(&INTERFACE)
        .with_object(1, 0, 0x29, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0076_2130,
        fields::dialogmenu_write_u8_at_e2(Ptr, u8)
    ))
    .family(&INTERFACE)
    .with_object(2, 0, 0xe2, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0077_00d0,
        fields::hudmainmenu_write_u8_at_91(Ptr, u8)
    ))
    .family(&INTERFACE)
    .with_object(2, 0, 0x91, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0077_21a0, fields::hudmainmenu_read_u32_at_e34(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_object(1, 0, 0xe34, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_35b0, fields::hudmainmenu_read_u8_at_5f8(Ptr) -> u8))
        .family(&INTERFACE)
        .with_object(1, 0, 0x5f8, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_8950, fields::hudmainmenu_read_u32_at_188(Ptr) -> u32))
        .family(&INTERFACE)
        .with_object(1, 0, 0x188, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_8970, fields::hudmainmenu_read_u32_at_18c(Ptr) -> u32))
        .family(&INTERFACE)
        .with_object(1, 0, 0x18c, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0078_0be0,
        fields::inventorymenu_write_u8_at_13(Ptr, u8)
    ))
    .family(&INTERFACE)
    .with_object(2, 0, 0x13, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0079_2780,
        fields::lovetestermenu_write_u8_at_30(Ptr, u8)
    ))
    .family(&INTERFACE)
    .with_object(2, 0, 0x30, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007a_dcc0,
        fields::racesexmenu_write_u8_at_75d(Ptr, u8)
    ))
    .family(&INTERFACE)
    .with_object(2, 0, 0x75d, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007b_2550,
        fields::racesexmenu_write_u8_at_e4(u32, u8)
    ))
    .family(&INTERFACE)
    .with_object(2, 0, 0xe4, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007b_3720,
        fields::racesexmenu_write_u32_at_1d8(u32, u32)
    ))
    .family(&INTERFACE)
    .with_object(2, 0, 0x1d8, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x007b_8f10, fields::read_u32_at_630(Ptr) -> u32))
        .family(&INTERFACE)
        .with_object(1, 0, 0x630, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_007ce690() {
    Diff::new(entry!(
        0x007c_e690,
        fields::start_menu_option_write_vtable_option(Ptr)
    ))
    .family(&INTERFACE)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x007c_fd00, fields::startmenu_read_u8_at_49(Ptr) -> u8))
        .family(&INTERFACE)
        .with_object(1, 0, 0x49, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_0b90, fields::startmenu_write_u8_at_2(Ptr)))
        .family(&INTERFACE)
        .with_object(1, 0, 2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_0bb0, fields::startmenu_write_u8_at_87(Ptr)))
        .family(&INTERFACE)
        .with_object(1, 0, 0x87, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_0bd0,
        fields::startmenu_write_u8_at_88(Ptr, u8)
    ))
    .family(&INTERFACE)
    .with_object(2, 0, 0x88, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_1240,
        fields::startmenu_write_u32_at_7b8(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_object(2, 0, 0x7b8, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_1320,
        fields::startmenu_write_u32_at_7c0(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_object(2, 0, 0x7c0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_1340, fields::startmenu_read_u32_at_7c0(Ptr) -> u32))
        .family(&INTERFACE)
        .with_object(1, 0, 0x7c0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_3170, fields::startmenu_read_u8_at_85(Ptr) -> u8))
        .family(&INTERFACE)
        .with_object(1, 0, 0x85, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_5f10, fields::startmenu_read_u32(Ptr) -> bool))
        .family(&INTERFACE)
        .with_object(1, 0, 0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_5f30, fields::startmenu_read_u32_at_4(Ptr) -> bool))
        .family(&INTERFACE)
        .with_object(1, 0, 4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_6100, fields::startmenu_read_u32_at_18f4(Ptr) -> u32))
        .family(&INTERFACE)
        .with_object(1, 0, 0x18f4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_6580, fields::write_u8_at_22(Ptr, u8)))
        .family(&INTERFACE)
        .with_object(2, 0, 0x22, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_4810, fields::vatsmenu_read_u8_at_2b4(u32) -> u8))
        .family(&INTERFACE)
        .with_object(1, 0, 0x2b4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_5190, fields::vatsmenu_test_bit_11_at_12c(u32) -> bool))
        .family(&INTERFACE)
        .with_object(1, 0, 0x12c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_7c90, fields::write_u8_at_2a(Ptr, u8)))
        .family(&INTERFACE)
        .with_object(2, 0, 0x2a, false)
        .run()
        .assert_same();
}

#[test]
fn values_from_0070b670() {
    Diff::new(entry!(0x0070_b670, fields::tile_image_get_type(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0070_b680, fields::tile_image_get_type_name(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_3d70, fields::interfacemanager_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0072_6f00, fields::recipe_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0072_6f10, fields::recipemenu_return_constant_1() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0072_73e0, fields::recipemenu_return_constant_2() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0072_ba80,
        fields::recipemenu_empty_callback(Ptr, u32, u32)
    ))
    .family(&INTERFACE)
    .with_values(3, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0073_acf0, fields::book_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_3760, fields::chargenmenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_7a10, fields::computers_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_7e20, fields::computersmenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_b200, fields::container_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_b700, fields::containermenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_cc70, fields::containermenu_member_address_at_df4(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_f1c0, fields::credits_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_f5f0, fields::creditsmenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_18f0, fields::dialog_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_20e0, fields::dialogmenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_5870, fields::hacking_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_6a40, fields::hackingmenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_bdc0, fields::hud_main_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_fb40, fields::inventory_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0077_ff80, fields::inventorymenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_4b80, fields::level_up_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
}

#[test]
fn values_from_00785180() {
    Diff::new(entry!(0x0078_5180, fields::levelupmenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_8730, fields::loading_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_8f20, fields::loadingmenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0079_1740, fields::lovetestermenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_8aa0, fields::message_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_8de0, fields::messagemenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_c4f0, fields::race_sex_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_c9c0, fields::get_class_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007b_fbc0, fields::sleep_wait_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_0800, fields::slot_machine_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_1440, fields::slotmachinemenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_6110, fields::specialbookmenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_b4d0, fields::start_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_c6d0, fields::startmenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_1970, fields::surgerymenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_68a0, fields::trait_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_6dc0, fields::traitmenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_7ac0, fields::trait_select_menu_get_class(Ptr) -> u32))
        .family(&INTERFACE)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_7d90, fields::traitselectmenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_8e60, fields::tutorialmenu_return_false(Ptr, u32, u32) -> bool))
        .family(&INTERFACE)
        .with_values(3, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_b8c0, fields::vatsmenu_return_constant() -> u32))
        .family(&INTERFACE)
        .with_values(0, false)
        .run()
        .assert_same();
}

#[test]
fn global_from_00716440() {
    Diff::new(entry!(0x0071_6440, fields::interfacemanager_read_timer_rate() -> f32))
        .family(&INTERFACE)
        .with_global(0, 0x011a_c3a0, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_7890, fields::interfacemanager_read_integer() -> i32))
        .family(&INTERFACE)
        .with_global(0, 0x011a_0190, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_1460, fields::creditsmenu_write_global_u8(u8)))
        .family(&INTERFACE)
        .with_global(1, 0x011d_cfa5, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0078_8a90,
        fields::loadingmenu_write_switch_byte(u8)
    ))
    .family(&INTERFACE)
    .with_global(1, 0x011d_cfb2, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_8aa0, fields::loadingmenu_read_switch_byte() -> u8))
        .family(&INTERFACE)
        .with_global(0, 0x011d_cfb2, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_a930, fields::loadingmenu_read_list_locked() -> bool))
        .family(&INTERFACE)
        .with_global(0, 0x011c_abb8, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007a_a6a0,
        fields::messagemenu_write_state_flag(u8)
    ))
    .family(&INTERFACE)
    .with_global(1, 0x0120_2d54, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_df30, fields::controls_get_instance() -> u32))
        .family(&INTERFACE)
        .with_global(0, 0x011f_35cc, false)
        .run()
        .assert_same();
}
