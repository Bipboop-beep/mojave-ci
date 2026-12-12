//! Object fields and shared component operations.

use engine_core::{args, entry, AbiFn, Engine, Ptr};
fn component_set_float(e: &mut Engine, tile_value: u32, value: f32) {
    e.call(0x00a0_a270, &args![tile_value, value.to_bits(), 1u32]);
}

fn component_show_tiles(e: &mut Engine, this: Ptr) {
    const P_VIS_TRAIT: u32 = 0xc;
    const P_STRING_TRAIT: u32 = 8;
    if (e.mem.u32(this.byte_add(P_VIS_TRAIT).addr()) != 0)
        && (!e.call(0x0070_00d0, &args![this]).bool())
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

fn component_delete_virtual(e: &mut Engine, object: u32) {
    const SLOT: u32 = 0;
    e.vcall(object, SLOT, &args![1u32]);
}

fn component_render_state_counter(e: &mut Engine, counter: u32, count: u32) {
    let value = e.mem.u32(counter).wrapping_sub(count);
    e.mem.set_u32(counter, value);
}

fn component_tile_set_float(e: &mut Engine, tile: u32, trait_id: u32, value: f32) {
    e.call(0x00a0_12d0, &args![tile, trait_id, value, 1u32]);
}

fn component_dynamic_cast(e: &mut Engine, object: u32, target: u32) -> u32 {
    const RTTI_SOURCE: u32 = 0x0118_3028;
    e.call(0x00ec_43fb, &args![object, 0u32, RTTI_SOURCE, target, 0u32])
        .u32()
}

fn component_static_trait(e: &mut Engine, guard: u32, slot: u32) -> u32 {
    const SELECTED_TRAIT_NAME: u32 = 0x0107_1b64;
    let flags = e.mem.u32(guard);
    if (flags & 1) == 0 {
        e.mem.set_u32(guard, flags | 1);
        let id = e.call(0x00a0_0940, &args![SELECTED_TRAIT_NAME, -1]).u32();
        e.mem.set_u32(slot, id);
    }
    e.mem.u32(slot)
}

fn component_word_at_four(e: &mut Engine, object: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, object)
    )
}

fn component_set_int(e: &mut Engine, tile: u32, trait_id: u32, value: u32) {
    e.call(0x0070_0320, &args![tile, trait_id, value]);
}

fn component_is_visible(e: &mut Engine, tile: u32) -> bool {
    e.call(0x00a0_40a0, &args![tile]).bool()
}

fn component_add_user_trait(e: &mut Engine, name: u32) -> u32 {
    e.call(0x00a0_0940, &args![name, u32::MAX]).u32()
}

fn component_tile_enabled(e: &mut Engine, tile: u32) -> bool {
    const ENABLED_TEXT: u32 = 0x0107_0244;
    let id = component_add_user_trait(e, ENABLED_TEXT);
    e.call(0x00a0_1230, &args![tile, id]).bool()
}

fn component_item_type(e: &mut Engine, item: u32) -> u8 {
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, item)
    );
    e.call(0x0040_1170, &args![object]).u8()
}

fn component_delete_object(e: &mut Engine, object: u32) {
    const SLOT: u32 = 0;
    if object != 0 {
        e.vcall(object, SLOT, &args![1u32]);
    }
}

fn component_hud_trait(e: &mut Engine, hud_tile: u32, trait_id: u32, value: u32) {
    e.call(0x0070_0320, &args![hud_tile, trait_id, value]);
}

fn component_for_each(e: &mut Engine, list: u32, callback: u32) {
    const RECORD: u32 = 0x7fff_ffff;
    e.call(0x0073_14c0, &args![list, callback, 0u32, RECORD]);
}

fn component_perk_rank(e: &mut Engine, perk: u32) -> u32 {
    const LEVEL_UP_PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x4a0;
    const MASK: u32 = 0xff;
    let player = e.mem.u32(LEVEL_UP_PLAYER);
    e.vcall(player, SLOT, &args![perk, 0u32]).u32() & MASK
}

fn component_set_tile_value(e: &mut Engine, tile: u32, id: u32, value: f32, flag: u32) {
    e.call(0x00a0_12d0, &args![tile, id, value, flag]);
}

fn component_setting_string(e: &mut Engine, setting: u32) -> u32 {
    e.call(0x0040_3df0, &args![setting]).u32()
}

fn component_set_tile_string(e: &mut Engine, tile: u32, id: u32, text: u32, flag: u32) {
    e.call(0x00a0_1350, &args![tile, id, text, flag]);
}

fn component_set_flag(e: &mut Engine, this: Ptr, bit: u32, value: u8) {
    e.call(0x0045_8080, &args![this, bit, value]);
}

fn component_show_texture(e: &mut Engine, property: u32, texture: u32) {
    const SLOT: u32 = 0xf0;
    e.vcall(property, SLOT, &args![0u32, 0u32, texture]);
}

fn component_get_float(e: &mut Engine, tile: u32, id: u32) -> f32 {
    e.call(0x00a0_11b0, &args![tile, id]).f32()
}

fn component_set_int_2(e: &mut Engine, tile: u32, id: u32, value: u32) {
    e.call(0x0070_0320, &args![tile, id, value]);
}

fn component_data_of(e: &mut Engine, string: u32) -> u32 {
    e.call(0x0044_a970, &args![string]).u32()
}

fn component_option_list(e: &mut Engine, base: u32, index: u32) -> u32 {
    const STEP: u32 = 0x28;
    const STRIDE: u32 = 4;
    e.mem.u32(
        base.wrapping_add(STEP)
            .wrapping_add(index.wrapping_mul(STRIDE)),
    )
}

fn component_set_selected_trait(e: &mut Engine, this: Ptr, value: f32) {
    const SELECTED_TRAIT_NAME: u32 = 0x0107_1b64;
    let trait_id = e
        .call(0x00a0_0940, &args![SELECTED_TRAIT_NAME, u32::MAX])
        .u32();
    let tile = e.mem.u32(this.addr());
    e.call(0x00a0_12d0, &args![tile, trait_id, value, 1u32]);
}

fn component_refresh_face_of_open_menu(e: &mut Engine) {
    const RACE_SEX_MENU_ME: u32 = 0x011d_a634;
    const ARGUMENT_2: u32 = 0x22;
    const ARGUMENT_2_2: u32 = 0x23;
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    e.call(0x007b_18f0, &args![me, ARGUMENT_2]);
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    e.call(0x007b_18f0, &args![me, ARGUMENT_2_2]);
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    e.call(0x007b_1e70, &args![me, true, true, false]);
}

fn component_set_cursor_fade(e: &mut Engine, value: u32) {
    const ARGUMENT: u32 = 0xfa9;
    let interface = e.call(0x004b_7210, &args![]).u32();
    let cursor = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0045_cd60,
        engine_core::typed::leaf::word_at_28(e, interface)
    );
    e.call(0x00a0_12d0, &args![cursor, ARGUMENT, value, 1u32]);
}

fn component_show_texture_2(e: &mut Engine, node: u32, texture: u32) {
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
        e.call(0x007c_9dc0, &args![book_menu, forward]);
        let book_menu = Ptr::<()>::new(e.mem.u32(SPECIAL_BOOK_MENU));
        e.call(0x007c_acd0, &args![book_menu]);
    }
}

fn component_menu_flag(e: &mut Engine, menu: Ptr, flag: u32) -> bool {
    e.call(0x004a_4080, &args![menu, flag]).bool()
}

fn component_tile_value(e: &mut Engine, tile: Ptr, id: u32) -> f32 {
    e.call(0x00a0_11b0, &args![tile, id]).f32()
}

fn component_set_tile_value_2(e: &mut Engine, tile: Ptr, id: u32, value: f32, flag: u32) {
    e.call(0x00a0_12d0, &args![tile, id, value, flag]);
}

fn component_set_label(e: &mut Engine, menu: Ptr, setting: u32) {
    const FIELD_48: u32 = 0x48;
    const TRAIT_STRING: u32 = 0xfc4;
    let text = e.call(0x0040_3df0, &args![setting]).u32();
    let tile = e.mem.u32(menu.addr() + FIELD_48);
    e.call(0x00a0_1350, &args![tile, TRAIT_STRING, text, 1u32]);
}

fn component_request(e: &mut Engine, menu: Ptr, bits: u32, value: u32) {
    e.call(0x007d_48a0, &args![menu, bits, value]);
}

fn component_fade(e: &mut Engine, menu: Ptr, kind: u32, flag: u32) {
    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
    const RECORD: u32 = 0x8000_0000;
    let minus_one = e.mem.f32(FLOAT_MINUS_ONE);
    e.call(0x007d_61e0, &args![menu, kind, flag, RECORD, minus_one]);
}

fn component_menu_exists_with_flag(e: &mut Engine, bits: u32) -> bool {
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
        e.call(0x004d_e2d0, &args![setting, u32::from(on)]);
    } else {
        let on = e.call(0x0045_4af0, &args![setting]).bool();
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
    let text = e.call(0x0040_3df0, &args![SETTING_BINDING_TEXT]).u32();
    let title = e.call(0x0040_3df0, &args![title_setting]).u32();
    e.call(
        0x0070_3e80,
        &args![title, 0u32, 0u32, 0u32, 0u32, ARGUMENT, 0.0f32, 0.0f32, text, 0u32],
    );
}

fn component_get_flag(e: &mut Engine, menu: Ptr, mask: u32) -> bool {
    e.call(0x004a_4080, &args![menu, mask]).bool()
}

fn component_setting_text(e: &mut Engine, setting: u32) -> u32 {
    e.call(0x0040_3df0, &args![setting]).u32()
}

fn component_set_flag_2(e: &mut Engine, menu: Ptr, mask: u32, on: bool) {
    e.call(0x0075_f6f0, &args![menu, mask, on]);
}

fn component_controls(e: &mut Engine) -> u32 {
    const CONTROLS_OWNER: u32 = 0x011d_ea0c;
    let owner = e.mem.u32(CONTROLS_OWNER);
    e.call(0x0087_7720, &args![owner]).u32()
}

fn component_set_int_3(e: &mut Engine, tile: Ptr, trait_id: u32, value: i32) {
    e.call(0x0070_0320, &args![tile, trait_id, value]);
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
    e.call(0x0072_40c0, &args![this]);
    e.call(0x0096_a2d0, &args![this.byte_add(FIELD_4)]);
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
    e.call(0x007a_1950, &args![this, 0u32, 1u32]);
    e.call(0x0072_1130, &args![this]);
    this
}

fn component_list_tile_at(e: &mut Engine, list: Ptr, index: i32) -> u32 {
    const SLOT: u32 = 0x14;
    e.vcall(list.addr(), SLOT, &args![index, 0u32]).u32()
}

fn component_set_trait_from_int(e: &mut Engine, tile: u32, trait_id: i32, value: i32) {
    e.call(0x0070_0320, &args![tile, trait_id, value]);
}

fn component_menu_creation_failed(e: &mut Engine) {
    const TEXT_MENU_CREATION_FAILED: u32 = 0x0107_7e10;
    e.call(0x005b_5e40, &args![TEXT_MENU_CREATION_FAILED]);
    e.call(0x0070_37e0, &args![]);
    e.call(0x007e_bd50, &[]);
}

fn component_assign_pointer(e: &mut Engine, slot: u32, value: u32) {
    e.call(0x0066_b0d0, &args![slot, value]);
}

// Typed from 00700110
pub fn animating_text_force_finish(e: &mut Engine, this: Ptr) {
    const B_DISPLAY_FINISHED: u32 = 0x29;
    const P_STRING_TRAIT: u32 = 8;
    const P_BUFFER: u32 = 0x24;
    if (!e.call(0x0070_00b0, &args![this]).bool())
        || (e.mem.u8(this.byte_add(B_DISPLAY_FINISHED).addr()) != 0)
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
    let length = e.call(0x0044_a670, &args![text]).u32();
    let text = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    e.call(0x0040_1460, &args![buffer, text, length]);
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
    e.call(0x00b9_84f0, &args![0u32, 0u32]);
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
    e.call(0x00b9_8480, &args![0u32, 0u32]);
}

// Typed from 00714c40
pub fn interfacemanager_update_render_state_3(e: &mut Engine, count: u32) {
    const RENDER_COUNTER: u32 = 0x011f_fa28;
    component_render_state_counter(e, RENDER_COUNTER, count);
    e.call(0x00b9_8540, &args![0u32, 0u32]);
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
        e.call(0x0045_ce80, &args![LIMIT_LIST_WIDTH, width]);
        let second = if height > 0 { height } else { width };
        e.call(0x0045_ce80, &args![LIMIT_LIST_HEIGHT, second]);
    }
    let root = e.mem.u32(this.byte_add(P_MENUS_ROOT).addr());
    let margin_a = e.call(0x0071_77c0, &args![]).f32();
    component_tile_set_float(e, root, ARGUMENT, margin_a);
    let root = e.mem.u32(this.byte_add(P_MENUS_ROOT).addr());
    let margin_b = e.call(0x0071_7820, &args![]).f32();
    component_tile_set_float(e, root, ARGUMENT_2, margin_b);
    let root = e.mem.u32(this.byte_add(P_MENUS_ROOT).addr());
    let interface_width = e.call(0x0071_5d40, &[]).f32();
    component_tile_set_float(e, root, ARGUMENT_3, interface_width);
    let root = e.mem.u32(this.byte_add(P_MENUS_ROOT).addr());
    let interface_height = e.call(0x0071_5da0, &[]).f32();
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
    let a = component_dynamic_cast(e, a, RTTI);
    let b = e.mem.u32(second + FIELD_4);
    let b = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, b)
    );
    let b = component_dynamic_cast(e, b, RTTI);
    let a_name = e.call(0x0040_8da0, &args![a]).u32();
    let b_name = e.call(0x0040_8da0, &args![b]).u32();
    e.call(0x0046_9880, &args![a_name, b_name]).i32()
}

// Typed from 00754950
pub fn list_box_actor_value_is_selected(e: &mut Engine, _this: Ptr, tile: u32) -> bool {
    const IS_SELECTED_GUARD: u32 = 0x011d_92a8;
    const IS_SELECTED_TRAIT: u32 = 0x011d_92a4;
    let selected = component_static_trait(e, IS_SELECTED_GUARD, IS_SELECTED_TRAIT);
    if (selected == 0) || (tile == 0) {
        return false;
    }
    e.call(0x00a0_1230, &args![tile, selected]).bool()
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
    e.call(0x007f_fe40, &args![]);
    let alpha = engine_core::x87::x87_quiet_bits(e.mem.u32(FADE_ALPHA));
    let me = e.mem.u32(MENU_SINGLETON);
    let tile = component_word_at_four(e, me);
    e.call(0x00a0_12d0, &args![tile, TRAIT_0XFC1, alpha, 1u32]);
    let interface = e.call(0x004b_7210, &args![]).u32();
    if e.call(0x0070_7af0, &args![interface]).u32() != 0 {
        let interface = e.call(0x004b_7210, &args![]).u32();
        let terminal = e.call(0x0070_7af0, &args![interface]).u32();
        let shown = e.call(0x0063_d040, &args![terminal]).u32();
        let me = e.mem.u32(MENU_SINGLETON);
        let tile = component_word_at_four(e, me);
        let reference = e.call(0x0056_c7f0, &args![tile]).u32();
        if shown == reference {
            let interface = e.call(0x004b_7210, &args![]).u32();
            let terminal = e.call(0x0070_7af0, &args![interface]).u32();
            let cast = e
                .call(0x00ec_43fb, &args![terminal, 0u32, TYPE, TYPE_2, 0u32])
                .u32();
            e.call(0x007f_faf0, &args![cast]);
        }
    }
    let me = e.mem.u32(MENU_SINGLETON);
    let tile = component_word_at_four(e, me);
    component_set_int(e, tile, TRAIT_0X1772, 1);
    let me = e.mem.u32(MENU_SINGLETON);
    e.call(0x00a1_d910, &args![me]);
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
    if (!e.call(0x0070_2450, &args![COMPUTERS_MENU_CLASS]).bool()) || (button != LIMIT) {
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
        e.call(0x0075_8a80, &args![this]);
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
    e.call(
        0x0075_9f50,
        &args![Ptr::<()>::new(e.mem.u32(this.wrapping_add(ARGUMENT)))],
    );
    let tile = e.mem.u32(this.wrapping_add(ARGUMENT_2));
    component_set_int(e, tile, TRAIT_VISIBLE, 0);
    let tile = e.mem.u32(this.wrapping_add(ARGUMENT_3));
    component_set_int(e, tile, TRAIT_0XFA9, ARGUMENT_4);
    let tile = e.mem.u32(this.wrapping_add(ARGUMENT_3));
    component_set_int(e, tile, TRAIT_VISIBLE, 1);
    let tile = e.mem.u32(this.wrapping_add(ARGUMENT_5));
    component_set_int(e, tile, TRAIT_VISIBLE, 0);
    let terminal = e.mem.u32(this.wrapping_add(ARGUMENT_6));
    if e.call(0x0075_9540, &args![Ptr::<()>::new(terminal)]).bool() {
        let tile = e.mem.u32(this.wrapping_add(ARGUMENT_7));
        component_set_int(e, tile, TRAIT_VISIBLE, 0);
        let tile = e.mem.u32(this.wrapping_add(ARGUMENT_8));
        component_set_int(e, tile, TRAIT_VISIBLE, 0);
    }
    let object = e.call(0x005e_9160, &args![note]).u32();
    let name = e.call(0x0040_8da0, &args![object]).u32();
    let tile = e.mem.u32(this.wrapping_add(ARGUMENT_3));
    e.call(0x00a0_1350, &args![tile, TRAIT_IMAGE, name, 1u32]);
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
    if !e.call(0x0075_ab20, &args![this]).bool() {
        return false;
    }
    if (tile != 0)
        && (!(e.call(0x0072_42f0, &args![this, tile]).bool() && component_tile_enabled(e, tile)))
    {
        return false;
    }
    e.mem.set_u32(
        this.byte_add(P_HIGHLIGHTED_ITEM).addr(),
        (Ptr::<()>::new(tile)).addr(),
    );
    e.call(0x0075_abd0, &args![this]);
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
    e.call(0x00a0_1230, &args![container, id]).bool()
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
        let weapon = e.call(0x008a_1710, &args![player]).u32();
        let mods = e.call(0x0047_4a40, &args![weapon.wrapping_add(STEP)]).u32();
        return e.call(0x0058_ff60, &args![mods, object]).i32() < 0;
    }
    let biped = e.call(0x0048_0db0, &args![object]).u32();
    let playable = e
        .call(
            0x00ec_43fb,
            &args![object, 0i32, TYPE_FORM_BASE, TYPE_PLAYABLE_FORM, 0i32],
        )
        .u32();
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
    if (biped != 0) && (!e.call(0x0048_0d90, &args![biped]).bool()) {
        return true;
    }
    if (playable == 0) || (e.call(0x0048_cee0, &args![playable]).u32() == 0) {
        return true;
    }
    if (weapon != 0) && (!e.call(0x0047_bcf0, &args![weapon]).bool()) {
        return true;
    }
    (ammo != 0) && (!e.call(0x004c_94d0, &args![ammo]).bool())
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
    e.call(0x0070_0320, &args![menu_tile, ARGUMENT, 1u32]);
    e.call(0x00a1_d910, &args![this]);
    if e.mem.u32(this.byte_add(P_TERMINAL).addr()) == 0 {
        return;
    }
    let reference = e.mem.u32(this.byte_add(P_TERMINAL_REF).addr());
    let tile = e.call(0x0075_7b70, &args![reference]).u32();
    let menu = e.call(0x00a0_3c90, &args![tile]).u32();
    e.call(0x0086_7a20, &args![menu]);
    e.call(0x00a0_4200, &args![0u32]);
    let current = e.call(0x0070_7ad0, &args![]).u32();
    let mut rendered = e
        .call(
            0x00ec_43fb,
            &args![current, 0u32, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0u32],
        )
        .u32();
    if rendered == 0 {
        e.call(0x005b_5e40, &args![NO_RENDERED_MENU_MESSAGE]);
        let block = e.call(0x0040_1000, &args![ARGUMENT_2]).u32();
        rendered = if block != 0 {
            e.call(0x0070_5fe0, &args![block]).u32()
        } else {
            0
        };
    }
    e.call(0x0098_4f60, &args![rendered, tile]);
    let value = e.call(0x0056_c7f0, &args![tile]).u32();
    e.call(0x0070_5fc0, &args![rendered, value]);
}

// Typed from 0076b560
pub fn hacking_menu_terminal_io_terminal_io(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    let text_tile = e.mem.u32(this.addr() + FIELD_2C);
    component_delete_object(e, text_tile);
    let prompt_tile = e.mem.u32(this.addr() + FIELD_30);
    component_delete_object(e, prompt_tile);
    e.call(0x0072_6cf0, &args![this]);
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
    if !e.call(0x0070_2680, &args![ARGUMENT, 0u32]).bool() {
        let hud = e.mem.u32(GLOBAL);
        let subtitle_tile = e.mem.u32(hud + FIELD_98);
        e.call(0x00a0_1350, &args![subtitle_tile, ARGUMENT_2, RECORD, 1u32]);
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
    if e.call(0x0045_bc00, &args![camera, 0u32]).u32() == 0 {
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
    let sequence = e.call(0x0043_b4a0, &args![camera, 0u32]).u32();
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
    if e.call(0x0045_bc00, &args![camera, 0u32]).u32() == 0 {
        return;
    }
    let hud = e.mem.u32(GLOBAL);
    e.mem.set_u8(hud + FIELD_1FC, visible);
    let camera = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RECORD)
    );
    e.call(0x0045_0f90, &args![camera, u32::from(visible == 0)]);
}

// Typed from 0077f970
pub fn hudmainmenu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0107_38cc;
    e.mem.set_u32(this.addr(), RECORD);
    e.call(0x006b_3eb0, &args![this, 0u32, 0u32]);
    this
}

// Typed from 0077f9a0
pub fn hudmainmenu_clear(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0107_38cc;
    e.mem.set_u32(this.addr(), RECORD);
    e.call(0x0084_54f0, &args![this, 1u32]);
}

// Typed from 007851d0
pub fn level_up_menu_close(e: &mut Engine) {
    const LEVEL_UP_MENU_ME: u32 = 0x011d_9fdc;
    const LEVEL_UP_PLAYER: u32 = 0x011d_ea3c;
    const PERKS_LIST: u32 = 0x94;
    const GIVE_PERK_CALLBACK: u32 = 0x0078_6570;
    const ARGUMENT: u32 = 0x1772;
    e.call(0x0077_da30, &args![]);
    if e.mem.u32(LEVEL_UP_MENU_ME) == 0 {
        return;
    }
    let player = e.mem.u32(LEVEL_UP_PLAYER);
    let progression = e.call(0x0046_4e10, &args![player]).u32();
    e.call(0x008d_5270, &args![progression]);
    let me = e.mem.u32(LEVEL_UP_MENU_ME);
    component_for_each(e, me + PERKS_LIST, GIVE_PERK_CALLBACK);
    let player = e.mem.u32(LEVEL_UP_PLAYER);
    let progression = e.call(0x0046_4e10, &args![player]).u32();
    if e.call(0x008d_51f0, &args![progression]).bool() {
        let player = e.mem.u32(LEVEL_UP_PLAYER);
        e.call(0x008c_3c40, &args![player, 1u32, 0u32]);
    }
    e.call(0x007d_f4e0, &args![]);
    e.call(0x007d_f5d0, &args![]);
    let me = e.mem.u32(LEVEL_UP_MENU_ME);
    let root = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, me)
    );
    component_set_int(e, root, ARGUMENT, 1);
    let me = e.mem.u32(LEVEL_UP_MENU_ME);
    e.call(0x00a1_d910, &args![me]);
    e.mem.set_u32(LEVEL_UP_MENU_ME, 0);
}

// Typed from 00786200
pub fn level_up_menu_reset_perks_func(e: &mut Engine, tile: u32, _unused_1: u32) {
    const UT_SELECTED: u32 = 0x011d_9fe0;
    const LEVEL_UP_MENU_ME: u32 = 0x011d_9fdc;
    let selected = e.mem.u32(UT_SELECTED);
    if !e.call(0x00a0_1230, &args![tile, selected]).bool() {
        return;
    }
    let selected = e.mem.u32(UT_SELECTED);
    component_set_int(e, tile, selected, 0);
    let me = e.mem.u32(LEVEL_UP_MENU_ME);
    e.call(0x0078_67a0, &args![Ptr::<()>::new(me), tile]);
}

// Typed from 00786570
pub fn levelupmenu_for_each(e: &mut Engine, tile: u32, perk: u32) {
    const UT_SELECTED: u32 = 0x011d_9fe0;
    const LEVEL_UP_PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x498;
    let selected = e.mem.u32(UT_SELECTED);
    if !e.call(0x00a0_1230, &args![tile, selected]).bool() {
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
    let first = e.call(0x0040_3e60, &args![this, ARGUMENT]).u8();
    let mut second = 0u8;
    if value != (-1) {
        second = e.call(0x0040_6d70, &args![value, ARGUMENT_2]).u8();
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
        e.call(0x0078_8260, &args![this, buffer, size]);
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
    if (owner == 0) || (!e.call(0x0042_ce10, &args![owner]).bool()) {
        e.call(0x0078_d670, &args![]);
    }
    let scaled = e.mem.u32(this.addr() + SLOT_SCALED);
    let scale = e.mem.f32(TIP_SCALE);
    component_set_tile_value(e, scaled, ARGUMENT, scale, 1);
    let value = e.mem.u32(TIP_VALUE);
    e.call(0x0071_5c60, &args![scaled, ARGUMENT_2, value]);
    let text_owner = e.mem.u32(TIP_TEXT_OWNER);
    let text = if text_owner != 0 {
        e.call(0x005e_c330, &args![text_owner]).u32()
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
    e.call(0x0040_37b0, &args![this]);
    e.call(0x0040_37b0, &args![this.byte_add(STR_MESSAGE_TEXT)]);
    e.call(0x0040_37b0, &args![this.byte_add(STR_BUTTONS_TEXT)]);
    e.call(0x0040_37b0, &args![this.byte_add(STR_HOTKEYS)]);
    e.call(0x0040_37b0, &args![this.byte_add(STR_AUDIO_OVERRIDE)]);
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
    let id = e
        .call(0x00a0_1860, &args![BACKGROUND_FILL_ALPHA_NAME])
        .u32();
    let singleton = e.call(0x004b_7210, &args![]).u32();
    let root = e.call(0x004f_d400, &args![singleton]).u32();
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
    if e.call(0x0070_7ad0, &args![]).u32() != 0 {
        let me = e.mem.u32(MESSAGE_MENU);
        e.call(0x00a1_d9e0, &args![me]);
    } else {
        let me = e.mem.u32(MESSAGE_MENU);
        e.call(0x00a1_d910, &args![me]);
    }
    if e.call(0x0070_50d0, &args![]).bool() && (!e.call(0x004a_4040, &args![]).bool()) {
        e.call(0x0070_5110, &args![0u32]);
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
    if e.call(0x0044_ab90, &args![this, text]).bool() {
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
        e.call(0x00ec_30e8, &args![]);
    }
    if e.mem.u32(this + FIELD_14).wrapping_sub(pos) < count {
        count = e.mem.u32(this + FIELD_14).wrapping_sub(pos);
    }
    let room = e.mem.u32(NPOS).wrapping_sub(length);
    if room <= e.mem.u32(this + FIELD_14).wrapping_sub(count) {
        e.call(0x00ec_30b0, &args![]);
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
        e.call(0x0044_d580, &args![this, destination, size, source, tail]);
    }
    if (length > 0) || (count > 0) {
        let new_size = e
            .mem
            .u32(this + FIELD_14)
            .wrapping_add(length)
            .wrapping_sub(count);
        if e.call(0x0044_a8d0, &args![this, new_size, 0u32]).bool() {
            if count < length {
                let base = component_data_of(e, this);
                let source = base.wrapping_add(pos).wrapping_add(count);
                let capacity = e.mem.u32(this + FIELD_18);
                let size = capacity.wrapping_sub(pos).wrapping_sub(length);
                let base = component_data_of(e, this);
                let destination = base.wrapping_add(pos).wrapping_add(length);
                e.call(0x0044_d580, &args![this, destination, size, source, tail]);
            }
            let capacity = e.mem.u32(this + FIELD_18);
            let base = component_data_of(e, this);
            let destination = base.wrapping_add(pos);
            e.call(
                0x0044_ccd0,
                &args![destination, capacity.wrapping_sub(pos), text, length],
            );
            e.call(0x0044_a880, &args![this, new_size]);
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
        let list_index = e.call(0x007d_cc00, &args![this]).u32();
        let list = component_option_list(e, base, list_index);
        let option = e.call(0x007b_41c0, &args![list, tile_word]).u32();
        e.mem.set_u32(base + FIELD_C4, option);
        let value = e.call(0x007b_3740, &args![Ptr::<()>::new(option)]).i32();
        e.mem.set_i32(base + FIELD_BC, value);
    }
    let interface = e.call(0x004b_7210, &args![]).u32();
    let x = e.call(0x0076_97f0, &args![interface]).f32();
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
    if (i8::from_ne_bytes(e.call(0x0070_3fa0, &args![]).u8().to_ne_bytes()) != 1)
        && (!e
            .call(0x007a_dc30, &args![Ptr::<()>::new(me), ARGUMENT])
            .bool())
    {
        return;
    }
    let me = e.mem.u32(RACE_SEX_MENU_ME);
    let player_base = e.mem.u32(me + FIELD_D8);
    e.call(0x0060_1830, &args![player_base, 1u32, 0u32, 1u32]);
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    e.call(0x007a_dc60, &args![me, ARGUMENT, true]);
    component_refresh_face_of_open_menu(e);
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    e.call(0x007b_25a0, &args![me]);
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    e.call(0x007a_dc60, &args![me, ARGUMENT_2, false]);
    let me = Ptr::<()>::new(e.mem.u32(RACE_SEX_MENU_ME));
    e.call(0x007a_dc60, &args![me, ARGUMENT_3, false]);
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
        e.call(0x0075_f6f0, &args![this, RECORD, 0u32]);
        return true;
    }
    let target = e.mem.u32(this.addr() + FIELD_3C);
    if e.call(0x00a0_1230, &args![target, TRAIT_TARGET]).bool() {
        let now = e.call(0x0045_7fe0, &args![]).u32();
        if now.wrapping_sub(e.mem.u32(TICK_CREATED)) > LIMIT_2 {
            e.call(0x004b_7210, &args![]);
            e.call(0x0071_7de0, &args![ARGUMENT]);
            e.call(0x007d_0e40, &args![]);
            let now = e.call(0x0045_7fe0, &args![]).u32();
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
    if (!e.call(0x004b_71d0, &args![]).bool())
        && e.call(0x0072_42f0, &args![this.byte_add(FIELD_174), tile])
            .bool()
    {
        e.call(0x007d_4df0, &args![this]);
    }
    let brightness_tile = e.mem.u32(this.addr() + FIELD_6C);
    if (!arrow) && (brightness_tile != 0) {
        e.call(0x0070_0320, &args![brightness_tile, TRAIT_VISIBLE, 0u32]);
    }
}

// Typed from 007cfd60
pub fn start_menu_do_key(e: &mut Engine, this: Ptr, _unused_1: u32) -> bool {
    const LOADING_MENU: u32 = 0x011d_a0c0;
    const ARGUMENT: u32 = 0x0008_0000;
    let loading = e.mem.u32(LOADING_MENU);
    (component_menu_flag(e, this, ARGUMENT) && (loading != 0))
        && e.call(0x0078_aa90, &args![loading]).bool()
}

// Typed from 007d0440
pub fn startmenu_read_global(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const SETTING_CONTINUE: u32 = 0x011d_2be0;
    const ARGUMENT: u32 = 0x100;
    if e.call(0x0070_edf0, &args![]).bool() {
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        component_set_label(e, menu, SETTING_CONTINUE);
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        component_request(e, menu, ARGUMENT, 0);
    } else {
        e.call(0x007c_e7a0, &args![1u8]);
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
    if e.call(0x004a_4040, &args![]).bool() {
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
    e.call(0x0075_f6f0, &args![menu, ARGUMENT_2, 1u32]);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if !e.call(0x007d_6030, &args![menu]).bool() {
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        e.call(0x007d_6160, &args![menu]);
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
    let text = e.call(0x0040_3df0, &args![SETTING_REMAP_TEXT]).u32();
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    let tile = e.mem.u32(menu.addr() + FIELD_68);
    e.call(0x00a0_1350, &args![tile, TRAIT_STRING, text, 1u32]);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    let tile = e.mem.u32(menu.addr() + FIELD_68);
    e.call(0x0070_0320, &args![tile, TRAIT_VISIBLE, 1u32]);
    if e.call(0x004b_71d0, &args![]).bool() {
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        if e.mem.u32(menu.byte_add(I_REMAP_DEVICE).addr()) == LIMIT {
            let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
            let tile = e.mem.u32(menu.addr() + FIELD_3C);
            e.call(0x0070_0320, &args![tile, TRAIT_TARGET, 0u32]);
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
        let slot = e.call(0x0043_d4d0, &args![SETTING]).u32();
        let value = e.mem.u32(option.addr() + FIELD_14);
        e.mem.set_u32(slot, value);
        let value = e.mem.u32(slot);
        let object = Ptr::<()>::new(e.mem.u32(GLOBAL_OBJECT));
        e.call(0x007d_1240, &args![object, value]);
    } else {
        let object = e.mem.u32(GLOBAL_OBJECT);
        let value = e.call(0x005b_e4d0, &args![object]).u32();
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
        let slot = e.call(0x0043_d4d0, &args![SETTING]).u32();
        let value = e.mem.u32(option.addr() + FIELD_14);
        e.mem.set_u32(slot, value);
        let value = e.mem.u32(slot);
        let object = Ptr::<()>::new(e.mem.u32(GLOBAL_OBJECT));
        e.call(0x007d_12d0, &args![object, value]);
    } else {
        let object = Ptr::<()>::new(e.mem.u32(GLOBAL_OBJECT));
        let value = e.call(0x007d_1340, &args![object]).u32();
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
        e.call(0x007d_1400, &args![object, value]);
    } else {
        let object = e.mem.u32(GLOBAL_OBJECT);
        let hardcore = e.call(0x004d_1360, &args![object]).bool();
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
        e.call(0x004d_e2d0, &args![SETTING, u32::from(on)]);
        let value = e.call(0x0045_03f0, &args![SETTING]).u32();
        e.call(0x007d_14c0, &args![ARGUMENT_2, value]);
    } else {
        let on = e.call(0x0045_4af0, &args![SETTING]).bool();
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
        e.call(0x0045_ce80, &args![SETTING, value]);
        let changed = e.mem.u32(GLOBAL) != (e.mem.u32(option.addr() + FIELD_14));
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        e.call(0x0075_f6f0, &args![menu, ARGUMENT_2, u32::from(changed)]);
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
        let manager = e.call(0x004b_7210, &args![]).u32();
        e.call(0x0071_9740, &args![manager, u32::from(!on)]);
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
        let tile = e.mem.u32(menu.addr() + FIELD_1CC);
        if tile != 0 {
            let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
            let enabled_trait = e.mem.u32(menu.addr() + FIELD_1D0);
            e.call(0x0070_0320, &args![tile, enabled_trait, u32::from(on)]);
        }
    } else {
        e.call(0x004b_7210, &args![]);
        let value = e.call(0x007d_30d0, &args![]).u8();
        e.mem
            .set_u32(option.addr() + FIELD_14, u32::from(value == 0));
        e.call(0x004b_7210, &args![]);
        let value = e.call(0x007d_30d0, &args![]).u8();
        let main = e.mem.u32(MAIN_OBJECT);
        let target = e.call(0x0087_7720, &args![main]).u32();
        e.call(0x0054_07b0, &args![target, u32::from(value)]);
        let main = e.mem.u32(MAIN_OBJECT);
        e.call(0x0087_7720, &args![main]);
        e.call(0x004b_7210, &args![]);
        let value = e.call(0x007d_30d0, &args![]).u8();
        e.call(0x007d_30b0, &args![u8::from(value == 0)]);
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
        let setting = e.call(0x004d_e2d0, &args![SETTING, u32::from(on)]).u32();
        let value = e.call(0x0045_4af0, &args![setting]).u8();
        e.call(0x007d_30b0, &args![value]);
    } else {
        let on = e.call(0x0045_4af0, &args![SETTING]).bool();
        e.mem.set_u32(option.addr() + FIELD_14, u32::from(on));
        let object = e.call(0x00a2_5920, &args![]).u32();
        let flag = e.call(0x007d_3170, &args![Ptr::<()>::new(object)]).u8();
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
        e.call(0x0085_1330, &args![manager]);
    }
    let mut shown = false;
    if component_save_manager_first_node(e) != 0 {
        let item = component_save_manager_first_item(e);
        if item != 0 {
            let entry = component_save_manager_first_item(e);
            if e.call(0x0084_6b30, &args![entry]).bool() {
                component_show_save_message(e, SETTING);
            } else {
                e.call(0x00af_59e0, &args![]);
                let entry = component_save_manager_first_item(e);
                e.call(0x0084_67b0, &args![entry]);
            }
            shown = true;
        }
    }
    if !shown {
        component_show_save_message(e, SETTING_2);
    }
    e.call(0x007d_0e40, &[]);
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
        let count = e
            .call(0x0072_6c40, &args![menu.byte_add(LIST_SAVE_LOAD)])
            .u32();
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
    if e.call(0x0072_6c40, &args![downloads]).u32() == 0 {
        let text = component_setting_text(e, SETTING);
        e.call(0x0076_4430, &args![downloads, -1, text, 0u32, 0u32]);
    }
    e.call(0x007d_7bd0, &args![downloads, true]);
    let fade_value = e.mem.f32(FADE_TARGET_VALUE);
    e.call(
        0x007d_61e0,
        &args![this, TILE_DLC_CONTAINER, true, TRAIT_DEFAULT, fade_value],
    );
    e.call(
        0x007d_61e0,
        &args![this, TILE_BACK_BUTTON, true, TRAIT_DEFAULT, fade_value],
    );
}

// Typed from 007d5f50
pub fn start_menu_failed_save_callback_function(e: &mut Engine) {
    const START_MENU_INSTANCE: u32 = 0x011d_aac0;
    const FLAG_MEM_CARD_REMOVED: u32 = 0x0800_0000;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
    component_set_flag_2(e, menu, FLAG_MEM_CARD_REMOVED, false);
    e.call(0x007a_a480, &args![]);
    e.call(0x0070_4000, &args![]);
    e.call(0x007d_0e40, &args![]);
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
    if e.call(0x004b_71d0, &args![]).bool() {
        return selector == LIMIT_2;
    }
    if selector != LIMIT_2 {
        let controls_object = component_controls(e);
        let selector = e.mem.i32(this.byte_add(FIELD_1C8).addr());
        if e.call(
            0x007d_60b0,
            &args![Ptr::<()>::new(controls_object), selector],
        )
        .u32()
            != 0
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
    let active = e.call(0x004b_71d0, &args![]).u8();
    let menu_tile = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, menu)
    ));
    component_set_int_3(e, menu_tile, TRAIT_1009, i32::from(active));
    let active = e.call(0x004b_71d0, &args![]).u8();
    e.call(0x007d_30b0, &args![active]);
    if component_get_flag(e, menu, FLAG_ACTION_MAPPING) {
        e.call(0x007d_0e40, &args![]);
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
    let first = e.call(0x0045_d180, &args![]).u32();
    let first_value = e.call(0x0071_7e50, &args![first]).u32();
    let first = e.call(0x0045_d180, &args![]).u32();
    e.call(0x005e_01b0, &args![first, first_value]);
    let second = e.call(0x004d_e490, &args![]).u32();
    let second_value = e.call(0x0071_7e50, &args![second]).u32();
    let second = e.call(0x004d_e490, &args![]).u32();
    if e.call(0x005e_01b0, &args![second, second_value]).bool() {
        let controls_object = component_controls(e);
        e.call(0x00a2_2e10, &args![controls_object]);
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
        if (!menu.is_null()) && component_get_flag(e, menu, FLAG_RESTART_REQUIRED) {
            let icon = e.call(0x004c_69f0, &args![MESSAGE_ICON_SETTING]).u32();
            let text = e.call(0x004c_69f0, &args![SETTING]).u32();
            e.call(
                0x0070_3e80,
                &args![text, 0u32, 0u32, 0u32, 0u32, ARGUMENT, 0.0f32, 0.0f32, icon, 0u32],
            );
            let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
            component_set_flag_2(e, menu, FLAG_RESTART_REQUIRED, false);
        }
    } else {
        let icon = e.call(0x004c_69f0, &args![MESSAGE_ICON_SETTING]).u32();
        let text = e.call(0x004c_69f0, &args![SETTING_2]).u32();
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
    let count = e.call(0x007d_8700, &args![this]).i32();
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
        e.call(0x007d_a1a0, &args![this, buffer, size]);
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
    if e.call(0x0070_7ad0, &args![]).u32() != 0 {
        let this = Ptr::<()>::new(e.mem.u32(TUTORIAL_MENU));
        e.call(0x00a1_d9e0, &args![this]);
    } else {
        let this = Ptr::<()>::new(e.mem.u32(TUTORIAL_MENU));
        e.call(0x00a1_d910, &args![this]);
    }
    e.call(0x007d_0e40, &args![]);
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
    let tile = e
        .call(0x00a1_ddb0, &args![menu, parent, template, 0u32])
        .u32();
    if tile != 0 {
        return tile;
    }
    component_menu_creation_failed(e);
    0
}

// Typed from 007f4890
pub fn vatsmenu_query_tile_from_path(e: &mut Engine, tile: u32, path: u32) -> u32 {
    let found = e.call(0x00a0_8b20, &args![tile, path]).u32();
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
