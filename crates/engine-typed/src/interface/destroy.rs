//! Scalar deleting destructors.
use crate::draw_f::memory::{release_after_destruction, Storage};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 0070a100
pub fn interface_manager_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_a920,
        crate::interface::interface_manager::interface_manager_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0070ad80
pub fn interfacemanager_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_1a50,
        crate::env::view::destroy(e, this)
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0070b690
pub fn tile_image_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_b6c0,
        crate::interface::methods::tile_image_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00718c40
pub fn interfacemanager_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0071_8c70,
        crate::dispatch::forward::interfacemanager_forward(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00719200
pub fn interfacemanager_scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_9230,
        crate::interface::lifecycle::interfacemanager_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00719290
pub fn interfacemanager_scalar_deleting_destructor_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_92c0,
        crate::interface::operations::interfacemanager_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00719360
pub fn interfacemanager_scalar_deleting_destructor_5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_9390,
        crate::interface::operations::interfacemanager_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00726f20
pub fn recipe_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6f50,
        crate::interface::operations::recipe_menu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00753380
pub fn char_gen_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_33b0,
        crate::interface::methods::char_gen_menu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00757a20
pub fn computers_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_7a50,
        crate::interface::framed::computers_menu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007597c0
pub fn animating_text_manager_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_97f0,
        crate::interface::operations::animating_text_manager_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0075aa20
pub fn list_box_terminal_menu_item_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_a060,
        crate::interface::operations::computersmenu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0075b240
pub fn container_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_b270,
        crate::interface::methods::container_menu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0075f1d0
pub fn credits_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_f200,
        crate::interface::operations::credits_menu_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00761510
pub fn creditsmenu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_14a0,
        crate::interface::lifecycle::bs_simple_array_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00761930
pub fn dialog_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_1960,
        crate::interface::operations::dialog_menu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00764e10
pub fn list_box_int_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_43c0,
        crate::interface::operations::dialogmenu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007658b0
pub fn hacking_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(crate::interface::FAMILY, 0x007658e0, crate::interface::menu_selection::terminal_destructor(e, crate::word_as(this)); registers this);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00765b50
pub fn hacking_menu_terminal_io_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_b560,
        crate::interface::components::hacking_menu_terminal_io_terminal_io(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0076be00
pub fn hud_main_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_be30,
        crate::interface::hud_main_menu::fn_0076be30(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0077f9d0
pub fn hudmainmenu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0077_f9a0,
        crate::interface::components::hudmainmenu_clear(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0077fb50
pub fn inventory_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0077_fb80,
        crate::interface::methods::inventory_menu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00784bc0
pub fn level_up_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_4bf0,
        crate::interface::operations::level_up_menu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007879c0
pub fn list_box_bgs_perk_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_6c80,
        crate::interface::operations::levelupmenu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00788770
pub fn loading_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_87a0,
        crate::interface::loading_menu::fn_007887a0(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0078d3f0
pub fn loading_menu_thread_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_d420,
        crate::interface::lifecycle::loadingmenu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0078d8d0
pub fn bs_simple_array_tes_load_screen_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_d8b0,
        crate::interface::lifecycle::loadingmenu_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00791a80
pub fn love_tester_button_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0079_5dc0,
        crate::interface::lifecycle::love_tester_button_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007a8ae0
pub fn message_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_8b10,
        crate::interface::methods::menu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007aa500
pub fn messagemenu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_8960,
        crate::interface::lifecycle::messagemenu_message_menu_entry(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007ab5c0
pub fn bs_simple_array_message_menu_entry_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_b5f0,
        crate::interface::lifecycle::messagemenu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, Ptr::new(this), flags, Storage::Operator).addr()
}

// Typed from 007ac530
pub fn race_sex_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_c560,
        crate::interface::menu_navigation::race_sex_menu_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007ac700
pub fn racesexmenu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_3af0,
        crate::interface::methods::racesexmenu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007bfbd0
pub fn sleep_wait_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_fc00,
        crate::interface::methods::sleep_wait_menu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007c0840
pub fn slot_machine_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007c_0870,
        crate::interface::slotmachinemenu::fn_007c0870(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007cb510
pub fn start_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007c_b5b0,
        crate::interface::framed::startmenu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007cb580
pub fn startmenu_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x007c_b560,
        crate::dispatch::forward::startmenu_forward_list_box_base_destroy(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007d64a0
pub fn start_menu_user_option_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_64d0,
        crate::interface::lifecycle::option_user_option(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007d8e80
pub fn startmenu_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_6f80,
        crate::interface::operations::list_box_option_ptr_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007d8eb0
pub fn list_box_file_entry_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_7d30,
        crate::interface::operations::list_box_file_entry_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007d9fc0
pub fn bs_simple_array_option_ptr_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_9ff0,
        crate::interface::lifecycle::startmenu_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007da040
pub fn bs_simple_array_user_option_ptr_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_a070,
        crate::interface::lifecycle::bs_simple_array_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007da0c0
pub fn scalar_deleting_destructor_66(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_a0f0,
        crate::interface::lifecycle::bs_simple_array_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007e68e0
pub fn trait_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_6910,
        crate::interface::methods::menu_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007e7b00
pub fn trait_select_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_7b30,
        crate::interface::methods::trait_select_menu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007f69d0
pub fn vatsmenu_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x007f_6a00,
        crate::dispatch::forward::vatsmenu_forward_to_member_list_destruct_46ffb0(
            e,
            crate::word_as(this)
        )
    );
    release_after_destruction(e, Ptr::new(this), flags, Storage::Operator).addr()
}

// Typed from 007f7cb0
pub fn fo_pipboy_manager_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_7ce0,
        crate::interface::framed::fo_pipboy_manager_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 007face0
pub fn scalar_deleting_destructor_67(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_ad10,
        crate::interface::framed::fo_rendered_menu_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_a100, interface_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0070_ad80, interfacemanager_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0070_b690, tile_image_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0071_8c40, interfacemanager_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0071_9200, interfacemanager_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x0071_9290, interfacemanager_scalar_deleting_destructor_4(Ptr, u32) -> Ptr),
        entry!(0x0071_9360, interfacemanager_scalar_deleting_destructor_5(Ptr, u32) -> Ptr),
        entry!(0x0072_6f20, recipe_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0075_3380, char_gen_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0075_7a20, computers_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0075_97c0, animating_text_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0075_aa20, list_box_terminal_menu_item_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0075_b240, container_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0075_f1d0, credits_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0076_1510, creditsmenu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0076_1930, dialog_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0076_4e10, list_box_int_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0076_58b0, hacking_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0076_5b50, hacking_menu_terminal_io_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0076_be00, hud_main_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0077_f9d0, hudmainmenu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0077_fb50, inventory_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0078_4bc0, level_up_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0078_79c0, list_box_bgs_perk_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0078_8770, loading_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0078_d3f0, loading_menu_thread_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0078_d8d0, bs_simple_array_tes_load_screen_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0079_1a80, love_tester_button_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007a_8ae0, message_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007a_a500, messagemenu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007a_b5c0, bs_simple_array_message_menu_entry_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x007a_c530, race_sex_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007a_c700, racesexmenu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007b_fbd0, sleep_wait_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007c_0840, slot_machine_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007c_b510, start_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007c_b580, startmenu_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x007d_64a0, start_menu_user_option_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007d_8e80, startmenu_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x007d_8eb0, list_box_file_entry_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007d_9fc0, bs_simple_array_option_ptr_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007d_a040, bs_simple_array_user_option_ptr_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007d_a0c0, scalar_deleting_destructor_66(Ptr, u32) -> Ptr),
        entry!(0x007e_68e0, trait_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007e_7b00, trait_select_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007f_69d0, vatsmenu_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x007f_7cb0, fo_pipboy_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007f_ace0, scalar_deleting_destructor_67(Ptr, u32) -> Ptr),
    ]
}
