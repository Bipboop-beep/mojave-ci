use super::*;
use engine_typed::interface::{lifecycle, INTERFACE};

#[test]
fn callbacks_from_0070a8e0() {
    Diff::new(entry!(0x0070_a8e0, lifecycle::interfacemanager_construct(Ptr) -> Ptr))
        .with_method(&[Word], &[], &[0x0070_6b90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_4930, lifecycle::interfacemanager_release(Ptr) -> u32))
        .family(&INTERFACE)
        .with_method(&[Object(0xc)], &[], &[0x0040_b460, 0x00fd_f1b4], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0071_66f0,
        lifecycle::interfacemanager_update_fade_clock_read(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_method(&[Object(0x15c), Word], &[], &[0x0082_5c00], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_6a10,
        lifecycle::interfacemanager_destruct(Ptr)
    ))
    .family(&INTERFACE)
    .with_method(&[Object(0xc)], &[], &[0x0040_37d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_6a70,
        lifecycle::interfacemanager_invoke_string_set(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_method(&[Object(0xc), Word], &[], &[0x0043_8390], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0071_8d90, lifecycle::interfacemanager_query(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_method(&[Word], &[], &[0x0076_b630], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0071_9230,
        lifecycle::interfacemanager_destruct_2(Ptr)
    ))
    .family(&INTERFACE)
    .with_method(&[Object(8)], &[], &[0x0040_37d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0072_78c0, lifecycle::recipemenu_query_string_text(u32, u32) -> i32))
        .family(&INTERFACE)
        .with_values(
            &[Object(WORD), Object(WORD)],
            &[],
            &[0x0040_8da0, 0x0046_9880],
            false,
            ADDRESSES,
        )
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0072_9970,
        lifecycle::recipemenu_invoke_qsort(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_method(&[Object(0xc), Word], &[], &[0x00ec_6f20], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0073_ad30, lifecycle::bookmenu_destruct(Ptr)))
        .family(&INTERFACE)
        .with_method(&[Object(4)], &[], &[0x00a1_c520], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0075_93e0,
        lifecycle::font_text_data_destructor(Ptr)
    ))
    .family(&INTERFACE)
    .with_method(
        &[Object(0x24)],
        &[],
        &[0x0047_0470, 0x0046_ffb0, 0x0040_37d0],
        false,
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_9760, lifecycle::animating_text_manager_construct(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_method(&[Word], &[], &[0x0048_f200], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_d130, lifecycle::containermenu_query_tile_get_string(u32, u32) -> i32))
        .family(&INTERFACE)
        .with_method(
            &[Object(4), Object(4)],
            &[],
            &[0x00a0_11f0, 0x0046_9880],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0075_f8c0, lifecycle::creditsmenu_query_entry_load_data(Ptr) -> u32))
        .family(&INTERFACE)
        .with_method(&[Object(0x10)], &[], &[0x0084_6900], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0076_14a0,
        lifecycle::bs_simple_array_destruct(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x0076_15d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0076_6a10,
        lifecycle::animating_text_update_max_of_two(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_method(&[Object(0x14), Word], &[], &[0x0040_3940], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0076_8920,
        lifecycle::hackingmenu_grid_row(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_method(&[Object(8), Word], &[], &[0x0040_1030, 0x0040_1000], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0077_1520,
        lifecycle::hudmainmenu_invoke_in_order(Ptr)
    ))
    .family(&INTERFACE)
    .with_method(&[Word], &[], &[0x0045_7fe0, 0x00aa_4ee0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_8330, lifecycle::levelupmenu_query_allocate(Ptr, u32) -> u32))
        .family(&INTERFACE)
        .with_method(&[Word, Word], &[], &[0x0040_1000], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_d420, lifecycle::loadingmenu_destruct(Ptr)))
        .family(&INTERFACE)
        .with_method(&[Object(0x40)], &[], &[0x0055_a2d0, 0x00aa_63c0], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_0078d8b0() {
    Diff::new(entry!(0x0078_d8b0, lifecycle::loadingmenu_destruct_2(Ptr)))
        .family(&INTERFACE)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0079_5dc0,
        lifecycle::love_tester_button_destruct(Ptr)
    ))
    .family(&INTERFACE)
    .with_method(&[Object(0xc)], &[], &[0x0066_b0d0, 0x0045_cec0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007a_8960,
        lifecycle::messagemenu_message_menu_entry(Ptr)
    ))
    .family(&INTERFACE)
    .with_method(&[Object(0x34)], &[], &[0x0040_1030, 0x0040_37d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x007a_b230, lifecycle::messagemenu_query_allocator_copy(u32, u32) -> u32))
        .family(&INTERFACE)
        .with_method(&[Word, Word], &[], &[0x0065_de30], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_b590, lifecycle::messagemenu_construct(u32) -> u32))
        .family(&INTERFACE)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_b5f0, lifecycle::messagemenu_destruct(u32)))
        .family(&INTERFACE)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_b610, lifecycle::messagemenu_construct_2(u32) -> u32))
        .family(&INTERFACE)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_5120, lifecycle::startmenu_idle_timer(Ptr)))
        .family(&INTERFACE)
        .with_method(&[Object(8)], &[], &[0x0045_7fe0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_5140, lifecycle::startmenu_query_file_entry_load_data(Ptr) -> u32))
        .family(&INTERFACE)
        .with_method(&[Object(0x14)], &[], &[0x0084_6900], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_5160, lifecycle::startmenu_query_file_entry_load_data_2(Ptr) -> u32))
        .family(&INTERFACE)
        .with_method(&[Object(0x20)], &[], &[0x0084_6900], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_5180, lifecycle::startmenu_query_file_entry_load_data_3(Ptr) -> u32))
        .family(&INTERFACE)
        .with_method(&[Object(0x1c)], &[], &[0x0084_6900], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_64d0, lifecycle::option_user_option(Ptr)))
        .with_method(&[Object(0x2c)], &[], &[0x0040_1030, 0x007c_e690], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_6950, lifecycle::startmenu_query_file_entry_load_data_4(Ptr) -> u32))
        .family(&INTERFACE)
        .with_method(&[Object(0xc)], &[], &[0x0084_6900], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_6970, lifecycle::startmenu_query_file_entry_load_data_5(Ptr) -> u32))
        .family(&INTERFACE)
        .with_method(&[Object(0x18)], &[], &[0x0084_6900], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_74c0,
        lifecycle::list_box_option_sort(Ptr, u32)
    ))
    .goes_by_address(&[0x007d_8f10])
    .with_method(&[Object(8), Word], &[], &[0x0083_fd60, 0x007d_8f10], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_9ff0, lifecycle::startmenu_destruct_2(Ptr)))
        .family(&INTERFACE)
        .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x007d_a070,
        lifecycle::bs_simple_array_destruct_2(Ptr)
    ))
    .family(&INTERFACE)
    .with_method(&[Object(4)], &[], &[0x0084_54f0], false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x007d_a0f0,
        lifecycle::bs_simple_array_destruct_3(Ptr)
    ))
    .with_method(&[Object(4)], &[], &[0x007d_8e20], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_a270, lifecycle::query_actor_value_name(u32, u32) -> i32))
        .family(&INTERFACE)
        .with_method(
            &[Object(8), Object(8)],
            &[],
            &[0x0066_e950, 0x0040_8b20],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_6900, lifecycle::vatsmenu_vats_target(u32) -> u32))
        .family(&INTERFACE)
        .with_method(&[Object(0xc)], &[], &[0x0096_a2d0], false)
        .run()
        .assert_same();
}

#[test]
fn callbacks_from_007fbeb0() {
    Diff::new(entry!(
        0x007f_beb0,
        lifecycle::ni_pointer_update_pointer_set(u32, u8, u32)
    ))
    .family(&INTERFACE)
    .with_method(&[Object(0x200), Word, Word], &[], &[0x0066_b0d0], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0080_0170, lifecycle::fovatseffectmanager_construct(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_method(&[Object(8)], &[], &[0x0063_3c90], false)
        .run()
        .assert_same();
}

#[test]
fn construction_from_0070b5d0() {
    Diff::new(entry!(0x0070_b5d0, lifecycle::tile_image_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x48)],
            &[],
            &[0x0070_9860, 0x0063_3c90, 0x0066_b0d0],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_9b80, lifecycle::interfacemanager_construct_2(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0072_ce30, lifecycle::recipemenu_construct(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0076_13f0, lifecycle::creditsmenu_initialize_empty_fixed_string(Ptr) -> Ptr),
    )
    .family(&INTERFACE)
    .with_method(&[Object(4)], &[0x0109_b220], &[], false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0076_42f0, lifecycle::dialogmenu_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x30)],
            &[],
            &[0x0072_40c0, 0x0096_a2d0, 0x007a_1950, 0x0072_1130],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0076_94f0, lifecycle::animating_text_terminal_io(Ptr) -> Ptr))
        .with_method(&[Object(0x34)], &[], &[0x0072_6c90], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_6bb0, lifecycle::list_box_base_construct(Ptr) -> Ptr))
        .with_method(
            &[Object(0x30)],
            &[],
            &[0x0072_40c0, 0x0096_a2d0, 0x007a_1950, 0x0072_1130],
            true,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_8300, lifecycle::levelupmenu_construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x0078_83b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_d3b0, lifecycle::loadingmenu_construct(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_method(&[Object(0xc)], &[], &[0x00fd_f0b4], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_d880, lifecycle::loadingmenu_construct_2(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_b540, lifecycle::startmenu_option_list_box(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x007d_6eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_e620, lifecycle::startmenu_option(Ptr, u32, u32, u32) -> Ptr))
        .family(&INTERFACE)
        .with_method(&[Object(0x10), Word, Word, Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_9f90, lifecycle::startmenu_destruct(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_a010, lifecycle::startmenu_construct(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_method(&[Object(4)], &[], &[0x006b_3eb0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_a090, lifecycle::construct(Ptr) -> Ptr))
        .with_method(&[Object(4)], &[], &[0x007d_a110], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007d_a240, lifecycle::start_menu_video_res_video_res(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_method(&[Object(0xe)], &[], &[0x0040_37b0], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_7a80, lifecycle::trait_select_menu_construct(Ptr) -> Ptr))
        .family(&INTERFACE)
        .with_method(&[Object(0x80)], &[], &[0x00a1_c4a0], false)
        .run()
        .assert_same();
}

#[test]
fn fields_from_0077f9c0() {
    Diff::new(entry!(0x0077_f9c0, lifecycle::hudmainmenu_square(i32) -> i32))
        .family(&INTERFACE)
        .with_method(&[Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0078_a910, lifecycle::loadingmenu_get_field_1(u32, u32) -> u32))
        .family(&INTERFACE)
        .with_method(&[Object(4), Word], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007b_4900, lifecycle::menu_option_construct(u32) -> u32))
        .family(&INTERFACE)
        .with_method(&[Object(0xc)], &[], &[], false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007c_f5c0, lifecycle::startmenu_clear_field_4(Ptr)))
        .family(&INTERFACE)
        .with_method(&[Object(8)], &[], &[], false)
        .run()
        .assert_same();
}

#[test]
fn globals_from_007e65a0() {
    Diff::new(entry!(0x007e_65a0, lifecycle::get_text_edit_class() -> u32))
        .family(&INTERFACE)
        .with_method(&[], &[], &[], false)
        .run()
        .assert_same();
}
