//! Object fields and shared component operations.

use engine_core::{args, entry, AbiFn, Engine, Ptr};
pub(super) fn component_set_float(e: &mut Engine, tile_value: u32, value: f32) {
    e.call(0x00a0_a270, &args![tile_value, value.to_bits(), 1u32]);
}

pub(super) fn component_show_tiles(e: &mut Engine, this: Ptr) {
    const P_VIS_TRAIT: u32 = 0xc;
    const P_STRING_TRAIT: u32 = 8;
    if (e.mem.u32(this.byte_add(P_VIS_TRAIT).addr()) != 0)
        && (!engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_00d0,
            crate::interface::operations::animatingtext_test_argument(e, crate::word_as(this))
        ))
    {
        let vis = e.mem.u32(this.byte_add(P_VIS_TRAIT).addr());
        component_set_float(e, vis, 1.0f32);
    }
    if ((e.mem.u32(this.byte_add(P_VIS_TRAIT).addr()) != 0)
        && (e.mem.u32(this.byte_add(P_STRING_TRAIT).addr()) != 0))
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this)
        )) == 0)
    {
        let vis = e.mem.u32(this.byte_add(P_VIS_TRAIT).addr());
        component_set_float(e, vis, 0.0f32);
    }
}

pub(super) fn component_delete_virtual(e: &mut Engine, object: u32) {
    const SLOT: u32 = 0;
    e.vcall(object, SLOT, &args![1u32]);
}

fn component_render_state_counter(e: &mut Engine, counter: u32, count: u32) {
    let value = e.mem.u32(counter).wrapping_sub(count);
    e.mem.set_u32(counter, value);
}

fn component_tile_set_float(e: &mut Engine, tile: u32, trait_id: u32, value: f32) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(value), 1u8); words tile, trait_id, value, 1u32);
}

fn component_checked_cast(e: &mut Engine, object: u32, target: u32) -> u32 {
    const RTTI_SOURCE: u32 = 0x0118_3028;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(RTTI_SOURCE),
            crate::word_as(target),
            0u32
        )
    )
}

fn component_static_trait(e: &mut Engine, guard: u32, slot: u32) -> u32 {
    const SELECTED_TRAIT_NAME: u32 = 0x0107_1b64;
    let flags = e.mem.u32(guard);
    if (flags & 1) == 0 {
        e.mem.set_u32(guard, flags | 1);
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(SELECTED_TRAIT_NAME),
                    crate::word_as(-1)
                )
            )
            .to_ne_bytes(),
        );
        e.mem.set_u32(slot, id);
    }
    e.mem.u32(slot)
}

pub(super) fn component_word_at_four(e: &mut Engine, object: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, object)
    )
}

pub(super) fn component_set_int(e: &mut Engine, tile: u32, trait_id: u32, value: u32) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(value)
        )
    );
}

pub(super) fn component_is_visible(e: &mut Engine, tile: u32) -> bool {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_40a0,
        crate::dispatch::tile_graph::is_visible(e, crate::word_as(tile))
    )
}

pub(super) fn component_add_user_trait(e: &mut Engine, name: u32) -> u32 {
    u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(name),
                crate::word_as(u32::MAX)
            )
        )
        .to_ne_bytes(),
    )
}

fn component_tile_enabled(e: &mut Engine, tile: u32) -> bool {
    const ENABLED_TEXT: u32 = 0x0107_0244;
    let id = component_add_user_trait(e, ENABLED_TEXT);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(id))
    )
}

pub(super) fn component_item_type(e: &mut Engine, item: u32) -> u8 {
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, item)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
    )
}

fn component_delete_object(e: &mut Engine, object: u32) {
    const SLOT: u32 = 0;
    if object != 0 {
        e.vcall(object, SLOT, &args![1u32]);
    }
}

pub(super) fn component_hud_trait(e: &mut Engine, hud_tile: u32, trait_id: u32, value: u32) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(hud_tile),
            crate::word_as(trait_id),
            crate::word_as(value)
        )
    );
}

pub(super) fn component_for_each(e: &mut Engine, list: u32, callback: u32) {
    const RECORD: u32 = 0x7fff_ffff;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_14c0,
        crate::interface::barter_menu::fn_007314c0(
            e,
            crate::word_as(list),
            crate::word_as(callback),
            crate::word_as(0u32),
            crate::word_as(RECORD)
        )
    );
}

fn component_perk_rank(e: &mut Engine, perk: u32) -> u32 {
    const LEVEL_UP_PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x4a0;
    const MASK: u32 = 0xff;
    let player = e.mem.u32(LEVEL_UP_PLAYER);
    e.vcall(player, SLOT, &args![perk, 0u32]).u32() & MASK
}

fn component_set_tile_value(e: &mut Engine, tile: u32, id: u32, value: f32, flag: u32) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(id), crate::word_as(value), crate::word_as(flag)); words tile, id, value, flag);
}

pub(super) fn component_setting_string(e: &mut Engine, setting: u32) -> u32 {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
}

fn component_set_tile_string(e: &mut Engine, tile: u32, id: u32, text: u32, flag: u32) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(id), crate::word_as(text), crate::word_as(flag)); words tile, id, text, flag);
}

pub(super) fn component_set_flag(e: &mut Engine, this: Ptr, bit: u32, value: u8) {
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8080, crate::cell_refs::tes_p2::fn_00458080(e, crate::word_as(this), crate::word_as(bit), crate::word_as(value)); words this, bit, value);
}

pub(super) fn component_show_texture(e: &mut Engine, property: u32, texture: u32) {
    const SLOT: u32 = 0xf0;
    e.vcall(property, SLOT, &args![0u32, 0u32, texture]);
}

fn component_get_float(e: &mut Engine, tile: u32, id: u32) -> f32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(id))
    )
}

pub(super) fn component_set_int_2(e: &mut Engine, tile: u32, id: u32, value: u32) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(id),
            crate::word_as(value)
        )
    );
}

fn component_data_of(e: &mut Engine, string: u32) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a970,
        crate::forms::debug_string::string_characters(e, crate::word_as(string))
    )
}

fn component_option_list(e: &mut Engine, base: u32, index: u32) -> u32 {
    const STEP: u32 = 0x28;
    const STRIDE: u32 = 4;
    e.mem.u32(
        base.wrapping_add(STEP)
            .wrapping_add(index.wrapping_mul(STRIDE)),
    )
}

pub(super) fn component_set_selected_trait(e: &mut Engine, this: Ptr, value: f32) {
    const SELECTED_TRAIT_NAME: u32 = 0x0107_1b64;
    let trait_id = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(SELECTED_TRAIT_NAME),
                crate::word_as(u32::MAX)
            )
        )
        .to_ne_bytes(),
    );
    let tile = e.mem.u32(this.addr());
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(value), 1u8); words tile, trait_id, value, 1u32);
}

fn component_refresh_face_of_open_menu(e: &mut Engine) {
    const RACE_SEX_MENU_ME: u32 = 0x011d_a634;
    const ARGUMENT_2: u32 = 0x22;
    const ARGUMENT_2_2: u32 = 0x23;
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007b_18f0, crate::interface::character_menus::refresh_face_sliders(e, crate::word_as(me), crate::word_as(ARGUMENT_2)); words me, ARGUMENT_2);
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007b_18f0, crate::interface::character_menus::refresh_face_sliders(e, crate::word_as(me), crate::word_as(ARGUMENT_2_2)); words me, ARGUMENT_2_2);
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007b_1e70, crate::interface::character_menus::update_head(e, crate::word_as(me), crate::word_as(true), crate::word_as(true), crate::word_as(false)); words me, true, true, false);
}

fn component_set_cursor_fade(e: &mut Engine, value: u32) {
    const ARGUMENT: u32 = 0xfa9;
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    let cursor = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0045_cd60,
        engine_core::typed::leaf::word_at_28(e, interface)
    );
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(cursor), crate::word_as(ARGUMENT), crate::word_as(value), 1u8); words cursor, ARGUMENT, value, 1u32);
}

pub(super) fn component_show_texture_2(e: &mut Engine, node: u32, texture: u32) {
    const SLOT: u32 = 0xf0;
    e.vcall(node, SLOT, &args![0u32, 0u32, texture]);
}

fn component_turn_from_button(e: &mut Engine, forward: u8) {
    const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
    const ANIM_FINISHED: u32 = 0x54;
    if (e.mem.u32(SPECIAL_BOOK_MENU) != 0)
        && ((e.mem.u8(e.mem.u32(SPECIAL_BOOK_MENU) + ANIM_FINISHED)) != 0)
    {
        let book_menu = Ptr::<()>::new(e.mem.u32(SPECIAL_BOOK_MENU));
        engine_core::abi::RetVal::into_ret(
            engine_core::typed_call!(crate::interface::FAMILY, 0x007c_9dc0, crate::interface::character_menus::special_book_menu_turn_page(e, crate::word_as(book_menu), crate::word_as(forward)); words book_menu, forward),
        );
        let book_menu = Ptr::<()>::new(e.mem.u32(SPECIAL_BOOK_MENU));
        engine_core::typed_call!(crate::interface::FAMILY, 0x007c_acd0, crate::interface::character_menus::special_book_menu_refresh_page(e, crate::word_as(book_menu)); words book_menu);
    }
}

pub(super) fn component_menu_flag(e: &mut Engine, menu: Ptr, flag: u32) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4080,
        crate::cell_refs::methods::get_offset_2(e, crate::word_as(menu), crate::word_as(flag))
    )
}

pub(super) fn component_tile_value(e: &mut Engine, tile: Ptr, id: u32) -> f32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(id))
    )
}

pub(super) fn component_set_tile_value_2(
    e: &mut Engine,
    tile: Ptr,
    id: u32,
    value: f32,
    flag: u32,
) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(id), crate::word_as(value), crate::word_as(flag)); words tile, id, value, flag);
}

fn component_set_label(e: &mut Engine, menu: Ptr, setting: u32) {
    const FIELD_48: u32 = 0x48;
    const TRAIT_STRING: u32 = 0xfc4;
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    );
    let tile = e.mem.u32(menu.addr() + FIELD_48);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING), crate::word_as(text), 1u8); words tile, TRAIT_STRING, text, 1u32);
}

fn component_request(e: &mut Engine, menu: Ptr, bits: u32, value: u32) {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_48a0,
        crate::interface::startmenu_p2::fn_007d48a0(
            e,
            crate::word_as(menu),
            crate::word_as(bits),
            crate::word_as(value)
        )
    );
}

fn component_fade(e: &mut Engine, menu: Ptr, kind: u32, flag: u32) {
    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
    const RECORD: u32 = 0x8000_0000;
    let minus_one = e.mem.f32(FLOAT_MINUS_ONE);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(menu), crate::word_as(kind), crate::word_as(flag), crate::word_as(RECORD), crate::word_as(minus_one)); words menu, kind, flag, RECORD, minus_one);
}

pub(super) fn component_menu_exists_with_flag(e: &mut Engine, bits: u32) -> bool {
    const START_MENU: u32 = 0x011d_aac0;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    (!menu.is_null()) && component_menu_flag(e, menu, bits)
}

fn component_set_option_words(e: &mut Engine, option: Ptr, value: u32, second: u32) {
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    e.mem.set_u32(option.addr() + FIELD_14, value);
    e.mem.set_u32(option.addr() + FIELD_18, second);
}

fn component_boolean_option_callback(e: &mut Engine, option: Ptr, setting: u32, second: u32) {
    const ARGUMENT: u32 = 0x20;
    const FIELD_14: u32 = 0x14;
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let on = (e.mem.u32(option.addr() + FIELD_14)) == 1;
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_e2d0, crate::cell_refs::operations::renderer_query(e, crate::word_as(setting), crate::word_as(u32::from(on))); words setting, u32::from(on));
    } else {
        let on = (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_4af0,
            crate::cell_refs::tes::fn_00454af0(e, crate::word_as(setting))
        ) != 0);
        component_set_option_words(e, option, u32::from(on), second);
    }
}

fn component_save_manager_first_node(e: &mut Engine) -> u32 {
    const CALLBACK_OWNER: u32 = 0x011d_e134;
    let manager = e.mem.u32(CALLBACK_OWNER);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, manager)
    )
}

fn component_save_manager_first_item(e: &mut Engine) -> u32 {
    let node = component_save_manager_first_node(e);
    let item = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    e.mem.u32(item)
}

fn component_show_save_message(e: &mut Engine, title_setting: u32) {
    const SETTING_BINDING_TEXT: u32 = 0x011d_38b8;
    const ARGUMENT: u32 = 5;
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_BINDING_TEXT))
    );
    let title = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(title_setting))
    );
    e.call(
        0x0070_3e80,
        &args![title, 0u32, 0u32, 0u32, 0u32, ARGUMENT, 0.0f32, 0.0f32, text, 0u32],
    );
}

pub(super) fn component_get_flag(e: &mut Engine, menu: Ptr, mask: u32) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4080,
        crate::cell_refs::methods::get_offset_2(e, crate::word_as(menu), crate::word_as(mask))
    )
}

pub(super) fn component_set_flag_2(e: &mut Engine, menu: Ptr, mask: u32, on: bool) {
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), crate::word_as(mask), crate::word_as(on)); words menu, mask, on);
}

fn component_controls(e: &mut Engine) -> u32 {
    const CONTROLS_OWNER: u32 = 0x011d_ea0c;
    let owner = e.mem.u32(CONTROLS_OWNER);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(owner))
    )
}

pub(super) fn component_set_int_3(e: &mut Engine, tile: Ptr, trait_id: u32, value: i32) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(value)
        )
    );
}

fn component_construct_list_box(e: &mut Engine, this: Ptr, vtable: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const P_SCROLL_BAR: u32 = 0x14;
    const P_HIGHLIGHTED_ITEM: u32 = 0x10;
    const P_CONTAINER_RECT: u32 = 0xc;
    const P_TEMPLATE_NAME: u32 = 0x18;
    const US_FLAGS: u32 = 0x2c;
    const US_NEXT_INDEX: u32 = 0x1c;
    const FIELD_28: u32 = 0x28;
    const FIELD_24: u32 = 0x24;
    const F_TOTAL_LIST_HEIGHT: u32 = 0x20;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_40c0,
        crate::interface::menu_manager_p2::fn_007240c0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.byte_add(FIELD_4)))
    );
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(
        this.byte_add(P_SCROLL_BAR).addr(),
        (Ptr::<()>::new(0)).addr(),
    );
    e.mem.set_u32(
        this.byte_add(P_HIGHLIGHTED_ITEM).addr(),
        (Ptr::<()>::new(0)).addr(),
    );
    e.mem.set_u32(
        this.byte_add(P_CONTAINER_RECT).addr(),
        (Ptr::<()>::new(0)).addr(),
    );
    e.mem.set_u32(this.byte_add(P_TEMPLATE_NAME).addr(), 0);
    e.mem.set_u16(this.byte_add(US_FLAGS).addr(), 0);
    e.mem.set_u16(this.byte_add(US_NEXT_INDEX).addr(), 0);
    e.mem.set_f32(this.addr() + FIELD_28, 0.0f32);
    e.mem.set_f32(this.addr() + FIELD_24, 0.0f32);
    e.mem
        .set_f32(this.byte_add(F_TOTAL_LIST_HEIGHT).addr(), 0.0f32);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_1950, crate::interface::map_menu::fn_007a1950(e, crate::word_as(this), 0u8, 1u8); words this, 0u32, 1u32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_1130,
        crate::interface::menu_manager_p2::fn_00721130(e, crate::word_as(this))
    );
    this
}

fn component_list_tile_at(e: &mut Engine, list: Ptr, index: i32) -> u32 {
    const SLOT: u32 = 0x14;
    e.vcall(list.addr(), SLOT, &args![index, 0u32]).u32()
}

pub(super) fn component_set_trait_from_int(e: &mut Engine, tile: u32, trait_id: i32, value: i32) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(value)
        )
    );
}

fn component_menu_creation_failed(e: &mut Engine) {
    const TEXT_MENU_CREATION_FAILED: u32 = 0x0107_7e10;
    e.call(0x005b_5e40, &args![TEXT_MENU_CREATION_FAILED]);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_37e0,
        crate::interface::interface_cpp::interface_emergency_close_all_menus_and_break_stuff(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_bd50,
        crate::interface::vatsmenu::vats_menu_close(e)
    );
}

pub(super) fn component_pointer(e: &mut Engine, slot: u32) -> u32 {
    use engine_core::typed::leaf;
    engine_core::typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

pub(super) fn component_assign_pointer(e: &mut Engine, slot: u32, value: u32) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(value))
    );
}

// Typed from 00700110
pub fn animating_text_force_finish(e: &mut Engine, this: Ptr) {
    const B_DISPLAY_FINISHED: u32 = 0x29;
    const P_STRING_TRAIT: u32 = 8;
    const P_BUFFER: u32 = 0x24;
    if (!engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_00b0,
        crate::interface::operations::animatingtext_test(e, crate::word_as(this))
    )) || (e.mem.u8(this.byte_add(B_DISPLAY_FINISHED).addr()) != 0)
    {
        return;
    }
    component_show_tiles(e, this);
    if (e.mem.u32(this.byte_add(P_STRING_TRAIT).addr()) == 0)
        || (e.mem.u32(this.byte_add(P_BUFFER).addr()) == 0)
    {
        return;
    }
    let text = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(text))
    );
    let text = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(buffer),
            crate::word_as(text),
            crate::word_as(length)
        )
    );
    let string_tile = e.mem.u32(this.byte_add(P_STRING_TRAIT).addr());
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    e.call(0x00a0_a300, &args![string_tile, buffer, 1u32]);
    e.mem.set_u8(this.byte_add(B_DISPLAY_FINISHED).addr(), 1);
}

// Typed from 0070ad30
pub fn interfacemanager_destruct(e: &mut Engine) {
    const GLOBAL_OBJECT_A0C4: u32 = 0x011d_a0c4;
    let object = e.mem.u32(GLOBAL_OBJECT_A0C4);
    if object != 0 {
        component_delete_virtual(e, object);
    }
    e.mem.set_u32(GLOBAL_OBJECT_A0C4, 0u32);
}

// Typed from 0070ec20
pub fn interfacemanager_set_stride(e: &mut Engine, this: Ptr, a: i32, b: i32) {
    const STRIDE: i32 = 0x1c;
    const STEP: u32 = 0x1b94;
    let offset = u32::from_ne_bytes(b.wrapping_mul(STRIDE).wrapping_add(a).to_ne_bytes());
    e.mem
        .set_u8(this.addr().wrapping_add(offset).wrapping_add(STEP), u8::MAX);
}

// Typed from 007133b0
pub fn interfacemanager_initialize_stride(
    e: &mut Engine,
    this: Ptr,
    row: u32,
    x: f32,
    y: f32,
    z: f32,
) {
    const STRIDE: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let at = this.addr().wrapping_add(row.wrapping_mul(STRIDE));
    e.mem.set_f32(at, x);
    e.mem.set_f32(at + FIELD_4, y);
    e.mem.set_f32(at + FIELD_8, z);
}

// Typed from 00714bb0
pub fn interfacemanager_update_render_state(e: &mut Engine, count: u32) {
    const RENDER_COUNTER: u32 = 0x011f_fa0c;
    component_render_state_counter(e, RENDER_COUNTER, count);
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b9_84f0, crate::shader::scissor_state::enable(e, crate::word_as(0u32), crate::word_as(0u32)); words 0u32, 0u32);
}

// Typed from 00714bd0
pub fn interfacemanager_set_render_counter(e: &mut Engine, count: u32) {
    const RENDER_COUNTER: u32 = 0x011f_fa10;
    component_render_state_counter(e, RENDER_COUNTER, count);
}

// Typed from 00714c20
pub fn interfacemanager_update_render_state_2(e: &mut Engine, count: u32) {
    const RENDER_COUNTER: u32 = 0x011f_fa20;
    component_render_state_counter(e, RENDER_COUNTER, count);
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b9_8480, crate::shader::state::set_fill_mode(e, 0u8, 0u32); words 0u32, 0u32);
}

// Typed from 00714c40
pub fn interfacemanager_update_render_state_3(e: &mut Engine, count: u32) {
    const RENDER_COUNTER: u32 = 0x011f_fa28;
    component_render_state_counter(e, RENDER_COUNTER, count);
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b9_8540, crate::shader::state::set_alpha_to_coverage(e, 0u8, 0u32); words 0u32, 0u32);
}

// Typed from 00715e00
pub fn interfacemanager_invoke_string_list_set_limit(
    e: &mut Engine,
    this: Ptr,
    width: i32,
    height: i32,
) {
    const LIMIT_LIST_WIDTH: u32 = 0x011d_8bd8;
    const LIMIT_LIST_HEIGHT: u32 = 0x011d_8bf0;
    const P_MENUS_ROOT: u32 = 0x9c;
    const ARGUMENT: u32 = 0xfc0;
    const ARGUMENT_2: u32 = 0xfbf;
    const ARGUMENT_3: u32 = 0xfb1;
    const ARGUMENT_4: u32 = 0xfb0;
    if width > 0 {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_ce80,
            crate::game_update::tes_settings::set_word_4_through(
                e,
                crate::word_as(LIMIT_LIST_WIDTH),
                crate::word_as(width)
            )
        );
        let second = if height > 0 { height } else { width };
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_ce80,
            crate::game_update::tes_settings::set_word_4_through(
                e,
                crate::word_as(LIMIT_LIST_HEIGHT),
                crate::word_as(second)
            )
        );
    }
    let root = e.mem.u32(this.byte_add(P_MENUS_ROOT).addr());
    let margin_a = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_77c0,
        crate::interface::interface_manager_p2::fn_007177c0(e)
    ))
    .f32();
    component_tile_set_float(e, root, ARGUMENT, margin_a);
    let root = e.mem.u32(this.byte_add(P_MENUS_ROOT).addr());
    let margin_b = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_7820,
        crate::interface::control::interfacemanager_query_record(e)
    ))
    .f32();
    component_tile_set_float(e, root, ARGUMENT_2, margin_b);
    let root = e.mem.u32(this.byte_add(P_MENUS_ROOT).addr());
    let interface_width = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5d40,
        crate::interface::interface_manager::interface_manager_get_screen_width(e)
    );
    component_tile_set_float(e, root, ARGUMENT_3, interface_width);
    let root = e.mem.u32(this.byte_add(P_MENUS_ROOT).addr());
    let interface_height = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5da0,
        crate::interface::interface_manager::fn_00715da0(e)
    );
    component_tile_set_float(e, root, ARGUMENT_4, interface_height);
}

// Typed from 00728cd0
pub fn recipemenu_query_string_text(e: &mut Engine, first: u32, second: u32) -> i32 {
    const FIELD_4: u32 = 4;
    const RTTI: u32 = 0x0118_3158;
    let a = e.mem.u32(first + FIELD_4);
    let a = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, a)
    );
    let a = component_checked_cast(e, a, RTTI);
    let b = e.mem.u32(second + FIELD_4);
    let b = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, b)
    );
    let b = component_checked_cast(e, b, RTTI);
    let a_name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(a))
    );
    let b_name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(b))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0046_9880,
        crate::dispatch::forward::tesdatahandler_forward_mbscmp(
            e,
            crate::word_as(a_name),
            crate::word_as(b_name)
        )
    )
}

// Typed from 00754950
pub fn list_box_actor_value_is_selected(e: &mut Engine, _this: Ptr, tile: u32) -> bool {
    const IS_SELECTED_GUARD: u32 = 0x011d_92a8;
    const IS_SELECTED_TRAIT: u32 = 0x011d_92a4;
    let selected = component_static_trait(e, IS_SELECTED_GUARD, IS_SELECTED_TRAIT);
    if (selected == 0) || (tile == 0) {
        return false;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(selected))
    )
}

// Typed from 00757ea0
pub fn computers_menu_close(e: &mut Engine) {
    const MENU_SINGLETON: u32 = 0x011d_9334;
    const FADE_ALPHA: u32 = 0x0101_6264;
    const TRAIT_0XFC1: u32 = 0xfc1;
    const TYPE: u32 = 0x0119_f43c;
    const TYPE_2: u32 = 0x0119_f418;
    const TRAIT_0X1772: u32 = 0x1772;
    if e.mem.u32(MENU_SINGLETON) == 0 {
        return;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x007f_fe40,
        super::rendered::play_shutdown_sound(e)
    );
    let alpha = engine_core::x87::x87_quiet_bits(e.mem.u32(FADE_ALPHA));
    let me = e.mem.u32(MENU_SINGLETON);
    let tile = component_word_at_four(e, me);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TRAIT_0XFC1), crate::word_as(alpha), 1u8); words tile, TRAIT_0XFC1, alpha, 1u32);
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_7af0,
        crate::interface::interface_cpp_p2::fn_00707af0(e, crate::word_as(interface))
    ) != 0
    {
        let interface = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::interface_manager_singleton(e)
        );
        let terminal = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_7af0,
            crate::interface::interface_cpp_p2::fn_00707af0(e, crate::word_as(interface))
        );
        let shown = engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_d040,
            crate::sky::state::word_at_14(e, crate::word_as(terminal))
        );
        let me = e.mem.u32(MENU_SINGLETON);
        let tile = component_word_at_four(e, me);
        let reference = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(tile))
        );
        if shown == reference {
            let interface = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::interface_manager_singleton(e)
            );
            let terminal = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_7af0,
                crate::interface::interface_cpp_p2::fn_00707af0(e, crate::word_as(interface))
            );
            let cast = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(terminal),
                    0u32,
                    crate::word_as(TYPE),
                    crate::word_as(TYPE_2),
                    0u32
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007f_faf0,
                crate::interface::control::fo_rendered_terminal_fade_out(e, crate::word_as(cast))
            );
        }
    }
    let me = e.mem.u32(MENU_SINGLETON);
    let tile = component_word_at_four(e, me);
    component_set_int(e, tile, TRAIT_0X1772, 1);
    let me = e.mem.u32(MENU_SINGLETON);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(me))
    );
}

// Typed from 007583f0
pub fn computers_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    button: i32,
    _unused_2: u32,
) -> bool {
    const COMPUTERS_MENU_CLASS: u32 = 0x421;
    const LIMIT: i32 = 0xa;
    const ARGUMENT: u32 = 0x30;
    const ARGUMENT_2: u32 = 0xbc;
    const SLOT: u32 = 0xc;
    const ARGUMENT_3: u32 = 2;
    if (!(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(COMPUTERS_MENU_CLASS)
        )
    ) != 0))
        || (button != LIMIT)
    {
        return false;
    }
    let tile = {
        let object = this.addr();
        e.mem.u32(object.wrapping_add(ARGUMENT))
    };
    if component_is_visible(e, tile) {
        {
            let object = this.addr();
            e.mem.set_u32(object.wrapping_add(ARGUMENT_2), 0)
        };
        e.vcall(this.addr(), SLOT, &args![ARGUMENT_3, 0u32]);
    } else {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_8a80,
            crate::interface::operations::computers_menu_display_previous_terminal(
                e,
                crate::word_as(this)
            )
        );
    }
    true
}

// Typed from 00759470
pub fn computersmenu_invoke_note_name_object(e: &mut Engine, this: Ptr, note: u32) {
    const ARGUMENT: u32 = 0xe8;
    const ARGUMENT_2: u32 = 0x2c;
    const TRAIT_VISIBLE: u32 = 0xfa3;
    const ARGUMENT_3: u32 = 0x30;
    const TRAIT_0XFA9: u32 = 0xfa9;
    const ARGUMENT_4: u32 = 0xff;
    const ARGUMENT_5: u32 = 0x60;
    const ARGUMENT_6: u32 = 0xa8;
    const ARGUMENT_7: u32 = 0x44;
    const ARGUMENT_8: u32 = 0x64;
    const TRAIT_IMAGE: u32 = 0xfcc;
    let this = this.addr();
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_9f50, crate::interface::inventory_dialog::computers_menu_animating_text_manager_force_finish(e, crate::word_as(Ptr::<()>::new(e.mem.u32(this.wrapping_add(ARGUMENT))))); registers Ptr::<()>::new(e.mem.u32(this.wrapping_add(ARGUMENT))));
    let tile = e.mem.u32(this.wrapping_add(ARGUMENT_2));
    component_set_int(e, tile, TRAIT_VISIBLE, 0);
    let tile = e.mem.u32(this.wrapping_add(ARGUMENT_3));
    component_set_int(e, tile, TRAIT_0XFA9, ARGUMENT_4);
    let tile = e.mem.u32(this.wrapping_add(ARGUMENT_3));
    component_set_int(e, tile, TRAIT_VISIBLE, 1);
    let tile = e.mem.u32(this.wrapping_add(ARGUMENT_5));
    component_set_int(e, tile, TRAIT_VISIBLE, 0);
    let terminal = e.mem.u32(this.wrapping_add(ARGUMENT_6));
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_9540,
        crate::interface::fields::computersmenu_test_bit_3_at_a5(
            e,
            crate::word_as(Ptr::<()>::new(terminal))
        )
    ) {
        let tile = e.mem.u32(this.wrapping_add(ARGUMENT_7));
        component_set_int(e, tile, TRAIT_VISIBLE, 0);
        let tile = e.mem.u32(this.wrapping_add(ARGUMENT_8));
        component_set_int(e, tile, TRAIT_VISIBLE, 0);
    }
    let object = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_9160,
        crate::forms::components::bgsnote_query_argument(e, crate::word_as(note))
    );
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(object))
    );
    let tile = e.mem.u32(this.wrapping_add(ARGUMENT_3));
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_IMAGE), crate::word_as(name), 1u8); words tile, TRAIT_IMAGE, name, 1u32);
}

// Typed from 007596a0
pub fn computersmenu_invoke_enabled_text(e: &mut Engine, tile: u32, _unused_1: u32) {
    const ENABLED_TEXT: u32 = 0x0107_0244;
    if tile != 0 {
        let enabled = component_add_user_trait(e, ENABLED_TEXT);
        component_set_int(e, tile, enabled, 1);
    }
}

// Typed from 0075a610
pub fn list_box_terminal_menu_item_highlight(e: &mut Engine, this: Ptr, tile: u32) -> bool {
    const P_HIGHLIGHTED_ITEM: u32 = 0x10;
    if !engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_ab20,
        crate::interface::components::list_box_terminal_menu_item_is_enabled(
            e,
            crate::word_as(this)
        )
    ) {
        return false;
    }
    if (tile != 0)
        && (!(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_42f0,
            crate::interface::menu_manager_p2::fn_007242f0(
                e,
                crate::word_as(this),
                crate::word_as(tile)
            )
        ) && component_tile_enabled(e, tile)))
    {
        return false;
    }
    e.mem.set_u32(
        this.byte_add(P_HIGHLIGHTED_ITEM).addr(),
        (Ptr::<()>::new(tile)).addr(),
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_abd0,
        crate::interface::menu_navigation::list_box_terminal_menu_item_update_highlight_box_pos(
            e,
            crate::word_as(this)
        )
    );
    true
}

// Typed from 0075ab20
pub fn list_box_terminal_menu_item_is_enabled(e: &mut Engine, this: Ptr) -> bool {
    const ENABLED_GUARD: u32 = 0x011d_93dc;
    const ENABLED_TEXT: u32 = 0x0107_0244;
    const ENABLED_TRAIT: u32 = 0x011d_93d8;
    const P_CONTAINER_RECT: u32 = 0xc;
    if (e.mem.u32(ENABLED_GUARD) & 1) == 0 {
        let guard = e.mem.u32(ENABLED_GUARD) | 1;
        e.mem.set_u32(ENABLED_GUARD, guard);
        let id = component_add_user_trait(e, ENABLED_TEXT);
        e.mem.set_u32(ENABLED_TRAIT, id);
    }
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).is_null() {
        return false;
    }
    let id = e.mem.u32(ENABLED_TRAIT);
    let container = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(container), crate::word_as(id))
    )
}

// Typed from 0075cfc0
pub fn container_menu_first_pass_filter_func(e: &mut Engine, item: u32) -> bool {
    const CONTAINER_MENU: u32 = 0x011d_93f8;
    const E_CONTAINER_MODE: u32 = 0x80;
    const LIMIT: i32 = 4;
    const PLAYER: u32 = 0x011d_ea3c;
    const STEP: u32 = 0xa4;
    const TYPE_FORM_BASE: u32 = 0x0118_3108;
    const TYPE_PLAYABLE_FORM: u32 = 0x0118_3158;
    const LIMIT_2: u8 = 0x28;
    const LIMIT_3: u8 = 0x29;
    if e.mem.u32(CONTAINER_MENU) == 0 {
        return false;
    }
    let object = if item != 0 {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, item)
        )
    } else {
        0u32
    };
    if e.mem
        .i32(((Ptr::<()>::new(e.mem.u32(CONTAINER_MENU))).byte_add(E_CONTAINER_MODE)).addr())
        == LIMIT
    {
        let player = e.mem.u32(PLAYER);
        let weapon = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008a_1710,
            crate::ai::actor_update::current_weapon(e, crate::word_as(player))
        );
        let mods = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_4a40,
            crate::forms::component_queries::query_argument_2(
                e,
                crate::word_as(weapon.wrapping_add(STEP))
            )
        );
        return engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_ff60,
            crate::forms::record_values::bgs_list_form_get_item_index(
                e,
                crate::word_as(mods),
                crate::word_as(object)
            )
        ))
        .i32()
            < 0;
    }
    let biped = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0db0,
        crate::forms::biped::model_of(e, crate::word_as(object))
    )
    .addr();
    let playable = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            crate::word_as(0i32),
            crate::word_as(TYPE_FORM_BASE),
            crate::word_as(TYPE_PLAYABLE_FORM),
            crate::word_as(0i32)
        )
    );
    let weapon = if component_item_type(e, item) == LIMIT_2 {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, item)
        )
    } else {
        0u32
    };
    let ammo = if component_item_type(e, item) == LIMIT_3 {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, item)
        )
    } else {
        0u32
    };
    if object == 0 {
        return true;
    }
    if (biped != 0)
        && (!engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_0d90,
            crate::forms::fields::tes_biped_model_form_get_playable(e, crate::word_as(biped))
        ))
    {
        return true;
    }
    if (playable == 0)
        || (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(playable))
        ) == 0)
    {
        return true;
    }
    if (weapon != 0)
        && (!engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_bcf0,
            crate::forms::fields::test_bit_7_at_100(e, crate::word_as(weapon))
        ))
    {
        return true;
    }
    (ammo != 0)
        && (!engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004c_94d0,
            crate::forms::fields::inventorychanges_test_bit_1_at_ac(e, crate::word_as(ammo))
        ))
}

// Typed from 0076a540
pub fn hacking_menu_transition_to_computers_menu(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 0x1772;
    const P_TERMINAL: u32 = 0x194;
    const P_TERMINAL_REF: u32 = 0x198;
    const CAST_SOURCE_TYPE: u32 = 0x0119_f43c;
    const CAST_TARGET_TYPE: u32 = 0x0119_f418;
    const NO_RENDERED_MENU_MESSAGE: u32 = 0x0107_2b00;
    const ARGUMENT_2: u32 = 0xf0;
    let menu_tile = e.mem.u32(this.addr() + FIELD_4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(menu_tile),
            crate::word_as(ARGUMENT),
            crate::word_as(1u32)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(this))
    );
    if e.mem.u32(this.byte_add(P_TERMINAL).addr()) == 0 {
        return;
    }
    let reference = e.mem.u32(this.byte_add(P_TERMINAL_REF).addr());
    let tile = engine_core::typed_call!(crate::interface::FAMILY, 0x0075_7b70, crate::interface::inventory_dialog::computers_menu_create(e, crate::word_as(reference)); registers reference).u32();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
    )
    .addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_7a20,
        crate::save::calendar::fn_00867a20(e, crate::word_as(menu))
    );
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_4200, crate::dispatch::tile_graph::update_all(e, crate::word_as(0u32)); words 0u32);
    let current = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_7ad0,
        crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
    );
    let mut rendered = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(current),
            0u32,
            crate::word_as(CAST_SOURCE_TYPE),
            crate::word_as(CAST_TARGET_TYPE),
            0u32
        )
    );
    if rendered == 0 {
        e.call(0x005b_5e40, &args![NO_RENDERED_MENU_MESSAGE]);
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
        )
        .addr();
        rendered = if block != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_5fe0,
                crate::interface::methods::fo_rendered_menu_construct(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_4f60,
        crate::ai::fields::write_u32_at_18(e, crate::word_as(rendered), crate::word_as(tile))
    );
    let value = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, crate::word_as(tile))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5fc0,
        crate::interface::interface_ranges::fn_00705fc0(
            e,
            crate::word_as(rendered),
            crate::word_as(value)
        )
    );
}

// Typed from 0076b560
pub fn hacking_menu_terminal_io_terminal_io(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    let text_tile = e.mem.u32(this.addr() + FIELD_2C);
    component_delete_object(e, text_tile);
    let prompt_tile = e.mem.u32(this.addr() + FIELD_30);
    component_delete_object(e, prompt_tile);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6cf0,
        crate::interface::small_units::fn_00726cf0(e, crate::word_as(this))
    );
}

// Typed from 00775670
pub fn hud_main_menu_hide_subtitle(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x3f5;
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_98: u32 = 0x98;
    const ARGUMENT_2: u32 = 0xfc4;
    const RECORD: u32 = 0x0102_0770;
    const ARGUMENT_3: u32 = 0xfa3;
    const FIELD_1A8: u32 = 0x1a8;
    if !(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2680,
        crate::interface::interface_cpp::interface_is_menu_id_visible(
            e,
            crate::word_as(ARGUMENT),
            0u32
        )
    ) != 0)
    {
        let hud = e.mem.u32(GLOBAL);
        let subtitle_tile = e.mem.u32(hud + FIELD_98);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(subtitle_tile), crate::word_as(ARGUMENT_2), crate::word_as(RECORD), 1u8); words subtitle_tile, ARGUMENT_2, RECORD, 1u32);
    }
    let hud = e.mem.u32(GLOBAL);
    let subtitle_tile = e.mem.u32(hud + FIELD_98);
    component_hud_trait(e, subtitle_tile, ARGUMENT_3, 0);
    e.mem.set_u32(this.addr() + FIELD_1A8, 0);
}

// Typed from 0077b2a0
pub fn hudmainmenu_get_record(e: &mut Engine, _unused_this: Ptr) -> Ptr {
    const RECORD: u32 = 0x011d_970c;
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, RECORD)
    );
    Ptr::<()>::new(e.mem.u32(slot))
}

// Typed from 0077b2c0
pub fn hudmainmenu_get_record_2(e: &mut Engine, _unused_this: Ptr) -> bool {
    const RECORD: u32 = 0x011d_970c;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, RECORD)
    )
}

// Typed from 0077f270
pub fn hudmainmenu_initialize_globals(e: &mut Engine) {
    const GLOBAL: u32 = 0x011d_96c0;
    const RECORD: u32 = 0x011d_9770;
    const SLOT: u32 = 0xe8;
    const FIELD_1FC: u32 = 0x1fc;
    if e.mem.u32(GLOBAL) == 0 {
        return;
    }
    let camera = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RECORD)
    );
    if camera == 0 {
        return;
    }
    let camera = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RECORD)
    );
    if engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(camera), 0u32)
    ) == 0
    {
        return;
    }
    let owner = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RECORD)
    );
    let camera = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RECORD)
    );
    let sequence = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(camera), 0u32)
    )
    .addr();
    e.vcall(owner, SLOT, &args![sequence]);
    let hud = e.mem.u32(GLOBAL);
    e.mem.set_u8(hud + FIELD_1FC, 0);
}

// Typed from 0077f3c0
pub fn hud_main_menu_set_gun_scope_visible(e: &mut Engine, visible: u8) {
    const GLOBAL: u32 = 0x011d_96c0;
    const RECORD: u32 = 0x011d_9770;
    const FIELD_1FC: u32 = 0x1fc;
    if e.mem.u32(GLOBAL) == 0 {
        return;
    }
    let camera = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RECORD)
    );
    if camera == 0 {
        return;
    }
    let camera = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RECORD)
    );
    if engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(camera), 0u32)
    ) == 0
    {
        return;
    }
    let hud = e.mem.u32(GLOBAL);
    e.mem.set_u8(hud + FIELD_1FC, visible);
    let camera = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RECORD)
    );
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(camera), crate::word_as(u32::from(visible == 0))); words camera, u32::from(visible == 0));
}

// Typed from 0077f970
pub fn hudmainmenu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0107_38cc;
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0077f9a0
pub fn hudmainmenu_clear(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0107_38cc;
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 007851d0
pub fn level_up_menu_close(e: &mut Engine) {
    const LEVEL_UP_MENU_ME: u32 = 0x011d_9fdc;
    const LEVEL_UP_PLAYER: u32 = 0x011d_ea3c;
    const PERKS_LIST: u32 = 0x94;
    const GIVE_PERK_CALLBACK: u32 = 0x0078_6570;
    const ARGUMENT: u32 = 0x1772;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0077_da30,
        crate::interface::operations::hud_main_menu_clear_xp_meter_finished_moving(e)
    );
    if e.mem.u32(LEVEL_UP_MENU_ME) == 0 {
        return;
    }
    let player = e.mem.u32(LEVEL_UP_PLAYER);
    let progression = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_4e10,
        crate::forms::fields::tesdatahandler_member_address_at_878(e, crate::word_as(player))
    )
    .addr();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_5270,
        crate::ai::methods::falloutcharacterprogression_update_player_level(
            e,
            crate::word_as(progression)
        )
    );
    let me = e.mem.u32(LEVEL_UP_MENU_ME);
    component_for_each(e, me + PERKS_LIST, GIVE_PERK_CALLBACK);
    let player = e.mem.u32(LEVEL_UP_PLAYER);
    let progression = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_4e10,
        crate::forms::fields::tesdatahandler_member_address_at_878(e, crate::word_as(player))
    )
    .addr();
    if (engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_51f0,
        crate::ai::methods::character_progression_q_ready_to_level_up(
            e,
            crate::word_as(progression)
        )
    ) != 0)
    {
        let player = e.mem.u32(LEVEL_UP_PLAYER);
        engine_core::typed_call!(crate::ai::FAMILY, 0x008c_3c40, crate::ai::actor_update::update_magic(e, crate::word_as(player), true, false); words player, 1u32, 0u32);
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_f4e0,
        crate::interface::stats_menu::stats_menu_update_player_name(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_f5d0,
        crate::interface::stats_menu::stats_menu_update_player_title(e)
    );
    let me = e.mem.u32(LEVEL_UP_MENU_ME);
    let root = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, me)
    );
    component_set_int(e, root, ARGUMENT, 1);
    let me = e.mem.u32(LEVEL_UP_MENU_ME);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(me))
    );
    e.mem.set_u32(LEVEL_UP_MENU_ME, 0);
}

// Typed from 00786200
pub fn level_up_menu_reset_perks_func(e: &mut Engine, tile: u32, _unused_1: u32) {
    const UT_SELECTED: u32 = 0x011d_9fe0;
    const LEVEL_UP_MENU_ME: u32 = 0x011d_9fdc;
    let selected = e.mem.u32(UT_SELECTED);
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(selected))
    ) {
        return;
    }
    let selected = e.mem.u32(UT_SELECTED);
    component_set_int(e, tile, selected, 0);
    let me = e.mem.u32(LEVEL_UP_MENU_ME);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007867a0, crate::interface::menu_selection::advancement_apply_perk_effects(e, crate::word_as(Ptr::<()>::new(me)), crate::word_as(tile)); registers Ptr::<()>::new(me), tile);
}

// Typed from 00786570
pub fn levelupmenu_for_each(e: &mut Engine, tile: u32, perk: u32) {
    const UT_SELECTED: u32 = 0x011d_9fe0;
    const LEVEL_UP_PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x498;
    let selected = e.mem.u32(UT_SELECTED);
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(selected))
    ) {
        return;
    }
    let rank = component_perk_rank(e, perk);
    let player = e.mem.u32(LEVEL_UP_PLAYER);
    e.vcall(player, SLOT, &args![perk, rank.wrapping_add(1), 0u32]);
}

// Typed from 007869e0
pub fn levelupmenu_query_flag_test(e: &mut Engine, this: Ptr, value: i32) -> u8 {
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 0x200;
    let first = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_3e60, crate::dispatch::forward::effectitem_forward(e, crate::word_as(this), crate::word_as(ARGUMENT)); registers this, ARGUMENT).u8();
    let mut second = 0u8;
    if value != (-1) {
        second = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6d70, crate::magic::effect_item_list::value_has_flag(e, crate::word_as(value), crate::word_as(ARGUMENT_2)); registers value, ARGUMENT_2).u8();
    }
    if ((first == 0) || (second != 0)) && ((first != 0) || (second == 0)) {
        0
    } else {
        1
    }
}

// Typed from 007883b0
pub fn levelupmenu_construct(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    const I_RESERVED_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    e.mem.set_u32(this.byte_add(P_BUFFER).addr(), 0);
    e.mem.set_u32(this.byte_add(I_SIZE).addr(), 0);
    e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), 0);
    let mut reserve = reserve;
    if size > reserve {
        reserve = size;
    }
    if reserve > 0 {
        let buffer = e.vcall(this.addr(), SLOT, &args![reserve]).u32();
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
        e.mem
            .set_u32(this.byte_add(I_RESERVED_SIZE).addr(), reserve);
    }
    if size > 0 {
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_8260,
            crate::interface::framed::levelupmenu_invoke_placement_new(
                e,
                crate::word_as(this),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
    }
}

// Typed from 0078aec0
pub fn loadingmenu_invoke_skip_test(e: &mut Engine, this: Ptr) {
    const SKIP_OWNER: u32 = 0x011d_df38;
    const SLOT_SCALED: u32 = 0x50;
    const TIP_SCALE: u32 = 0x011d_a16c;
    const ARGUMENT: u32 = 0x1004;
    const TIP_VALUE: u32 = 0x011d_a170;
    const ARGUMENT_2: u32 = 0x1005;
    const TIP_TEXT_OWNER: u32 = 0x011d_a168;
    const SETTING_TIP_FALLBACK: u32 = 0x011d_1f8c;
    const SLOT_STATUS_TEXT: u32 = 0x34;
    const ARGUMENT_3: u32 = 0xfc4;
    const SETTING_TEXT_60: u32 = 0x011d_40f0;
    const SLOT_TEXT_60: u32 = 0x60;
    const SETTING_TEXT_64: u32 = 0x011d_2358;
    const SLOT_TEXT_64: u32 = 0x64;
    let owner = e.mem.u32(SKIP_OWNER);
    if (owner == 0)
        || (!engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(owner))
        ))
    {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_d670,
            crate::interface::operations::loadingmenu_initialize_globals_2(e)
        );
    }
    let scaled = e.mem.u32(this.addr() + SLOT_SCALED);
    let scale = e.mem.f32(TIP_SCALE);
    component_set_tile_value(e, scaled, ARGUMENT, scale, 1);
    let value = e.mem.u32(TIP_VALUE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(scaled),
            crate::word_as(ARGUMENT_2),
            crate::word_as(value)
        )
    );
    let text_owner = e.mem.u32(TIP_TEXT_OWNER);
    let text = if text_owner != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_c330,
            crate::forms::methods::bgsquestobjective_get_c_display_text(
                e,
                crate::word_as(text_owner)
            )
        )
    } else {
        component_setting_string(e, SETTING_TIP_FALLBACK)
    };
    let status = e.mem.u32(this.addr() + SLOT_STATUS_TEXT);
    component_set_tile_string(e, status, ARGUMENT_3, text, 1);
    let text = component_setting_string(e, SETTING_TEXT_60);
    let label = e.mem.u32(this.addr() + SLOT_TEXT_60);
    component_set_tile_string(e, label, ARGUMENT_3, text, 1);
    let text = component_setting_string(e, SETTING_TEXT_64);
    let label = e.mem.u32(this.addr() + SLOT_TEXT_64);
    component_set_tile_string(e, label, ARGUMENT_3, text, 1);
}

// Typed from 0078afa0
pub fn loadingmenu_invoke_argument(e: &mut Engine, this: Ptr, value: u8) {
    const ARGUMENT: u32 = 6;
    component_set_flag(e, this, ARGUMENT, value);
}

// Typed from 00795780
pub fn lovetestermenu_set_menu_instance(e: &mut Engine, button: u32) {
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    const FIELD_208: u32 = 0x208;
    const FIELD_C: u32 = 0xc;
    let slot = e.mem.u32(MENU_INSTANCE) + FIELD_208;
    let texture = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    );
    let image = e.mem.u32(button + FIELD_C);
    component_show_texture(e, image, texture);
}

// Typed from 007a8850
pub fn messagemenu_message_menu_entry(e: &mut Engine, this: Ptr) -> Ptr {
    const STR_MESSAGE_TEXT: u32 = 0xc;
    const STR_BUTTONS_TEXT: u32 = 0x14;
    const STR_HOTKEYS: u32 = 0x20;
    const STR_AUDIO_OVERRIDE: u32 = 0x30;
    const STR_TITLE: u32 = 8;
    const C_FIRST_BUTTON_RESULT: u32 = 0x1c;
    const FP_RESULT_CALLBACK: u32 = 0x28;
    const I_WARNING_CONTEXT: u32 = 0x2c;
    const B_IS_MODAL: u32 = 0x38;
    const I_X_POS_OVERRIDE: u32 = 0x3c;
    const I_Y_POS_OVERRIDE: u32 = 0x40;
    const F_MILLISECONDS_VISIBLE: u32 = 0x44;
    const BACKGROUND_FILL_ALPHA_NAME: u32 = 0x0106_efe0;
    const F_BACKGROUND_TEXTURE_OPACITY: u32 = 0x48;
    const UI_WIDTH_OVERRIDE: u32 = 0x4c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(
            e,
            crate::word_as(this.byte_add(STR_MESSAGE_TEXT))
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(
            e,
            crate::word_as(this.byte_add(STR_BUTTONS_TEXT))
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(
            e,
            crate::word_as(this.byte_add(STR_HOTKEYS))
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(
            e,
            crate::word_as(this.byte_add(STR_AUDIO_OVERRIDE))
        )
    );
    e.mem
        .set_u32(this.byte_add(STR_TITLE).addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_u8(this.byte_add(C_FIRST_BUTTON_RESULT).addr(), 0);
    e.mem.set_u32(this.byte_add(FP_RESULT_CALLBACK).addr(), 0);
    e.mem.set_u32(this.byte_add(I_WARNING_CONTEXT).addr(), 0);
    e.mem.set_u8(this.byte_add(B_IS_MODAL).addr(), 1);
    e.mem.set_i32(this.byte_add(I_X_POS_OVERRIDE).addr(), -1);
    e.mem.set_i32(this.byte_add(I_Y_POS_OVERRIDE).addr(), -1);
    e.mem
        .set_f32(this.byte_add(F_MILLISECONDS_VISIBLE).addr(), 0.0f32);
    let id = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(BACKGROUND_FILL_ALPHA_NAME))
        )
        .to_ne_bytes(),
    );
    let singleton = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    let root = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d400,
        crate::forms::fields::read_u32_at_a0(e, crate::word_as(singleton))
    );
    let opacity = component_get_float(e, root, id);
    e.mem
        .set_f32(this.byte_add(F_BACKGROUND_TEXTURE_OPACITY).addr(), opacity);
    e.mem.set_u32(this.byte_add(UI_WIDTH_OVERRIDE).addr(), 0);
    this
}

// Typed from 007a8df0
pub fn message_menu_close(e: &mut Engine) {
    const MESSAGE_MENU: u32 = 0x011d_a4f0;
    const TRAIT_FADE: u32 = 0x1772;
    if e.mem.u32(MESSAGE_MENU) == 0 {
        return;
    }
    let me = e.mem.u32(MESSAGE_MENU);
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, me)
    );
    component_set_int_2(e, tile, TRAIT_FADE, 1);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_7ad0,
        crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
    ) != 0
    {
        let me = e.mem.u32(MESSAGE_MENU);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_d9e0,
            crate::dispatch::menu_archive::hide_now(e, crate::word_as(me))
        );
    } else {
        let me = e.mem.u32(MESSAGE_MENU);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_d910,
            crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(me))
        );
    }
    if (engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_50d0,
        crate::interface::interface_cpp::interface_in_dialog(e)
    ) != 0)
        && (!engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4040,
            crate::cell_refs::operations::interface_manager_read_global(e)
        ))
    {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_5110, crate::interface::interface_cpp::interface_set_dialog_pause(e, 0u8); words 0u32);
    }
}

// Typed from 007a92a0
pub fn messagemenu_read_global_entry_list(e: &mut Engine) -> Ptr {
    const ENTRY_LIST: u32 = 0x011d_a53c;
    const START_INDEX: u32 = 0x011d_a4f4;
    let mut entry = 0u32;
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, ENTRY_LIST)
    );
    if e.mem.u32(START_INDEX) < count {
        let index = e.mem.u32(START_INDEX);
        let element = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, ENTRY_LIST, index)
        );
        entry = e.mem.u32(element);
    }
    Ptr::<()>::new(entry)
}

// Typed from 007ab0a0
pub fn messagemenu_query_std_string_inside(
    e: &mut Engine,
    this: u32,
    pos: u32,
    count: u32,
    text: u32,
    length: u32,
) -> u32 {
    const FIELD_14: u32 = 0x14;
    const NPOS: u32 = 0x0101_73f0;
    const FIELD_18: u32 = 0x18;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_ab90,
        crate::forms::debug_string::string_holds(e, crate::word_as(this), crate::word_as(text))
    ) {
        let base = component_data_of(e, this);
        return e
            .call(
                0x007a_b250,
                &args![this, pos, count, this, text.wrapping_sub(base), length],
            )
            .u32();
    }
    let mut count = count;
    if e.mem.u32(this + FIELD_14) < pos {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_30e8,
            crate::dispatch::unplaced_b_g4_c::fn_00ec30e8(e)
        );
    }
    if e.mem.u32(this + FIELD_14).wrapping_sub(pos) < count {
        count = e.mem.u32(this + FIELD_14).wrapping_sub(pos);
    }
    let room = e.mem.u32(NPOS).wrapping_sub(length);
    if room <= e.mem.u32(this + FIELD_14).wrapping_sub(count) {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_30b0,
            crate::dispatch::unplaced_b_g4_c::fn_00ec30b0(e)
        );
    }
    let tail = e
        .mem
        .u32(this + FIELD_14)
        .wrapping_sub(count)
        .wrapping_sub(pos);
    if length < count {
        let capacity = e.mem.u32(this + FIELD_18);
        let base = component_data_of(e, this);
        let source = base.wrapping_add(pos).wrapping_add(count);
        let base = component_data_of(e, this);
        let destination = base.wrapping_add(pos).wrapping_add(length);
        let size = capacity.wrapping_sub(pos).wrapping_sub(length);
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x0044_d580,
            crate::lockfree::library::traits_move_s(
                e,
                crate::word_as(this),
                crate::word_as(destination),
                crate::word_as(size),
                crate::word_as(source),
                crate::word_as(tail)
            )
        );
    }
    if (length > 0) || (count > 0) {
        let new_size = e
            .mem
            .u32(this + FIELD_14)
            .wrapping_add(length)
            .wrapping_sub(count);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a8d0, crate::forms::debug_string::grow_storage(e, crate::word_as(this), crate::word_as(new_size), false); words this, new_size, 0u32)
        {
            if count < length {
                let base = component_data_of(e, this);
                let source = base.wrapping_add(pos).wrapping_add(count);
                let capacity = e.mem.u32(this + FIELD_18);
                let size = capacity.wrapping_sub(pos).wrapping_sub(length);
                let base = component_data_of(e, this);
                let destination = base.wrapping_add(pos).wrapping_add(length);
                engine_core::typed_call!(
                    crate::lockfree::FAMILY,
                    0x0044_d580,
                    crate::lockfree::library::traits_move_s(
                        e,
                        crate::word_as(this),
                        crate::word_as(destination),
                        crate::word_as(size),
                        crate::word_as(source),
                        crate::word_as(tail)
                    )
                );
            }
            let capacity = e.mem.u32(this + FIELD_18);
            let base = component_data_of(e, this);
            let destination = base.wrapping_add(pos);
            engine_core::typed_call!(
                crate::lockfree::FAMILY,
                0x0044_ccd0,
                crate::lockfree::library::traits_copy_s(
                    e,
                    crate::word_as(destination),
                    crate::word_as(capacity.wrapping_sub(pos)),
                    crate::word_as(text),
                    crate::word_as(length)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a880,
                crate::forms::debug_string::end_string_at(
                    e,
                    crate::word_as(this),
                    crate::word_as(new_size)
                )
            );
        }
    }
    this
}

// Typed from 007ae1b0
pub fn race_sex_menu_do_down_click(e: &mut Engine, this: Ptr, button: i32, tile: u32) {
    const LIMIT: i32 = 0x69;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_BC: u32 = 0xbc;
    const FIELD_B8: u32 = 0xb8;
    let base = this.addr();
    if button != 1 {
        if button != LIMIT {
            return;
        }
        e.mem.set_u32(base + FIELD_C0, tile);
        let tile_word = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0045_cd60,
            engine_core::typed::leaf::word_at_28(e, tile)
        );
        let list_index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_cc00,
            crate::interface::stats_menu::fn_007dcc00(e, crate::word_as(this))
        ))
        .u32();
        let list = component_option_list(e, base, list_index);
        let option = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007b_41c0,
            crate::interface::control::racesexmenu_update_list_advance(
                e,
                crate::word_as(list),
                crate::word_as(tile_word)
            )
        );
        e.mem.set_u32(base + FIELD_C4, option);
        let value = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007b_3740,
            crate::interface::control::menu_option_get_value(
                e,
                crate::word_as(Ptr::<()>::new(option))
            )
        );
        e.mem.set_i32(base + FIELD_BC, value);
    }
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    let x = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_97f0,
        crate::interface::hacking_menu::fn_007697f0(e, crate::word_as(interface))
    ))
    .f32();
    e.mem.set_f32(base + FIELD_B8, x);
}

// Typed from 007b4180
pub fn racesexmenu_invoke_in_order(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr()) == 0 {
        return;
    }
    component_set_selected_trait(e, this, 1.0f32);
}

// Typed from 007b51f0
pub fn race_sex_menu_randomize(e: &mut Engine) {
    const RACE_SEX_MENU_ME: u32 = 0x011d_a634;
    const ARGUMENT: u32 = 7;
    const FIELD_D8: u32 = 0xd8;
    const ARGUMENT_2: u32 = 8;
    const ARGUMENT_3: u32 = 9;
    let me = e.mem.u32(RACE_SEX_MENU_ME);
    if me == 0 {
        return;
    }
    if (i8::from_ne_bytes(
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_3fa0,
            crate::interface::interface_cpp::interface_get_message_menu_result(e)
        )
        .to_ne_bytes(),
    ) != 1)
        && (!e
            .call(0x007a_dc30, &args![Ptr::<()>::new(me), ARGUMENT])
            .bool())
    {
        return;
    }
    let me = e.mem.u32(RACE_SEX_MENU_ME);
    let player_base = e.mem.u32(me + FIELD_D8);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_1830,
        crate::forms::actor_inventory::randomize_npc_face(
            e,
            crate::word_as(player_base),
            1u8,
            0u8,
            1u8
        )
    );
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(me), crate::word_as(ARGUMENT), true); words me, ARGUMENT, true);
    component_refresh_face_of_open_menu(e);
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_25a0,
        crate::interface::lanes::racesexmenu_clear(e, crate::word_as(me))
    );
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(me), crate::word_as(ARGUMENT_2), false); words me, ARGUMENT_2, false);
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(me), crate::word_as(ARGUMENT_3), false); words me, ARGUMENT_3, false);
}

// Typed from 007c2420
pub fn slotmachinemenu_initialize_globals(e: &mut Engine) {
    const SLOT_MENU: u32 = 0x011d_a9a4;
    const E_SLOT_STATE: u32 = 0x28;
    const VALUE: i32 = 7;
    const CURSOR_FADE: u32 = 0x0102_3cd8;
    let menu = e.mem.u32(SLOT_MENU);
    if menu == 0 {
        return;
    }
    e.mem.set_i32(
        ((Ptr::<()>::new(menu)).byte_add(E_SLOT_STATE)).addr(),
        VALUE,
    );
    let fade = engine_core::x87::x87_quiet_bits(e.mem.u32(CURSOR_FADE));
    component_set_cursor_fade(e, fade);
}

// Typed from 007c6c50
pub fn special_book_menu_do_key(e: &mut Engine, this: Ptr, key: u32) -> bool {
    const LIMIT: u32 = 0x8000_0001;
    const LIMIT_2: u32 = 0x8000_0002;
    const SLOT: u32 = 0xc;
    const LIMIT_3: u32 = 0x8000_0003;
    const LIMIT_4: u32 = 0x8000_0004;
    const FIELD_3: u32 = 3;
    const SLOT_2: u32 = 0x38;
    let base = this.addr();
    let mut handled = false;
    if (key == LIMIT) || (key == LIMIT_2) {
        e.vcall(base, SLOT, &args![u32::from(key == LIMIT), 0u32]);
        handled = true;
    }
    if (key == LIMIT_3) || (key == LIMIT_4) {
        let button = u32::from(key != LIMIT_3) + FIELD_3;
        e.vcall(base, SLOT_2, &args![button, 1.0f32.to_bits()]);
        handled = true;
    }
    handled
}

// Typed from 007ca860
pub fn specialbookmenu_set_special_book_menu(e: &mut Engine, item: u32) {
    const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
    const FIELD_1C0: u32 = 0x1c0;
    const FIELD_C: u32 = 0xc;
    let image = {
        let slot = e.mem.u32(SPECIAL_BOOK_MENU) + FIELD_1C0;
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, slot)
        )
    };
    let property = e.mem.u32(item + FIELD_C);
    component_show_texture_2(e, property, image);
}

// Typed from 007ca8a0
pub fn specialbookmenu_set_special_book_menu_2(e: &mut Engine, item: u32) {
    const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
    const FIELD_1C4: u32 = 0x1c4;
    const FIELD_C: u32 = 0xc;
    let image = {
        let slot = e.mem.u32(SPECIAL_BOOK_MENU) + FIELD_1C4;
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, slot)
        )
    };
    let property = e.mem.u32(item + FIELD_C);
    component_show_texture_2(e, property, image);
}

// Typed from 007cabb0
pub fn specialbookmenu_invoke_in_order(e: &mut Engine, _unused_1: u32) {
    component_turn_from_button(e, 1);
}

// Typed from 007cabf0
pub fn specialbookmenu_invoke_in_order_2(e: &mut Engine, _unused_1: u32) {
    component_turn_from_button(e, 0);
}

// Typed from 007cf5e0
pub fn start_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    button: i32,
    _unused_1: u32,
) -> bool {
    const LIMIT: i32 = 0xa;
    const RECORD: u32 = 0x0400_0000;
    const FIELD_3C: u32 = 0x3c;
    const TRAIT_TARGET: u32 = 0xfaf;
    const TICK_CREATED: u32 = 0x011d_aab4;
    const LIMIT_2: u32 = 0x1f4;
    const ARGUMENT: u32 = 0xa;
    if button != LIMIT {
        return false;
    }
    if component_menu_flag(e, this, RECORD) {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(this), crate::word_as(RECORD), 0u8); words this, RECORD, 0u32);
        return true;
    }
    let target = e.mem.u32(this.addr() + FIELD_3C);
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(target), crate::word_as(TRAIT_TARGET))
    ) {
        let now = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        );
        if now.wrapping_sub(e.mem.u32(TICK_CREATED)) > LIMIT_2 {
            engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::interface_manager_singleton(e)
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_7de0,
                crate::interface::operations::interface_manager_clear_menu_button(
                    e,
                    crate::word_as(ARGUMENT)
                )
            );
            engine_core::typed_call!(crate::interface::FAMILY, 0x007d0e40, crate::interface::menu_selection::start_choose_back(e); registers );
            let now = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            );
            e.mem.set_u32(TICK_CREATED, now);
            return true;
        }
    }
    false
}

// Typed from 007cf8e0
pub fn start_menu_do_leave(e: &mut Engine, this: Ptr, code: i32, tile: Ptr) {
    const LIMIT: i32 = 0x64;
    const LIMIT_2: i32 = 0x65;
    const FIELD_4: u32 = 4;
    const TRAIT_BRIGHTNESS: u32 = 0xff5;
    const FIELD_174: u32 = 0x174;
    const FIELD_6C: u32 = 0x6c;
    const TRAIT_VISIBLE: u32 = 0xfa3;
    let arrow = (code == LIMIT) || (code == LIMIT_2);
    if (!tile.is_null()) && arrow {
        let menu_tile = e.mem.u32(this.addr() + FIELD_4);
        let brightness = component_tile_value(e, Ptr::<()>::new(menu_tile), TRAIT_BRIGHTNESS);
        component_set_tile_value_2(e, tile, TRAIT_BRIGHTNESS, brightness, 1);
    }
    if (!engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )) && engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_42f0,
        crate::interface::menu_manager_p2::fn_007242f0(
            e,
            crate::word_as(this.byte_add(FIELD_174)),
            crate::word_as(tile)
        )
    ) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_4df0,
            crate::interface::startmenu_p2::start_menu_update_highlighted_save_game_info(
                e,
                crate::word_as(this)
            )
        );
    }
    let brightness_tile = e.mem.u32(this.addr() + FIELD_6C);
    if (!arrow) && (brightness_tile != 0) {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(brightness_tile),
                crate::word_as(TRAIT_VISIBLE),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 007cfd60
pub fn start_menu_do_key(e: &mut Engine, this: Ptr, _unused_1: u32) -> bool {
    const LOADING_MENU: u32 = 0x011d_a0c0;
    const ARGUMENT: u32 = 0x0008_0000;
    let loading = e.mem.u32(LOADING_MENU);
    (component_menu_flag(e, this, ARGUMENT) && (loading != 0))
        && engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_aa90,
            crate::interface::lanes::loadingmenu_clear(e, crate::word_as(loading))
        )
}

// Typed from 007d0440
pub fn startmenu_read_global(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const SETTING_CONTINUE: u32 = 0x011d_2be0;
    const ARGUMENT: u32 = 0x100;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_edf0,
        crate::dispatch::xui::xui_up(e)
    ) {
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        component_set_label(e, menu, SETTING_CONTINUE);
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        component_request(e, menu, ARGUMENT, 0);
    } else {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007ce7a0, crate::interface::menu_selection::start_close(e, crate::word_as(1u8)); registers 1u8);
    }
}

// Typed from 007d0490
pub fn startmenu_read_global_2(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const SETTING_LOAD: u32 = 0x011d_3b50;
    const ARGUMENT: u32 = 0x80;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if menu.is_null() {
        return;
    }
    component_set_label(e, menu, SETTING_LOAD);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    component_request(e, menu, ARGUMENT, 0);
}

// Typed from 007d0a10
pub fn startmenu_read_global_3(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const SETTING_BACK: u32 = 0x011d_3984;
    const ARGUMENT: u32 = 0x2000;
    const ARGUMENT_2: u32 = 3;
    const ARGUMENT_3: u32 = 0x1000;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if menu.is_null() {
        return;
    }
    component_set_label(e, menu, SETTING_BACK);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4040,
        crate::cell_refs::operations::interface_manager_read_global(e)
    ) {
        component_request(e, menu, ARGUMENT, ARGUMENT_2);
    } else {
        component_request(e, menu, ARGUMENT_3, 1);
    }
}

// Typed from 007d0c50
pub fn startmenu_read_global_4(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: u32 = 0x1000;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if menu.is_null() {
        return;
    }
    component_fade(e, menu, ARGUMENT, 0);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), crate::word_as(ARGUMENT_2), 1u8); words menu, ARGUMENT_2, 1u32);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if !engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_6030,
        crate::interface::components::startmenu_test_interface_active(e, crate::word_as(menu))
    ) {
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_6160,
            crate::interface::startmenu_p2::fn_007d6160(e, crate::word_as(menu))
        );
    }
}

// Typed from 007d0cb0
pub fn startmenu_read_global_5(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const ARGUMENT: u32 = 0x1000;
    const SETTING_REMAP_TEXT: u32 = 0x011d_4b1c;
    const FIELD_68: u32 = 0x68;
    const TRAIT_STRING: u32 = 0xfc4;
    const TRAIT_VISIBLE: u32 = 0xfa3;
    const I_REMAP_DEVICE: u32 = 0x1c8;
    const LIMIT: u32 = 3;
    const FIELD_3C: u32 = 0x3c;
    const TRAIT_TARGET: u32 = 0xfaf;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if menu.is_null() || (!component_menu_flag(e, menu, ARGUMENT)) {
        return;
    }
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_REMAP_TEXT))
    );
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    let tile = e.mem.u32(menu.addr() + FIELD_68);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING), crate::word_as(text), 1u8); words tile, TRAIT_STRING, text, 1u32);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    let tile = e.mem.u32(menu.addr() + FIELD_68);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_VISIBLE),
            crate::word_as(1u32)
        )
    );
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        if e.mem.u32(menu.byte_add(I_REMAP_DEVICE).addr()) == LIMIT {
            let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
            let tile = e.mem.u32(menu.addr() + FIELD_3C);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_TARGET),
                    crate::word_as(0u32)
                )
            );
        }
    }
}

// Typed from 007d11d0
pub fn startmenu_update_setting_value_slot(e: &mut Engine, option: Ptr) {
    const ARGUMENT: u32 = 0x20;
    const SETTING: u32 = 0x011e_0940;
    const FIELD_14: u32 = 0x14;
    const GLOBAL_OBJECT: u32 = 0x011d_ea3c;
    const ARGUMENT_2: u32 = 2;
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let slot = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(SETTING))
        );
        let value = e.mem.u32(option.addr() + FIELD_14);
        e.mem.set_u32(slot, value);
        let value = e.mem.u32(slot);
        let object = Ptr::<()>::new(e.mem.u32(GLOBAL_OBJECT));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_1240,
            crate::interface::fields::startmenu_write_u32_at_7b8(
                e,
                crate::word_as(object),
                crate::word_as(value)
            )
        );
    } else {
        let object = e.mem.u32(GLOBAL_OBJECT);
        let value = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_e4d0,
            crate::scripts::fields::tesscriptfunctions_read_u32_at_7b8(e, crate::word_as(object))
        );
        component_set_option_words(e, option, value, ARGUMENT_2);
    }
}

// Typed from 007d1260
pub fn startmenu_update_setting_value_slot_2(e: &mut Engine, option: Ptr) {
    const ARGUMENT: u32 = 0x20;
    const SETTING: u32 = 0x011e_087c;
    const FIELD_14: u32 = 0x14;
    const GLOBAL_OBJECT: u32 = 0x011d_ea3c;
    const ARGUMENT_2: u32 = 2;
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let slot = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(SETTING))
        );
        let value = e.mem.u32(option.addr() + FIELD_14);
        e.mem.set_u32(slot, value);
        let value = e.mem.u32(slot);
        let object = Ptr::<()>::new(e.mem.u32(GLOBAL_OBJECT));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_12d0,
            crate::interface::operations::startmenu_invoke_in_order(
                e,
                crate::word_as(object),
                crate::word_as(value)
            )
        );
    } else {
        let object = Ptr::<()>::new(e.mem.u32(GLOBAL_OBJECT));
        let value = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_1340,
            crate::interface::fields::startmenu_read_u32_at_7c0(e, crate::word_as(object))
        );
        component_set_option_words(e, option, value, ARGUMENT_2);
    }
}

// Typed from 007d13a0
pub fn startmenu_update_argument(e: &mut Engine, option: Ptr) {
    const ARGUMENT: u32 = 0x20;
    const FIELD_14: u32 = 0x14;
    const GLOBAL_OBJECT: u32 = 0x011d_ea3c;
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let value = e.mem.u32(option.addr() + FIELD_14);
        let object = Ptr::<()>::new(e.mem.u32(GLOBAL_OBJECT));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_1400,
            crate::interface::methods::startmenu_invoke_set_hardcore(
                e,
                crate::word_as(object),
                crate::word_as(value)
            )
        );
    } else {
        let object = e.mem.u32(GLOBAL_OBJECT);
        let hardcore = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004d_1360,
            crate::game_update::readers::is_hardcore(e, crate::word_as(object))
        );
        component_set_option_words(e, option, u32::from(hardcore), 0);
    }
}

// Typed from 007d1440
pub fn startmenu_update_setting_set_bool(e: &mut Engine, option: Ptr) {
    const ARGUMENT: u32 = 0x20;
    const FIELD_14: u32 = 0x14;
    const SETTING: u32 = 0x011d_8a38;
    const ARGUMENT_2: u32 = 0x40;
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let on = (e.mem.u32(option.addr() + FIELD_14)) == 1;
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_e2d0, crate::cell_refs::operations::renderer_query(e, crate::word_as(SETTING), crate::word_as(u32::from(on))); words SETTING, u32::from(on));
        let value = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_03f0,
            crate::cell_refs::methods::tes_query_setting_value_address_int(
                e,
                crate::word_as(SETTING)
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_14c0,
            crate::interface::methods::startmenu_set_flags_object(
                e,
                crate::word_as(ARGUMENT_2),
                crate::word_as(value)
            )
        );
    } else {
        let on = (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_4af0,
            crate::cell_refs::tes::fn_00454af0(e, crate::word_as(SETTING))
        ) != 0);
        component_set_option_words(e, option, u32::from(on), 1);
    }
}

// Typed from 007d1510
pub fn startmenu_update_setting(e: &mut Engine, option: Ptr) {
    const SETTING: u32 = 0x011d_89f0;
    component_boolean_option_callback(e, option, SETTING, 1);
}

// Typed from 007d1570
pub fn startmenu_update_setting_2(e: &mut Engine, option: Ptr) {
    const SETTING: u32 = 0x011d_8974;
    component_boolean_option_callback(e, option, SETTING, 1);
}

// Typed from 007d15d0
pub fn startmenu_update_setting_3(e: &mut Engine, option: Ptr) {
    const SETTING: u32 = 0x011d_8980;
    component_boolean_option_callback(e, option, SETTING, 1);
}

// Typed from 007d1630
pub fn startmenu_update_setting_4(e: &mut Engine, option: Ptr) {
    const SETTING: u32 = 0x011d_8934;
    component_boolean_option_callback(e, option, SETTING, 1);
}

// Typed from 007d1690
pub fn startmenu_update_setting_5(e: &mut Engine, option: Ptr) {
    const SETTING: u32 = 0x011d_8928;
    component_boolean_option_callback(e, option, SETTING, 0);
}

// Typed from 007d16f0
pub fn startmenu_update_setting_6(e: &mut Engine, option: Ptr) {
    const SETTING: u32 = 0x011d_898c;
    component_boolean_option_callback(e, option, SETTING, 1);
}

// Typed from 007d1b40
pub fn startmenu_update_setting_set_int(e: &mut Engine, option: Ptr) {
    const ARGUMENT: u32 = 0x20;
    const FIELD_14: u32 = 0x14;
    const SETTING: u32 = 0x011c_779c;
    const GLOBAL: u32 = 0x0126_efc4;
    const START_MENU: u32 = 0x011d_aac0;
    const ARGUMENT_2: u32 = 0x0040_0000;
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let value = e.mem.u32(option.addr() + FIELD_14);
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_ce80,
            crate::game_update::tes_settings::set_word_4_through(
                e,
                crate::word_as(SETTING),
                crate::word_as(value)
            )
        );
        let changed = e.mem.u32(GLOBAL) != (e.mem.u32(option.addr() + FIELD_14));
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), crate::word_as(ARGUMENT_2), crate::word_as(u32::from(changed))); words menu, ARGUMENT_2, u32::from(changed));
    } else {
        let value = e.mem.u32(GLOBAL);
        component_set_option_words(e, option, value, 0);
    }
}

// Typed from 007d2e50
pub fn startmenu_update_setting_7(e: &mut Engine, option: Ptr) {
    const SETTING: u32 = 0x011e_0a5c;
    component_boolean_option_callback(e, option, SETTING, 0);
}

// Typed from 007d2fc0
pub fn startmenu_update_interface_manager_getter(e: &mut Engine, option: Ptr) {
    const ARGUMENT: u32 = 0x20;
    const FIELD_14: u32 = 0x14;
    const START_MENU: u32 = 0x011d_aac0;
    const FIELD_1CC: u32 = 0x1cc;
    const FIELD_1D0: u32 = 0x1d0;
    const MAIN_OBJECT: u32 = 0x011d_ea0c;
    const FIELD_18: u32 = 0x18;
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let on = (e.mem.u32(option.addr() + FIELD_14)) == 1;
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::interface_manager_singleton(e)
        );
        engine_core::typed_call!(crate::interface::FAMILY, 0x0071_9740, crate::interface::operations::interfacemanager_invoke_set_renderer_flag(e, crate::word_as(manager), crate::word_as(u32::from(!on))); words manager, u32::from(!on));
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        let tile = e.mem.u32(menu.addr() + FIELD_1CC);
        if tile != 0 {
            let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
            let enabled_trait = e.mem.u32(menu.addr() + FIELD_1D0);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(enabled_trait),
                    crate::word_as(u32::from(on))
                )
            );
        }
    } else {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::interface_manager_singleton(e)
        );
        let value = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007d_30d0,
            crate::dispatch::forward::startmenu_forward_setting_get_bool(e)
        );
        e.mem
            .set_u32(option.addr() + FIELD_14, u32::from(value == 0));
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::interface_manager_singleton(e)
        );
        let value = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007d_30d0,
            crate::dispatch::forward::startmenu_forward_setting_get_bool(e)
        );
        let main = e.mem.u32(MAIN_OBJECT);
        let target = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(main))
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_07b0, crate::cell_refs::fields::tesland_write_u8(e, crate::word_as(target), crate::word_as(u32::from(value))); words target, u32::from(value));
        let main = e.mem.u32(MAIN_OBJECT);
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(main))
        );
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::interface_manager_singleton(e)
        );
        let value = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007d_30d0,
            crate::dispatch::forward::startmenu_forward_setting_get_bool(e)
        );
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d_30b0, crate::interface::methods::startmenu_set_object(e, crate::word_as(u8::from(value == 0))); words u8::from(value == 0));
        e.mem.set_u32(option.addr() + FIELD_18, 1);
    }
}

// Typed from 007d30e0
pub fn startmenu_update_setting_set_bool_2(e: &mut Engine, option: Ptr) {
    const ARGUMENT: u32 = 0x20;
    const FIELD_14: u32 = 0x14;
    const SETTING: u32 = 0x011e_0850;
    const FIELD_18: u32 = 0x18;
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let on = (e.mem.u32(option.addr() + FIELD_14)) == 1;
        let setting = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_e2d0, crate::cell_refs::operations::renderer_query(e, crate::word_as(SETTING), crate::word_as(u32::from(on))); words SETTING, u32::from(on)).addr();
        let value = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_4af0,
            crate::cell_refs::tes::fn_00454af0(e, crate::word_as(setting))
        );
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d_30b0, crate::interface::methods::startmenu_set_object(e, crate::word_as(value)); words value);
    } else {
        let on = (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_4af0,
            crate::cell_refs::tes::fn_00454af0(e, crate::word_as(SETTING))
        ) != 0);
        e.mem.set_u32(option.addr() + FIELD_14, u32::from(on));
        let object = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_5920,
            crate::dispatch::operations::initialize_globals_3(e)
        );
        let flag = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_3170,
            crate::interface::fields::startmenu_read_u8_at_85(
                e,
                crate::word_as(Ptr::<()>::new(object))
            )
        );
        e.mem
            .set_u32(option.addr() + FIELD_18, u32::from(flag != 0));
    }
}

// Typed from 007d3190
pub fn start_menu_confirm_continue(e: &mut Engine) {
    const CALLBACK_OWNER: u32 = 0x011d_e134;
    const SETTING: u32 = 0x011d_1f14;
    const SETTING_2: u32 = 0x011d_48ac;
    let mut empty = component_save_manager_first_node(e) == 0;
    if !empty {
        empty = component_save_manager_first_item(e) == 0;
    }
    if empty {
        let manager = e.mem.u32(CALLBACK_OWNER);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0085_1330,
            crate::save::manager_ops::fn_00851330(e, crate::word_as(manager))
        );
    }
    let mut shown = false;
    if component_save_manager_first_node(e) != 0 {
        let item = component_save_manager_first_item(e);
        if item != 0 {
            let entry = component_save_manager_first_item(e);
            if (engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_6b30,
                crate::save::save_file::is_corrupt(e, crate::word_as(entry))
            ) != 0)
            {
                component_show_save_message(e, SETTING);
            } else {
                engine_core::typed_call!(
                    crate::archives::FAMILY,
                    0x00af_59e0,
                    crate::archives::registry::cleanup_strings_after_startup(e)
                );
                let entry = component_save_manager_first_item(e);
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_67b0,
                    crate::save::misc_small::fn_008467b0(e, crate::word_as(entry))
                );
            }
            shown = true;
        }
    }
    if !shown {
        component_show_save_message(e, SETTING_2);
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d0e40, crate::interface::menu_selection::start_choose_back(e); registers );
}

// Typed from 007d4040
pub fn startmenu_test_list_count(e: &mut Engine, entry: u32) -> bool {
    const START_MENU_INSTANCE: u32 = 0x011d_aac0;
    const FLAG_SAVE_MODE: u32 = 8;
    const LIST_SAVE_LOAD: u32 = 0x174;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
    if menu.is_null() {
        return true;
    }
    if (!component_get_flag(e, menu, FLAG_SAVE_MODE)) && (entry == 0) {
        let count = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_6c40,
            crate::interface::small_units::fn_00726c40(
                e,
                crate::word_as(menu.byte_add(LIST_SAVE_LOAD))
            )
        );
        if count > 1 {
            return true;
        }
    }
    false
}

// Typed from 007d4bc0
pub fn startmenu_invoke_list_count(e: &mut Engine, this: Ptr) {
    const LIST_DOWNLOADS: u32 = 0x144;
    const SETTING: u32 = 0x011d_3ad4;
    const FADE_TARGET_VALUE: u32 = 0x0101_2054;
    const TILE_DLC_CONTAINER: u32 = 0xe;
    const TRAIT_DEFAULT: u32 = 0x8000_0000;
    const TILE_BACK_BUTTON: u32 = 5;
    let downloads = this.byte_add(LIST_DOWNLOADS);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6c40,
        crate::interface::small_units::fn_00726c40(e, crate::word_as(downloads))
    ) == 0
    {
        let text = component_setting_string(e, SETTING);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0076_4430, crate::interface::inventory_dialog::list_box_int_add_item(e, crate::word_as(downloads), crate::word_as(-1), crate::word_as(text), crate::word_as(0u32), crate::word_as(0u32)); registers downloads, -1, text, 0u32, 0u32);
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_7bd0, crate::interface::menu_lists::int_set_enabled(e, downloads, 1u8); words downloads, true);
    let fade_value = e.mem.f32(FADE_TARGET_VALUE);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(this), crate::word_as(TILE_DLC_CONTAINER), true, crate::word_as(TRAIT_DEFAULT), crate::word_as(fade_value)); words this, TILE_DLC_CONTAINER, true, TRAIT_DEFAULT, fade_value);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(this), crate::word_as(TILE_BACK_BUTTON), true, crate::word_as(TRAIT_DEFAULT), crate::word_as(fade_value)); words this, TILE_BACK_BUTTON, true, TRAIT_DEFAULT, fade_value);
}

// Typed from 007d5f50
pub fn start_menu_failed_save_callback_function(e: &mut Engine) {
    const START_MENU_INSTANCE: u32 = 0x011d_aac0;
    const FLAG_MEM_CARD_REMOVED: u32 = 0x0800_0000;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
    component_set_flag_2(e, menu, FLAG_MEM_CARD_REMOVED, false);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_a480,
        crate::interface::framed::messagemenu_initialize_globals(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_4000,
        crate::interface::interface_cpp::interface_close_message_menu(e)
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d0e40, crate::interface::menu_selection::start_choose_back(e); registers );
}

// Typed from 007d6030
pub fn startmenu_test_interface_active(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_1C8: u32 = 0x1c8;
    const LIMIT: i32 = 0xff;
    const LIMIT_2: i32 = 3;
    let selector = e.mem.i32(this.byte_add(FIELD_1C8).addr());
    if selector == LIMIT {
        return false;
    }
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        return selector == LIMIT_2;
    }
    if selector != LIMIT_2 {
        let controls_object = component_controls(e);
        let selector = e.mem.i32(this.byte_add(FIELD_1C8).addr());
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_60b0,
            crate::interface::control::startmenu_query_case(
                e,
                crate::word_as(Ptr::<()>::new(controls_object)),
                crate::word_as(selector)
            )
        ) != 0
        {
            return true;
        }
    }
    false
}

// Typed from 007d6990
pub fn startmenu_invoke_start_menu_instance(e: &mut Engine, argument: u32) {
    const START_MENU_INSTANCE: u32 = 0x011d_aac0;
    const P_DOWNLOADS_OPTION: u32 = 0x1bc;
    if argument != 0 {
        return;
    }
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
    if (!menu.is_null())
        && (!((Ptr::<()>::new(e.mem.u32(menu.byte_add(P_DOWNLOADS_OPTION).addr()))).is_null()))
    {
        component_get_flag(e, menu, 1);
    }
}

// Typed from 007d69d0
pub fn startmenu_read_global_6(e: &mut Engine) {
    const START_MENU_INSTANCE: u32 = 0x011d_aac0;
    const FLAG_SYSUTILSAVECOMPLETE: u32 = 0x800;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
    if !menu.is_null() {
        component_set_flag_2(e, menu, FLAG_SYSUTILSAVECOMPLETE, true);
    }
}

// Typed from 007d6c30
pub fn startmenu_read_global_7(e: &mut Engine) {
    const START_MENU_INSTANCE: u32 = 0x011d_aac0;
    const TRAIT_1009: u32 = 0x1009;
    const FLAG_ACTION_MAPPING: u32 = 0x1000;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
    if menu.is_null() {
        return;
    }
    let active = engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_71d0, crate::game_update::readers::platform_swap(e); registers ).u8();
    let menu_tile = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, menu)
    ));
    component_set_int_3(e, menu_tile, TRAIT_1009, i32::from(active));
    let active = engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_71d0, crate::game_update::readers::platform_swap(e); registers ).u8();
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_30b0, crate::interface::methods::startmenu_set_object(e, crate::word_as(active)); words active);
    if component_get_flag(e, menu, FLAG_ACTION_MAPPING) {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d0e40, crate::interface::menu_selection::start_choose_back(e); registers );
    }
}

// Typed from 007d6d70
pub fn startmenu_read_global_8(e: &mut Engine) {
    const START_MENU_INSTANCE: u32 = 0x011d_aac0;
    const FLAG_RESTART_REQUIRED: u32 = 0x0040_0000;
    const MESSAGE_ICON_SETTING: u32 = 0x011d_38b8;
    const SETTING: u32 = 0x011d_493c;
    const ARGUMENT: u32 = 0x12;
    const SETTING_2: u32 = 0x011d_3138;
    let first = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_d180,
        crate::game_update::tes_settings::renderer_collection(e)
    )
    .addr();
    let first_value = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, first)
    );
    let first = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_d180,
        crate::game_update::tes_settings::renderer_collection(e)
    )
    .addr();
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_01b0,
        crate::scripts::components::tesscriptfunctions_test_setting_step(
            e,
            crate::word_as(first),
            crate::word_as(first_value)
        )
    );
    let second = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_e490,
        crate::forms::operations::ini_pref_setting_collection_read_global(e)
    )
    .addr();
    let second_value = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, second)
    );
    let second = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_e490,
        crate::forms::operations::ini_pref_setting_collection_read_global(e)
    )
    .addr();
    if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_01b0,
        crate::scripts::components::tesscriptfunctions_test_setting_step(
            e,
            crate::word_as(second),
            crate::word_as(second_value)
        )
    ) {
        let controls_object = component_controls(e);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_2e10,
            crate::dispatch::unplaced_b_g2::controls_save_bindings(
                e,
                crate::word_as(controls_object)
            )
        );
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
        if (!menu.is_null()) && component_get_flag(e, menu, FLAG_RESTART_REQUIRED) {
            let icon = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004c_69f0,
                crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    crate::word_as(MESSAGE_ICON_SETTING)
                )
            );
            let text = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004c_69f0,
                crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    crate::word_as(SETTING)
                )
            );
            e.call(
                0x0070_3e80,
                &args![text, 0u32, 0u32, 0u32, 0u32, ARGUMENT, 0.0f32, 0.0f32, icon, 0u32],
            );
            let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
            component_set_flag_2(e, menu, FLAG_RESTART_REQUIRED, false);
        }
    } else {
        let icon = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004c_69f0,
            crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                e,
                crate::word_as(MESSAGE_ICON_SETTING)
            )
        );
        let text = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004c_69f0,
            crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                e,
                crate::word_as(SETTING_2)
            )
        );
        e.call(
            0x0070_3e80,
            &args![text, 0u32, 0u32, 0u32, 0u32, ARGUMENT, 0.0f32, 0.0f32, icon, 0u32],
        );
    }
}

// Typed from 007d6eb0
pub fn list_box_option_ptr_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OPTION_LIST_BOX_VTABLE: u32 = 0x0107_706c;
    component_construct_list_box(e, this, OPTION_LIST_BOX_VTABLE)
}

// Typed from 007d7c60
pub fn list_box_file_entry_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FILE_ENTRY_LIST_BOX_VTABLE: u32 = 0x0107_7094;
    component_construct_list_box(e, this, FILE_ENTRY_LIST_BOX_VTABLE)
}

// Typed from 007d8ee0
pub fn startmenu_query(e: &mut Engine, this: Ptr) -> u32 {
    let count = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_8700,
        crate::interface::menu_lists::file_entry_count_unfiltered(e, this)
    );
    component_list_tile_at(e, this, count.wrapping_sub(1))
}

// Typed from 007da110
pub fn construct(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    const I_RESERVED_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    e.mem.set_u32(this.byte_add(P_BUFFER).addr(), 0);
    e.mem.set_u32(this.byte_add(I_SIZE).addr(), 0);
    e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), 0);
    let mut reserve = reserve;
    if size > reserve {
        reserve = size;
    }
    if reserve > 0 {
        let buffer = e.vcall(this.addr(), SLOT, &args![reserve]).u32();
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
        e.mem
            .set_u32(this.byte_add(I_RESERVED_SIZE).addr(), reserve);
    }
    if size > 0 {
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_a1a0,
            crate::interface::framed::start_menu_invoke_place(
                e,
                crate::word_as(this),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
    }
}

// Typed from 007e8d60
pub fn tutorial_menu_close(e: &mut Engine) {
    const TUTORIAL_MENU: u32 = 0x011d_b088;
    const TRAIT_0X1772: i32 = 0x1772;
    if (Ptr::<()>::new(e.mem.u32(TUTORIAL_MENU))).is_null() {
        return;
    }
    let this = Ptr::<()>::new(e.mem.u32(TUTORIAL_MENU));
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    component_set_trait_from_int(e, tile, TRAIT_0X1772, 1);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_7ad0,
        crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
    ) != 0
    {
        let this = Ptr::<()>::new(e.mem.u32(TUTORIAL_MENU));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_d9e0,
            crate::dispatch::menu_archive::hide_now(e, crate::word_as(this))
        );
    } else {
        let this = Ptr::<()>::new(e.mem.u32(TUTORIAL_MENU));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_d910,
            crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(this))
        );
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d0e40, crate::interface::menu_selection::start_choose_back(e); registers );
}

// Typed from 007e9010
pub fn tutorial_menu_update_prev_next(e: &mut Engine, this: Ptr) {
    const I_CURRENT_PAGE: u32 = 0x48;
    const ARGUMENT: u32 = 0x30;
    const TRAIT_TARGET: i32 = 0xfaf;
    const I_NUM_PAGES: u32 = 0x4c;
    const ARGUMENT_2: u32 = 0x2c;
    let current = e.mem.u32(this.byte_add(I_CURRENT_PAGE).addr());
    let previous = e.mem.u32(this.addr() + ARGUMENT);
    component_set_trait_from_int(e, previous, TRAIT_TARGET, i32::from(current != 0));
    let page_count = e.mem.u32(this.byte_add(I_NUM_PAGES).addr());
    let next = e.mem.u32(this.addr() + ARGUMENT_2);
    component_set_trait_from_int(
        e,
        next,
        TRAIT_TARGET,
        i32::from(current.wrapping_add(1) < page_count),
    );
}

// Typed from 007f4830
pub fn vats_menu_vats_menu_render_template(e: &mut Engine, parent: u32, template: u32) -> u32 {
    const VATS_MENU: u32 = 0x011d_b0d4;
    let menu = e.mem.u32(VATS_MENU);
    if menu == 0 {
        return 0;
    }
    let tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_ddb0,
        crate::dispatch::menu_archive::render_template(
            e,
            crate::word_as(menu),
            crate::word_as(parent),
            crate::word_as(template),
            Ptr::new(0)
        )
    )
    .addr();
    if tile != 0 {
        return tile;
    }
    component_menu_creation_failed(e);
    0
}

// Typed from 007f4890
pub fn vatsmenu_query_tile_from_path(e: &mut Engine, tile: u32, path: u32) -> u32 {
    let found = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_8b20,
        crate::dispatch::tile::find_by_path(e, crate::word_as(tile), crate::word_as(path))
    )
    .addr();
    if found != 0 {
        return found;
    }
    component_menu_creation_failed(e);
    0
}

// Typed from 007f86f0
pub fn fopipboymanager_initialize_stride(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    target: u32,
    rate: u32,
) {
    const STRIDE: u32 = 4;
    const KNOB_TARGETS: u32 = 0x118;
    const KNOB_RATES: u32 = 0x124;
    let at = this.addr().wrapping_add(index.wrapping_mul(STRIDE));
    e.mem.set_u32(
        at.wrapping_add(KNOB_TARGETS),
        engine_core::x87::x87_quiet_bits(target),
    );
    e.mem.set_u32(
        at.wrapping_add(KNOB_RATES),
        engine_core::x87::x87_quiet_bits(rate),
    );
}

// Typed from 007fd620
pub fn forenderedmenuracesex_invoke_offset(e: &mut Engine, this: Ptr, camera: u32) {
    const FIELD_24: u32 = 0x24;
    component_assign_pointer(e, this.addr() + FIELD_24, camera);
}

// Typed from 007fdf10
pub fn ni_pointer_invoke_offset(e: &mut Engine, this: Ptr, accumulator: u32) {
    const FIELD_D4: u32 = 0xd4;
    component_assign_pointer(e, this.addr() + FIELD_D4, accumulator);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_0110, animating_text_force_finish(Ptr)),
        entry!(0x0070_ad30, interfacemanager_destruct()),
        entry!(0x0070_ec20, interfacemanager_set_stride(Ptr, i32, i32)),
        entry!(
            0x0071_33b0,
            interfacemanager_initialize_stride(Ptr, u32, f32, f32, f32)
        ),
        entry!(0x0071_4bb0, interfacemanager_update_render_state(u32)),
        entry!(0x0071_4bd0, interfacemanager_set_render_counter(u32)),
        entry!(0x0071_4c20, interfacemanager_update_render_state_2(u32)),
        entry!(0x0071_4c40, interfacemanager_update_render_state_3(u32)),
        entry!(
            0x0071_5e00,
            interfacemanager_invoke_string_list_set_limit(Ptr, i32, i32)
        ),
        entry!(0x0072_8cd0, recipemenu_query_string_text(u32, u32) -> i32),
        entry!(0x0075_4950, list_box_actor_value_is_selected(Ptr, u32) -> bool),
        entry!(0x0075_7ea0, computers_menu_close()),
        entry!(0x0075_83f0, computers_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
        entry!(0x0075_9470, computersmenu_invoke_note_name_object(Ptr, u32)),
        entry!(0x0075_96a0, computersmenu_invoke_enabled_text(u32, u32)),
        entry!(0x0075_a610, list_box_terminal_menu_item_highlight(Ptr, u32) -> bool),
        entry!(0x0075_ab20, list_box_terminal_menu_item_is_enabled(Ptr) -> bool),
        entry!(0x0075_cfc0, container_menu_first_pass_filter_func(u32) -> bool),
        entry!(0x0076_a540, hacking_menu_transition_to_computers_menu(Ptr)),
        entry!(0x0076_b560, hacking_menu_terminal_io_terminal_io(Ptr)),
        entry!(0x0077_5670, hud_main_menu_hide_subtitle(Ptr)),
        entry!(0x0077_b2a0, hudmainmenu_get_record(Ptr) -> Ptr),
        entry!(0x0077_b2c0, hudmainmenu_get_record_2(Ptr) -> bool),
        entry!(0x0077_f270, hudmainmenu_initialize_globals()),
        entry!(0x0077_f3c0, hud_main_menu_set_gun_scope_visible(u8)),
        entry!(0x0077_f970, hudmainmenu_construct(Ptr) -> Ptr),
        entry!(0x0077_f9a0, hudmainmenu_clear(Ptr)),
        entry!(0x0078_51d0, level_up_menu_close()),
        entry!(0x0078_6200, level_up_menu_reset_perks_func(u32, u32)),
        entry!(0x0078_6570, levelupmenu_for_each(u32, u32)),
        entry!(0x0078_69e0, levelupmenu_query_flag_test(Ptr, i32) -> u8),
        entry!(0x0078_83b0, levelupmenu_construct(Ptr, u32, u32)),
        entry!(0x0078_aec0, loadingmenu_invoke_skip_test(Ptr)),
        entry!(0x0078_afa0, loadingmenu_invoke_argument(Ptr, u8)),
        entry!(0x0079_5780, lovetestermenu_set_menu_instance(u32)),
        entry!(0x007a_8850, messagemenu_message_menu_entry(Ptr) -> Ptr),
        entry!(0x007a_8df0, message_menu_close()),
        entry!(0x007a_92a0, messagemenu_read_global_entry_list() -> Ptr),
        entry!(0x007a_b0a0, messagemenu_query_std_string_inside(u32, u32, u32, u32, u32) -> u32),
        entry!(0x007a_e1b0, race_sex_menu_do_down_click(Ptr, i32, u32)),
        entry!(0x007b_4180, racesexmenu_invoke_in_order(Ptr)),
        entry!(0x007b_51f0, race_sex_menu_randomize()),
        entry!(0x007c_2420, slotmachinemenu_initialize_globals()),
        entry!(0x007c_6c50, special_book_menu_do_key(Ptr, u32) -> bool),
        entry!(0x007c_a860, specialbookmenu_set_special_book_menu(u32)),
        entry!(0x007c_a8a0, specialbookmenu_set_special_book_menu_2(u32)),
        entry!(0x007c_abb0, specialbookmenu_invoke_in_order(u32)),
        entry!(0x007c_abf0, specialbookmenu_invoke_in_order_2(u32)),
        entry!(0x007c_f5e0, start_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
        entry!(0x007c_f8e0, start_menu_do_leave(Ptr, i32, Ptr)),
        entry!(0x007c_fd60, start_menu_do_key(Ptr, u32) -> bool),
        entry!(0x007d_0440, startmenu_read_global()),
        entry!(0x007d_0490, startmenu_read_global_2()),
        entry!(0x007d_0a10, startmenu_read_global_3()),
        entry!(0x007d_0c50, startmenu_read_global_4()),
        entry!(0x007d_0cb0, startmenu_read_global_5()),
        entry!(0x007d_11d0, startmenu_update_setting_value_slot(Ptr)),
        entry!(0x007d_1260, startmenu_update_setting_value_slot_2(Ptr)),
        entry!(0x007d_13a0, startmenu_update_argument(Ptr)),
        entry!(0x007d_1440, startmenu_update_setting_set_bool(Ptr)),
        entry!(0x007d_1510, startmenu_update_setting(Ptr)),
        entry!(0x007d_1570, startmenu_update_setting_2(Ptr)),
        entry!(0x007d_15d0, startmenu_update_setting_3(Ptr)),
        entry!(0x007d_1630, startmenu_update_setting_4(Ptr)),
        entry!(0x007d_1690, startmenu_update_setting_5(Ptr)),
        entry!(0x007d_16f0, startmenu_update_setting_6(Ptr)),
        entry!(0x007d_1b40, startmenu_update_setting_set_int(Ptr)),
        entry!(0x007d_2e50, startmenu_update_setting_7(Ptr)),
        entry!(0x007d_2fc0, startmenu_update_interface_manager_getter(Ptr)),
        entry!(0x007d_30e0, startmenu_update_setting_set_bool_2(Ptr)),
        entry!(0x007d_3190, start_menu_confirm_continue()),
        entry!(0x007d_4040, startmenu_test_list_count(u32) -> bool),
        entry!(0x007d_4bc0, startmenu_invoke_list_count(Ptr)),
        entry!(0x007d_5f50, start_menu_failed_save_callback_function()),
        entry!(0x007d_6030, startmenu_test_interface_active(Ptr) -> bool),
        entry!(0x007d_6990, startmenu_invoke_start_menu_instance(u32)),
        entry!(0x007d_69d0, startmenu_read_global_6()),
        entry!(0x007d_6c30, startmenu_read_global_7()),
        entry!(0x007d_6d70, startmenu_read_global_8()),
        entry!(0x007d_6eb0, list_box_option_ptr_construct(Ptr) -> Ptr),
        entry!(0x007d_7c60, list_box_file_entry_construct(Ptr) -> Ptr),
        entry!(0x007d_8ee0, startmenu_query(Ptr) -> u32),
        entry!(0x007d_a110, construct(Ptr, u32, u32)),
        entry!(0x007e_8d60, tutorial_menu_close()),
        entry!(0x007e_9010, tutorial_menu_update_prev_next(Ptr)),
        entry!(0x007f_4830, vats_menu_vats_menu_render_template(u32, u32) -> u32),
        entry!(0x007f_4890, vatsmenu_query_tile_from_path(u32, u32) -> u32),
        entry!(
            0x007f_86f0,
            fopipboymanager_initialize_stride(Ptr, u32, u32, u32)
        ),
        entry!(0x007f_d620, forenderedmenuracesex_invoke_offset(Ptr, u32)),
        entry!(0x007f_df10, ni_pointer_invoke_offset(Ptr, u32)),
    ]
}
