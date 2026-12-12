use super::DestroyDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::interface::{destroy, INTERFACE};

#[test]
fn destroy_from_0070a100() {
    Diff::new(
        entry!(0x0070_a100, destroy::interface_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0070_a920)
    .run()
    .assert_same();
    Diff::new(entry!(0x0070_ad80, destroy::interfacemanager_scalar_deleting_destructor_1(Ptr, u32) -> Ptr))
            .family(&INTERFACE).with_destroy(0x0063_1a50).run().assert_same();
    Diff::new(entry!(0x0070_b690, destroy::tile_image_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&INTERFACE)
        .with_destroy(0x0070_b6c0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_8c40, destroy::interfacemanager_scalar_deleting_destructor_2(Ptr, u32) -> Ptr))
            .family(&INTERFACE).with_destroy(0x0071_8c70).run().assert_same();
    Diff::new(entry!(0x0071_9200, destroy::interfacemanager_scalar_deleting_destructor_3(Ptr, u32) -> Ptr))
            .family(&INTERFACE).with_destroy(0x0071_9230).run().assert_same();
    Diff::new(entry!(0x0071_9290, destroy::interfacemanager_scalar_deleting_destructor_4(Ptr, u32) -> Ptr))
            .family(&INTERFACE).with_destroy(0x0071_92c0).run().assert_same();
    Diff::new(entry!(0x0071_9360, destroy::interfacemanager_scalar_deleting_destructor_5(Ptr, u32) -> Ptr))
            .family(&INTERFACE).with_destroy(0x0071_9390).run().assert_same();
    Diff::new(
        entry!(0x0072_6f20, destroy::recipe_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0072_6f50)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0075_3380, destroy::char_gen_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0075_33b0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0075_7a20, destroy::computers_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0075_7a50)
    .run()
    .assert_same();
    Diff::new(entry!(0x0075_97c0, destroy::animating_text_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr))
            .family(&INTERFACE).with_destroy(0x0075_97f0).run().assert_same();
    Diff::new(entry!(0x0075_aa20, destroy::list_box_terminal_menu_item_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&INTERFACE).with_destroy(0x0075_a060).run().assert_same();
    Diff::new(
        entry!(0x0075_b240, destroy::container_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0075_b270)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0075_f1d0, destroy::credits_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0075_f200)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0076_1510, destroy::creditsmenu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0076_14a0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0076_1930, destroy::dialog_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0076_1960)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0076_4e10, destroy::list_box_int_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0076_43c0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0076_58b0, destroy::hacking_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0076_58e0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0076_5b50, destroy::hacking_menu_terminal_io_scalar_deleting_destructor(Ptr, u32) -> Ptr))
            .family(&INTERFACE).with_destroy(0x0076_b560).run().assert_same();
    Diff::new(
        entry!(0x0076_be00, destroy::hud_main_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0076_be30)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0077_f9d0, destroy::hudmainmenu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0077_f9a0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0077_fb50, destroy::inventory_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0077_fb80)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0078_4bc0, destroy::level_up_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0078_4bf0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0078_79c0, destroy::list_box_bgs_perk_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0078_6c80)
    .run()
    .assert_same();
}

#[test]
fn destroy_from_00788770() {
    Diff::new(
        entry!(0x0078_8770, destroy::loading_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x0078_87a0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0078_d3f0, destroy::loading_menu_thread_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&INTERFACE).with_destroy(0x0078_d420).run().assert_same();
    Diff::new(entry!(0x0078_d8d0, destroy::bs_simple_array_tes_load_screen_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&INTERFACE).with_destroy(0x0078_d8b0).run().assert_same();
    Diff::new(entry!(0x0079_1a80, destroy::love_tester_button_scalar_deleting_destructor(Ptr, u32) -> Ptr))
            .family(&INTERFACE).with_destroy(0x0079_5dc0).run().assert_same();
    Diff::new(
        entry!(0x007a_8ae0, destroy::message_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x007a_8b10)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x007a_a500, destroy::messagemenu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x007a_8960)
    .run()
    .assert_same();
    Diff::new(entry!(0x007a_b5c0, destroy::bs_simple_array_message_menu_entry_scalar_deleting_destructor(u32, u32) -> u32)).family(&INTERFACE).with_destroy(0x007a_b5f0).run().assert_same();
    Diff::new(
        entry!(0x007a_c530, destroy::race_sex_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x007a_c560)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x007a_c700, destroy::racesexmenu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x007b_3af0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x007b_fbd0, destroy::sleep_wait_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x007b_fc00)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x007c_0840, destroy::slot_machine_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x007c_0870)
    .run()
    .assert_same();
    Diff::new(entry!(0x007c_b510, destroy::start_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&INTERFACE)
        .with_destroy(0x007c_b5b0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x007c_b580, destroy::startmenu_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x007c_b560)
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_64a0, destroy::start_menu_user_option_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&INTERFACE).with_destroy(0x007d_64d0).run().assert_same();
    Diff::new(
        entry!(0x007d_8e80, destroy::startmenu_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x007d_6f80)
    .run()
    .assert_same();
    Diff::new(entry!(0x007d_8eb0, destroy::list_box_file_entry_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&INTERFACE).with_destroy(0x007d_7d30).run().assert_same();
    Diff::new(entry!(0x007d_9fc0, destroy::bs_simple_array_option_ptr_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&INTERFACE).with_destroy(0x007d_9ff0).run().assert_same();
    Diff::new(entry!(0x007d_a040, destroy::bs_simple_array_user_option_ptr_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&INTERFACE).with_destroy(0x007d_a070).run().assert_same();
    Diff::new(entry!(0x007d_a0c0, destroy::scalar_deleting_destructor_66(Ptr, u32) -> Ptr))
        .family(&INTERFACE)
        .with_destroy(0x007d_a0f0)
        .run()
        .assert_same();
    Diff::new(entry!(0x007e_68e0, destroy::trait_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&INTERFACE)
        .with_destroy(0x007e_6910)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x007e_7b00, destroy::trait_select_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x007e_7b30)
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_69d0, destroy::vatsmenu_scalar_deleting_destructor(u32, u32) -> u32))
        .family(&INTERFACE)
        .with_destroy(0x007f_6a00)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x007f_7cb0, destroy::fo_pipboy_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&INTERFACE)
    .with_destroy(0x007f_7ce0)
    .run()
    .assert_same();
    Diff::new(entry!(0x007f_ace0, destroy::scalar_deleting_destructor_67(Ptr, u32) -> Ptr))
        .family(&INTERFACE)
        .with_destroy(0x007f_ad10)
        .run()
        .assert_same();
}
