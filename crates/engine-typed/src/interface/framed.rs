//! Stack frames, array traversal and callbacks.

use super::components::component_get_flag;
use super::components::component_menu_flag;
use super::components::component_set_flag;
use super::components::component_set_flag_2;
use super::components::component_set_int;
use super::components::component_set_int_2 as component_set_tile_int;
use super::components::component_set_int_3 as component_set_int_2;
use super::components::component_set_trait_from_int;
use super::components::component_setting_string as component_setting_text;
use super::components::component_show_texture_2 as component_show_texture;
use engine_core::{args, entry, AbiFn, Engine, Ptr};
pub(super) fn component_now(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    )
}

pub(super) fn component_first_word(e: &mut Engine, object: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, object)
    )
}

fn component_open_menu_speaker(e: &mut Engine) -> u32 {
    const OPEN_MENU: u32 = 0x011d_9510;
    const P_SPEAKER: u32 = 0x80;
    let menu = e.mem.u32(OPEN_MENU);
    e.mem
        .u32(((Ptr::<()>::new(menu)).byte_add(P_SPEAKER)).addr())
}

pub(super) fn component_hud_set_text(e: &mut Engine, hud_tile: u32, text: u32) {
    const ARGUMENT: u32 = 0xfc4;
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(hud_tile), crate::word_as(ARGUMENT), crate::word_as(text), 1u8); words hud_tile, ARGUMENT, text, 1u32);
}

pub(super) fn component_setting_int(e: &mut Engine, setting: u32) -> u32 {
    let pointer = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    );
    e.mem.u32(pointer)
}

pub(super) fn component_flag(e: &mut Engine, this: Ptr, bit: u32) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8110,
        crate::cell_refs::tes_p2::fn_00458110(e, crate::word_as(this), crate::word_as(bit))
    )
}

pub(super) fn component_set_string(
    e: &mut Engine,
    tile: Ptr,
    trait_id: u32,
    text: u32,
    notify: bool,
) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(text), crate::word_as(notify)); words tile, trait_id, text, notify);
}

pub(super) fn component_user_trait(e: &mut Engine, name: u32) -> u32 {
    u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(name),
                crate::word_as(-1)
            )
        )
        .to_ne_bytes(),
    )
}

pub(super) fn component_setting_float_bits(e: &mut Engine, setting: u32) -> u32 {
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    engine_core::x87::x87_quiet_bits(e.mem.u32(address))
}

// Typed from 006ffda0
pub fn animatingtext_update_free(e: &mut Engine, this: Ptr) {
    const P_BUFFER: u32 = 0x24;
    const B_DISPLAY_FINISHED: u32 = 0x29;
    const DW_NEXT_DISPLAY_UPDATE: u32 = 0x1c;
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
    );
    let buffer = if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    )) != 0
    {
        let length = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_aee0,
            crate::scripts::tesscript::fn_005aaee0(e, crate::word_as(length.wrapping_add(1)), 1u32)
        )
    } else {
        0u32
    };
    e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
    e.mem.set_u8(this.byte_add(B_DISPLAY_FINISHED).addr(), 0);
    e.mem
        .set_u32(this.byte_add(DW_NEXT_DISPLAY_UPDATE).addr(), 0);
}

// Typed from 00713da0
pub fn interface_manager_add_tile_to_update_list(e: &mut Engine, _this: Ptr, tile: u32) {
    const FRAME_BYTES: u32 = 4;
    const UPDATE_ARRAY: u32 = 0x011d_8b44;
    if tile != 0 {
        e.with_stack(FRAME_BYTES, |e, item| {
            e.mem.set_u32(item.addr(), tile);
            if !engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_62f0,
                crate::ai::methods::combatplanner_test_find_index(
                    e,
                    crate::word_as(UPDATE_ARRAY),
                    crate::word_as(item)
                )
            ) {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x007c_b2e0,
                    crate::ai::components::hitdata_update_array_reserve_slot(
                        e,
                        crate::word_as(UPDATE_ARRAY),
                        crate::word_as(item)
                    )
                );
            }
        });
    }
}

// Typed from 00713de0
pub fn interfacemanager_update_array_find_index(e: &mut Engine, _this: Ptr, tile: u32) {
    const FRAME_BYTES: u32 = 4;
    const UPDATE_ARRAY: u32 = 0x011d_8b44;
    const ARRAY_COMPARE: u32 = 0x009a_3830;
    e.with_stack(FRAME_BYTES, |e, item| {
        e.mem.set_u32(item.addr(), tile);
        let index = e
            .call(0x0071_9b20, &args![UPDATE_ARRAY, item, 0u32, ARRAY_COMPARE])
            .i32();
        if index != (-1) {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009a_4320,
                crate::ai::methods::bs_simple_array_body_part_move_items(
                    e,
                    crate::word_as(UPDATE_ARRAY),
                    crate::word_as(index),
                    1u32
                )
            );
        }
    });
}

// Typed from 00714f70
pub fn interface_manager_get_enter_stack(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const FIELD_114: u32 = 0x114;
    const VALUE: u32 = 4;
    e.mem.u32((this.addr() + FIELD_114) + (VALUE * index))
}

// Typed from 00716010
pub fn interfacemanager_update_hud_forget_reference(e: &mut Engine, this: Ptr, reference: u32) {
    const FIELD_F0: u32 = 0xf0;
    const FIELD_F4: u32 = 0xf4;
    const FIELD_F8: u32 = 0xf8;
    const FIELD_FC: u32 = 0xfc;
    const FIELD_100: u32 = 0x100;
    for offset in [FIELD_F0, FIELD_F4, FIELD_F8, FIELD_FC, FIELD_100] {
        if (e.mem.u32(this.addr() + offset)) == reference {
            e.mem.set_u32(this.addr() + offset, 0);
        }
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0077_8b40,
        crate::interface::operations::hudmainmenu_clear(e, crate::word_as(reference))
    );
}

// Typed from 00717600
pub fn interfacemanager_update_object(e: &mut Engine, this: Ptr) {
    const OBJECT: u32 = 0x011d_ea3c;
    const B_FIRST_CHANCE_LOAD: u32 = 0xc9;
    const GLOBAL: u32 = 0x011c_3f2c;
    const C_MENU_MODE: u32 = 0xc;
    if (e.mem.u32(OBJECT) != 0) && (e.mem.u8(this.byte_add(B_FIRST_CHANCE_LOAD).addr()) != 0) {
        let object = e.mem.u32(GLOBAL);
        if !(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_16b0,
            crate::cell_refs::fields::tes_data_handler_read_u8_at_61a(e, crate::word_as(object))
        ) != 0)
        {
            let menu_mode = e.mem.u32(this.byte_add(C_MENU_MODE).addr());
            e.inline_helper().call(0x0071_7660, &args![this]);
            e.mem.set_u32(this.byte_add(C_MENU_MODE).addr(), menu_mode);
            e.mem
                .set_u8(this.byte_add(B_FIRST_CHANCE_LOAD).addr(), u8::from(false));
        }
    }
}

// Typed from 007181d0
pub fn interface_manager_enter_rendered_menu(e: &mut Engine, this: Ptr, menu: u32) {
    const SLOT: u32 = 0x24;
    const SLOT_2: u32 = 0x30;
    const B_IS_IN_RENDERED_MENU: u32 = 0x168;
    const TRAIT_ENABLED: u32 = 0xfa3;
    const P_CURRENT_RENDERED_MENU: u32 = 0x16c;
    const SLOT_3: u32 = 0x34;
    if menu != 0 {
        if !(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_4d90,
            crate::ai::movement::byte_at_28(e, crate::word_as(menu))
        ) != 0)
        {
            e.vcall(menu, SLOT, &args![]);
        }
        e.vcall(menu, SLOT_2, &args![]);
        e.mem
            .set_u8(this.byte_add(B_IS_IN_RENDERED_MENU).addr(), u8::from(true));
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(menu))
        ) != 0
        {
            let tile = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(menu))
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_ENABLED),
                    crate::word_as(0u32)
                )
            );
        }
    } else {
        let current = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_RENDERED_MENU).addr()));
        if !current.is_null() {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007f_ae70,
                crate::interface::methods::fo_rendered_menu_set_screen_texture(
                    e,
                    crate::word_as(current),
                    0u32
                )
            );
            let current = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_RENDERED_MENU).addr()));
            e.vcall(current.addr(), SLOT_3, &args![]);
            let named = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_4370,
                crate::interface::interface_ranges::fn_00704370(e, crate::word_as(this))
            );
            let current = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_RENDERED_MENU).addr()));
            if current.addr() != named {
                let current =
                    Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_RENDERED_MENU).addr()));
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0071_82b0,
                    crate::interface::framed::interfacemanager_update_record(e, current.addr()); inline);
            }
        }
        e.mem
            .set_u8(this.byte_add(B_IS_IN_RENDERED_MENU).addr(), u8::from(false));
    }
    e.mem.set_u32(
        this.byte_add(P_CURRENT_RENDERED_MENU).addr(),
        (Ptr::<()>::new(menu)).addr(),
    );
}

// Typed from 007182b0
pub fn interfacemanager_update_record(e: &mut Engine, item: u32) {
    const RECORD: u32 = 0x011d_8c18;
    const FRAME_BYTES: u32 = 4;
    const RECORD_2: u32 = 0x011d_8b2c;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(RECORD), 0u32)
    );
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004e_d8c0,
            crate::scene::unplaced_a_004::list_push_item(
                e,
                crate::word_as(RECORD_2),
                crate::word_as(slot)
            )
        );
    });
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(RECORD))
    );
}

// Typed from 00718ab0
pub fn interface_manager_get_current_imagespace_mod(e: &mut Engine, _this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x0004_eee8;
    const OBJECT: u32 = 0x011d_ea3c;
    const ARGUMENT_2: u32 = 0x0009_6389;
    const LIMIT: u32 = 0x3f6;
    const ARGUMENT_3: u32 = 0x0004_4f34;
    const RECORD: u32 = 0x0106_ed28;
    const ARGUMENT_4: u32 = 0x0003_2b38;
    let mut result = 0u32;
    let top_menu = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_23c0,
        crate::interface::interface_cpp::interface_get_top_menu_id(e)
    );
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4040,
        crate::cell_refs::operations::interface_manager_read_global(e)
    ) {
        result = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(ARGUMENT))
        );
    } else {
        let object = e.mem.u32(OBJECT);
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_7ae0,
            crate::ai::playercharacter_p4::player_character_is_pipboy_active(
                e,
                crate::word_as(object)
            )
        ) {
            result = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(ARGUMENT_2))
            );
        } else {
            if top_menu == LIMIT {
                result = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(ARGUMENT_3))
                );
            } else {
                let manager = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_7210,
                    crate::game_update::readers::interface_manager_singleton(e)
                );
                let owner = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_6150,
                    crate::cell_refs::records::get_tes_world_space_p_music_type(
                        e,
                        crate::word_as(manager)
                    )
                )
                .addr();
                if engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_3da0,
                    crate::dispatch::tile::child_by_name(
                        e,
                        crate::word_as(owner),
                        crate::word_as(RECORD)
                    )
                )
                .addr()
                    == 0
                {
                    result = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_39c0,
                        crate::forms::tesform::form_by_id(e, crate::word_as(ARGUMENT_4))
                    );
                }
            }
        }
    }
    result
}

// Typed from 00718db0
#[allow(clippy::too_many_arguments)]
pub fn interfacemanager_update_operator_new(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    byte_3: u32,
    byte_2: u32,
    byte_1: u32,
    setting: u32,
    id: i32,
) {
    const ARGUMENT: u32 = 0xff;
    const ARGUMENT_2: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
    const I_NEXT_ID: u32 = 0xc;
    let value = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    );
    if e.mem.u32(value) == 0 {
        let packed = e
            .call(0x0071_8e90, &args![byte_3, byte_2, byte_1, ARGUMENT])
            .u32();
        let value = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(setting))
        );
        e.mem.set_u32(value, packed);
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
    )
    .addr();
    let color = if block != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_92e0,
            crate::interface::operations::interfacemanager_construct_2(
                e,
                crate::word_as(block),
                crate::word_as(name),
                crate::word_as(setting),
                crate::word_as(id)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), color);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004e_d8c0,
            crate::scene::unplaced_a_004::list_push_item(
                e,
                crate::word_as(this),
                crate::word_as(slot)
            )
        );
    });
    e.mem
        .set_i32(this.byte_add(I_NEXT_ID).addr(), id.wrapping_add(1));
}

// Typed from 00718ee0
pub fn interfacemanager_update_operator_new_2(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    byte_3: u32,
    byte_2: u32,
    byte_1: u32,
    id: i32,
) {
    const I_NEXT_ID: u32 = 0xc;
    const ARGUMENT: u32 = 0x10;
    const ARGUMENT_2: u32 = 0xff;
    const FRAME_BYTES: u32 = 4;
    let mut id = id;
    let next_id = e.mem.i32(this.byte_add(I_NEXT_ID).addr());
    if id < next_id {
        id = next_id;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let color = if block != 0 {
        let packed = e
            .call(0x0071_8e90, &args![byte_3, byte_2, byte_1, ARGUMENT_2])
            .u32();
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_9250,
            crate::interface::operations::interfacemanager_construct(
                e,
                crate::word_as(block),
                crate::word_as(name),
                crate::word_as(packed),
                crate::word_as(id)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), color);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004e_d8c0,
            crate::scene::unplaced_a_004::list_push_item(
                e,
                crate::word_as(this),
                crate::word_as(slot)
            )
        );
    });
    e.mem
        .set_i32(this.byte_add(I_NEXT_ID).addr(), id.wrapping_add(1));
}

// Typed from 00718fb0
pub fn system_color_manager_find(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    let mut iterator = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    e.with_stack(FRAME_BYTES, |e, frame| {
        let slot = frame.addr() + FIELD_8;
        let mut found = 0u32;
        while iterator != 0 {
            e.mem.set_u32(slot, iterator);
            let item_ref = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(this), crate::word_as(slot))
            );
            iterator = e.mem.u32(slot);
            let color = e.mem.u32(item_ref);
            if color != 0 {
                let text = engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x007f_a950,
                    crate::ai_queries::queries::held_package(e, crate::word_as(color))
                );
                if u32::from_ne_bytes(
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_1860,
                        crate::dispatch::text_traits::lookup(e, crate::word_as(text))
                    )
                    .to_ne_bytes(),
                ) == id
                {
                    found = color;
                    break;
                }
            }
        }
        found
    })
}

// Typed from 00719010
pub fn interfacemanager_destruct(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0;
    while !engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(e, crate::word_as(this))
    ) {
        let color = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007b_5390,
            crate::dispatch::unplaced_a_011::list_pop_head(e, crate::word_as(this))
        );
        if color != 0 {
            e.vcall(color, SLOT, &args![1u32]);
        }
    }
}

// Typed from 0073b0f0
pub fn book_menu_do_click(e: &mut Engine, this: Ptr, id: i32, _unused_2: u32) {
    const LIMIT: i32 = 0x1f;
    const LIMIT_2: i32 = 0x20;
    const P_BOOK_REF: u32 = 0x30;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x3d0;
    if id == LIMIT {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_b480,
            crate::interface::methods::book_menu_close(e, crate::word_as(this))
        );
    } else {
        if id == LIMIT_2 {
            let reference = e.mem.u32(this.byte_add(P_BOOK_REF).addr());
            let extras = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(reference)
                )
            );
            let count = i32::from(i16::from_ne_bytes(
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(extras))
                )
                .to_ne_bytes(),
            ));
            let reference = e.mem.u32(this.byte_add(P_BOOK_REF).addr());
            let player = e.mem.u32(PLAYER);
            e.vcall(player, SLOT, &args![reference, count, 0u32]);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0073_b480,
                crate::interface::methods::book_menu_close(e, crate::word_as(this))
            );
        }
    }
}

// Typed from 0073b2f0
pub fn bookmenu_update_book_test(e: &mut Engine, this: Ptr, book: u32, reference: u32) {
    const ARGUMENT: u32 = 0x1004;
    const ARGUMENT_2: u32 = 0x1006;
    const P_BOOK_REF: u32 = 0x30;
    const ARGUMENT_3: u32 = 0x1007;
    const FRAME_BYTES: u32 = 8;
    const ARGUMENT_4: u32 = 0x100a;
    const VALUE: i32 = -99999;
    let mode = if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9700,
        crate::magic::enchantment_item::book_flag_1(e, crate::word_as(book))
    ) {
        0u32
    } else {
        1u32
    };
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(ARGUMENT),
            crate::word_as(mode)
        )
    );
    let text = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_b430,
        crate::interface::control::bookmenu_get_step(e, crate::word_as(book)); inline);
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(ARGUMENT_2), crate::word_as(text), 1u8); words tile, ARGUMENT_2, text, 1u32);
    e.mem.set_u32(this.byte_add(P_BOOK_REF).addr(), reference);
    let takeable = if (reference == 0)
        || engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_b460,
            crate::interface::fields::bookmenu_test_bit_1_at_c0(e, crate::word_as(book))
        ) {
        0u32
    } else {
        1u32
    };
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(ARGUMENT_3),
            crate::word_as(takeable)
        )
    );
    let text = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_b430,
        crate::interface::control::bookmenu_get_step(e, crate::word_as(book)); inline);
    e.with_stack(FRAME_BYTES, |e, string| {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_c0e0,
            crate::magic::lifecycle::construct(e, crate::word_as(string), crate::word_as(text))
        );
        let tile = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, this)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(ARGUMENT_4),
                crate::word_as(VALUE)
            )
        );
        let tile = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, this)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(ARGUMENT_4),
                crate::word_as(0u32)
            )
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(string))
        );
    });
}

// Typed from 0073b500
pub fn book_menu_use_workbook(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0x170;
    const FIELD_8: u32 = 8;
    const FIELD_168: u32 = 0x168;
    const WORKBOOK_FILE: u32 = 0x0107_0fa8;
    const ARGUMENT: u32 = 0x4000;
    const WORKBOOK_ERROR_FORMAT: u32 = 0x0107_0f84;
    const ARGUMENT_2: u32 = 0x1006;
    const ARGUMENT_3: u32 = 0x100a;
    const VALUE: i32 = -99999;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let text = frame.addr();
        let file = frame.addr() + FIELD_8;
        let name = frame.addr() + FIELD_168;
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_c0e0, crate::magic::lifecycle::construct(e, crate::word_as(name), crate::word_as(WORKBOOK_FILE)));
        let path = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, name)
        );
        engine_core::typed_call!(crate::archives::FAMILY, 0x00b0_0260, crate::archives::files::construct(e, crate::word_as(file), crate::word_as(path), 0u32, crate::word_as(ARGUMENT), 0u8); words file, path, 0u32, ARGUMENT, 0u32);
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37b0, crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text)));
        e.call(0x00af_f300, &args![file, 0u32, 0u32]);
        if !(engine_core::typed_call!(crate::ai::FAMILY, 0x0089_05f0, crate::ai::actor_p2_trap::byte_at_2c(e, crate::word_as(file))) != 0) {
            let path = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, name)
            );
            e.call(0x0070_3c00, &args![WORKBOOK_ERROR_FORMAT, path]);
        } else {
            engine_core::typed_call!(crate::archives::FAMILY, 0x00af_f7c0, crate::archives::files::read(e, crate::word_as(file), crate::word_as(text), crate::word_as(u32::MAX)));
            let _length = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_48e0, crate::magic::methods::effectitem_query_offset(e, crate::word_as(text)));
            let contents = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, text)
            );
            let tile = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, this)
            );
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(ARGUMENT_2), crate::word_as(contents), 1u8); words tile, ARGUMENT_2, contents, 1u32);
            let tile = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, this)
            );
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(tile), crate::word_as(ARGUMENT_3), crate::word_as(VALUE)));
            let tile = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, this)
            );
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(tile), crate::word_as(ARGUMENT_3), crate::word_as(0u32)));
        }
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(text)));
        engine_core::typed_call!(crate::archives::FAMILY, 0x00af_f240, crate::archives::files::destruct(e, crate::word_as(file)));
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(name)));
    });
}

// Typed from 00757a50
pub fn computers_menu_destruct(e: &mut Engine, this: Ptr) {
    const COMPUTERS_MENU_VTABLE: u32 = 0x0107_2004;
    const MENU_SINGLETON: u32 = 0x011d_9334;
    const STEP: u32 = 0x98;
    const COUNT: u32 = 3;
    const STRIDE: u32 = 0xc;
    const STEP_2: u32 = 0xc4;
    const ARGUMENT: u32 = 3;
    const SAVE_COLOR: u32 = 0x011d_934c;
    const ARGUMENT_2: u32 = 0xc;
    const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
    const STEP_3: u32 = 0xb4;
    const STEP_4: u32 = 0x68;
    let this = this.addr();
    e.mem.set_u32(this.wrapping_add(0), COMPUTERS_MENU_VTABLE);
    e.mem.set_u32(MENU_SINGLETON, 0u32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_9780,
        crate::interface::operations::computersmenu_initialize_globals(e)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this.wrapping_add(STEP)))
    );
    for i in 0..COUNT {
        let handle = this.wrapping_add(i * STRIDE).wrapping_add(STEP_2);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(handle))
        );
        let handle = this.wrapping_add(i * STRIDE).wrapping_add(STEP_2);
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(handle))
        );
    }
    let colors = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8b60,
        crate::interface::operations::system_color_manager_get_instance(e)
    )
    .addr();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_90e0,
        crate::interface::operations::system_color_manager_set_color(
            e,
            crate::word_as(colors),
            crate::word_as(ARGUMENT),
            crate::word_as(SAVE_COLOR)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(this.wrapping_add(STEP_2)),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT),
            crate::word_as(SOUND_HANDLE_DESTRUCTOR)
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.wrapping_add(STEP_3)))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.wrapping_add(STEP)))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_a060,
        crate::interface::operations::computersmenu_destruct(
            e,
            crate::word_as(Ptr::<()>::new(this.wrapping_add(STEP_4)))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 00758470
pub fn computers_menu_do_idle(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0xc0;
    const STEP_2: u32 = 0x4d4;
    const ARGUMENT: u32 = 0x18;
    const ARGUMENT_2: u32 = 0x24;
    const LIMIT: u32 = 2;
    const ARGUMENT_3: u32 = 0xe8;
    const ARGUMENT_4: u32 = 0xb0;
    const LIMIT_2: i32 = 2;
    const STEP_3: u32 = 0x7d0;
    const INTRO_END_TIME: u32 = 0x011d_93c4;
    const STEP_4: u32 = 0xc1;
    const STEP_5: u32 = 0x68;
    const ARGUMENT_5: u32 = 0x0075_96a0;
    const RECORD: u32 = 0x7fff_ffff;
    const ARGUMENT_6: u32 = 0xa0;
    const ARGUMENT_7: u32 = 0x3c;
    const TRAIT_VISIBLE: u32 = 0xfa3;
    let this = this.addr();
    if e.mem.u8(this.wrapping_add(STEP)) != 0 {
        let interface = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::interface_manager_singleton(e)
        );
        if !e
            .call(
                0x0071_8840,
                &args![interface.wrapping_add(STEP_2), ARGUMENT],
            )
            .bool()
        {
            return;
        }
    }
    if e.mem.u32(this.wrapping_add(ARGUMENT_2)) == LIMIT {
        return;
    }
    {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_98d0, crate::interface::inventory_dialog::computers_menu_animating_text_manager_update(e, crate::word_as(e.mem.u32(this.wrapping_add(ARGUMENT_3)))); inline)
    };
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_85a0, crate::interface::inventory_dialog::blink_cursor(e, crate::word_as(Ptr::<()>::new(this))); inline);
    let manager = Ptr::<()>::new(e.mem.u32(this.wrapping_add(ARGUMENT_3)));
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0062_0b80,
        crate::dispatch::scene::word_8(e, crate::word_as(manager))
    ) == 0
    {
        let mode = i32::from_ne_bytes(e.mem.u32(this.wrapping_add(ARGUMENT_4)).to_ne_bytes());
        if mode < LIMIT_2 {
            if mode == 0 {
                let time = component_now(e).wrapping_add(STEP_3);
                e.mem.set_u32(INTRO_END_TIME, time);
                e.mem.set_u32(this.wrapping_add(ARGUMENT_4), 1);
            } else {
                if (mode == 1) && (component_now(e) > e.mem.u32(INTRO_END_TIME)) {
                    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_8d30, crate::interface::inventory_dialog::computers_menu_finish_intro(e, crate::word_as(Ptr::<()>::new(this))); inline);
                }
            }
        } else {
            if e.mem.u8(this.wrapping_add(STEP_4)) != 0 {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0073_14c0,
                    crate::interface::barter_menu::fn_007314c0(
                        e,
                        crate::word_as(this.wrapping_add(STEP_5)),
                        crate::word_as(ARGUMENT_5),
                        crate::word_as(0u32),
                        crate::word_as(RECORD)
                    )
                );
                e.mem.set_u8(this.wrapping_add(STEP_4), 0);
            }
        }
    }
    if (e.mem.u32(this.wrapping_add(ARGUMENT_6)) != 0)
        && (component_now(e) > e.mem.u32(this.wrapping_add(ARGUMENT_6)))
    {
        e.mem.set_u32(this.wrapping_add(ARGUMENT_6), 0);
        let result = e.mem.u32(this.wrapping_add(ARGUMENT_7));
        component_set_int(e, result, TRAIT_VISIBLE, 0);
    }
}

// Typed from 00759850
pub fn computersmenu_invoke_text_list_is_empty(e: &mut Engine, this: Ptr) {
    while !engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(e, crate::word_as(this))
    ) {
        let item = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007b_5390,
            crate::dispatch::unplaced_a_011::list_pop_head(e, crate::word_as(this))
        );
        if item != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0075_98a0,
                crate::interface::methods::animating_text_destruct(
                    e,
                    crate::word_as(Ptr::<()>::new(item)),
                    1u32
                )
            );
        }
    }
}

// Typed from 00759da0
pub fn computers_menu_animating_text_manager_add_item(
    e: &mut Engine,
    this: Ptr,
    text: u32,
    value: u32,
    visible: u32,
    index: i32,
) {
    const ARGUMENT: u32 = 0x2c;
    const FRAME_BYTES: u32 = 4;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let item = if block != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0075_9eb0,
            crate::interface::interface_ranges::fn_00759eb0(
                e,
                crate::word_as(block),
                crate::word_as(text)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        engine_core::typed_call!(
            super::FAMILY,
            0x006f_fe80,
            super::unplaced_a_012::animating_text_set_pair(e, Ptr::new(item), value, visible)
        );
        if index == (-1) {
            engine_core::typed_call!(crate::scene::FAMILY, 0x004e_d8c0, crate::scene::unplaced_a_004::list_push_item(e, crate::word_as(this), crate::word_as(slot)));
        } else {
            let mut node = component_first_word(e, this.addr());
            let mut i = 0i32;
            while (node != 0) && (i < index) {
                node = engine_core::typed_call!(crate::multibound::FAMILY, 0x007b_52d0, crate::multibound::getters::next_position(e, crate::word_as(this), crate::word_as(node)));
                i = i.wrapping_add(1);
            }
            if node != 0 {
                engine_core::typed_call!(crate::main_unit::FAMILY, 0x007b_5330, crate::main_unit::methods::ni_t_pointer_list_base_insert_before(e, crate::word_as(this), crate::word_as(node), crate::word_as(slot)));
            } else {
                engine_core::typed_call!(crate::scene::FAMILY, 0x004e_d8c0, crate::scene::unplaced_a_004::list_push_item(e, crate::word_as(this), crate::word_as(slot)));
            }
        }
        let item = e.mem.u32(slot.addr());
        engine_core::typed_call!(crate::interface::FAMILY, 0x0072_6db0, crate::interface::small_units::fn_00726db0(e, crate::word_as(item), 0u8); words item, 0u32);
    });
}

// Typed from 0075b0d0
pub fn container_menu_container_menu(e: &mut Engine, this: Ptr) -> Ptr {
    const CONTAINER_MENU_VTABLE: u32 = 0x0107_21ac;
    const ACTIVE_MINE_LIST: u32 = 0x78;
    const ITEMS: u32 = 0x98;
    const CONTAINER: u32 = 0xc8;
    const REACTIVITY_BARK: u32 = 0x100;
    const CURRENT_ITEM: u32 = 0x011d_93fc;
    const PLB_CURR_LISTBOX: u32 = 0xf8;
    const I_VALUE_STOLEN: u32 = 0x84;
    const B_PICK_POCKET_TALLIED: u32 = 0x88;
    const B_PICKPOCKET_FAIL: u32 = 0x89;
    const E_CONTAINER_FILTER_MODE: u32 = 0x90;
    const E_ITEMS_FILTER_MODE: u32 = 0x8c;
    const E_FILTER_SOUND: u32 = 0x94;
    const VALUE: i32 = 3;
    const FRAME_BYTES: u32 = 0xc;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c4a0,
        crate::dispatch::menu_lifetime::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), CONTAINER_MENU_VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(
            e,
            crate::word_as(this.byte_add(ACTIVE_MINE_LIST))
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_0810,
        crate::interface::barter_menu::list_box_item_change_list_box(
            e,
            crate::word_as(this.byte_add(ITEMS))
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_0810,
        crate::interface::barter_menu::list_box_item_change_list_box(
            e,
            crate::word_as(this.byte_add(CONTAINER))
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(
            e,
            crate::word_as(this.byte_add(REACTIVITY_BARK))
        )
    );
    e.mem.set_u32(CURRENT_ITEM, 0u32);
    e.mem.set_u32(this.byte_add(PLB_CURR_LISTBOX).addr(), 0);
    e.mem.set_i32(this.byte_add(I_VALUE_STOLEN).addr(), 0);
    e.mem.set_u8(this.byte_add(B_PICK_POCKET_TALLIED).addr(), 0);
    e.mem.set_u8(this.byte_add(B_PICKPOCKET_FAIL).addr(), 0);
    e.mem
        .set_i32(this.byte_add(E_CONTAINER_FILTER_MODE).addr(), 0);
    e.mem.set_i32(this.byte_add(E_ITEMS_FILTER_MODE).addr(), 0);
    e.mem.set_i32(this.byte_add(E_FILTER_SOUND).addr(), VALUE);
    e.with_stack(FRAME_BYTES, |e, handle| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_bd10,
            crate::cell_refs::lifecycle::tesobjectrefr_initialize_field_4(
                e,
                crate::word_as(handle),
                0u32
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(this.byte_add(REACTIVITY_BARK)),
                crate::word_as(handle)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
    this
}

// Typed from 0075d430
pub fn container_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    button: i32,
    _unused_2: u32,
) -> bool {
    const E_CONTAINER_MODE: u32 = 0x80;
    const LIMIT: i32 = 0xb;
    const LIMIT_2: i32 = 4;
    const LIMIT_3: i32 = 3;
    const STEP: u32 = 0x24;
    const SLOT: u32 = 0xc;
    const ARGUMENT: u32 = 0xa;
    const LIMIT_4: i32 = 0xa;
    let mode = e.mem.i32(this.byte_add(E_CONTAINER_MODE).addr());
    if (((button == LIMIT) && (mode != LIMIT_2)) && (mode != LIMIT_3))
        && (e.mem.u32(this.addr().wrapping_add(STEP)) == 1)
    {
        e.vcall(this.addr(), SLOT, &args![ARGUMENT, 0u32]);
        true
    } else {
        if button == LIMIT_4 {
            engine_core::typed_call!(crate::interface::FAMILY, 0x0075_b750, crate::interface::inventory_dialog::container_menu_close(e); inline);
            true
        } else {
            false
        }
    }
}

// Typed from 0075f8e0
pub fn credits_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const P_CLICK_RECT: u32 = 0x28;
    const P_BACKGROUND_TILE: u32 = 0x2c;
    if id == 1 {
        e.mem.set_u32(this.byte_add(P_CLICK_RECT).addr(), tile);
    } else {
        if id == 0 {
            e.mem.set_u32(this.byte_add(P_BACKGROUND_TILE).addr(), tile);
        }
    }
}

// Typed from 00761760
pub fn creditsmenu_destruct(e: &mut Engine, _this: Ptr, buffer: u32, count: u32) {
    const STRIDE: u32 = 4;
    for i in 0..count {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_9900,
            crate::forms::destroy::globalfunc_scalar_deleting_destructor(
                e,
                crate::word_as(buffer.wrapping_add(i.wrapping_mul(STRIDE))),
                0u32
            )
        );
    }
}

// Typed from 007640a0
pub fn dialog_menu_service_end(e: &mut Engine, topic: u32) {
    const OPEN_MENU: u32 = 0x011d_9510;
    const B_IN_SERVICE_MENU: u32 = 0x138;
    const PLAYER: u32 = 0x011d_ea3c;
    const ARGUMENT: u32 = 0x2c;
    const SLOT: u32 = 0x264;
    const STEP: u32 = 0x7c;
    let menu = e.mem.u32(OPEN_MENU);
    if menu == 0 {
        return;
    }
    e.mem.set_u8(
        ((Ptr::<()>::new(menu)).byte_add(B_IN_SERVICE_MENU)).addr(),
        0,
    );
    if topic != 0 {
        let player = e.mem.u32(PLAYER);
        let speaker = component_open_menu_speaker(e);
        let info = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_a720,
            crate::forms::operations::matching_info(
                e,
                crate::word_as(topic),
                crate::word_as(speaker),
                crate::word_as(player)
            )
        );
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let menu_topic = if block != 0 {
            let speaker = component_open_menu_speaker(e);
            let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0061_9d00, crate::forms::unplaced_a_006::topic_find_quest_for_info(e, crate::word_as(topic), crate::word_as(info)); registers topic, info).u32();
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0083_db00,
                crate::dispatch::unplaced_b_g1::vats_camera::menu_topic_construct(
                    e,
                    Ptr::new(block),
                    value,
                    topic,
                    info,
                    speaker,
                    false
                )
            )
            .addr()
        } else {
            0u32
        };
        engine_core::typed_call!(crate::interface::FAMILY, 0x0083_e0c0, crate::interface::inventory_dialog::advance_response(e, crate::word_as(Ptr::<()>::new(menu_topic))); inline);
        let response = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_e170,
            crate::interface::menutopic::menu_topic_get_current_response(
                e,
                crate::word_as(menu_topic)
            )
        );
        let speaker = component_open_menu_speaker(e);
        e.vcall(speaker, SLOT, &args![0.0f32, response, 0u32]);
        let speaker = component_open_menu_speaker(e);
        e.mem.set_u8(speaker.wrapping_add(STEP), 1);
        if menu_topic != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0042_5ff0,
                crate::interface::menutopic::fn_00425ff0(e, crate::word_as(menu_topic), 1u32)
            );
        }
    }
    let menu = e.mem.u32(OPEN_MENU);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_db20,
        crate::dispatch::menu_archive::start_fade_in(e, crate::word_as(menu))
    );
}

// Typed from 00764200
pub fn dialog_menu_set_pause(e: &mut Engine, this: Ptr, pause: u8) {
    const FIELD_74: u32 = 0x74;
    const B_PAUSED: u32 = 0x131;
    const E_PAUSED_STATE: u32 = 0x134;
    const E_DIALOG_STATE: u32 = 0x28;
    const VALUE: u32 = 2;
    let speech = this.addr() + FIELD_74;
    if (e.mem.u8(this.byte_add(B_PAUSED).addr()) != 0) && (pause == 0) {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(speech), crate::word_as(0u32))
        );
        e.mem.set_u8(this.byte_add(B_PAUSED).addr(), 0);
        let state = e.mem.u32(this.byte_add(E_PAUSED_STATE).addr());
        e.mem.set_u32(this.byte_add(E_DIALOG_STATE).addr(), state);
    } else {
        if (e.mem.u8(this.byte_add(B_PAUSED).addr()) == 0) && (pause != 0) {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_88b0,
                crate::bs_audio::handle::pause(e, crate::word_as(speech))
            );
            e.mem.set_u8(this.byte_add(B_PAUSED).addr(), 1);
            let state = e.mem.u32(this.byte_add(E_DIALOG_STATE).addr());
            e.mem.set_u32(this.byte_add(E_PAUSED_STATE).addr(), state);
            e.mem.set_u32(this.byte_add(E_DIALOG_STATE).addr(), VALUE);
        }
    }
}

// Typed from 00764290
pub fn dialog_menu_debug_reset_said_once_flags(e: &mut Engine) {
    const OPEN_MENU: u32 = 0x011d_9510;
    const FIELD_70: u32 = 0x70;
    const FIELD_25: u32 = 0x25;
    let menu = e.mem.u32(OPEN_MENU);
    if menu == 0 {
        return;
    }
    let topics = e.mem.u32(menu + FIELD_70);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0083_e370, crate::interface::menutopic::menu_topic_manager_first_topic(e, crate::word_as(topics), 1u8); words topics, 1u32);
    loop {
        let topic = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_e4c0,
            crate::interface::menutopic::menu_topic_manager_get_current_topic(
                e,
                crate::word_as(topics)
            )
        );
        if topic == 0 {
            return;
        }
        e.mem.set_u8(topic + FIELD_25, 1);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_e3e0,
            crate::interface::menutopic::menu_topic_manager_next_topic(e, crate::word_as(topics))
        );
    }
}

// Typed from 00767ff0
pub fn hacking_menu_do_leave(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) {
    const B_SUPPRESS_ENTRY: u32 = 0x1d8;
    const P_LAST_TARGET: u32 = 0x1c0;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_8020,
        crate::interface::framed::hacking_menu_clear_entry(e, crate::word_as(this)); inline);
    e.mem
        .set_u8(this.byte_add(B_SUPPRESS_ENTRY).addr(), u8::from(false));
    e.mem.set_u32(this.byte_add(P_LAST_TARGET).addr(), 0);
}

// Typed from 00768020
pub fn hacking_menu_clear_entry(e: &mut Engine, this: Ptr) {
    const ENTRY_TEXT: u32 = 0xe0;
    const ARGUMENT: u32 = 2;
    const TILES: u32 = 0x10c;
    const VALUE: u32 = 4;
    const ARGUMENT_2: u32 = 0x1005;
    const ARGUMENT_3: u32 = 0x1008;
    let base = this.addr();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_9f20,
        crate::interface::operations::animating_text_reset_buffer(
            e,
            crate::word_as(base + ENTRY_TEXT),
            0u32
        )
    );
    let entry = e.mem.u32(base.wrapping_add(TILES + VALUE * ARGUMENT));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(entry),
            crate::word_as(ARGUMENT_2),
            crate::word_as(-1)
        )
    );
    let entry = e.mem.u32(base.wrapping_add(TILES + VALUE * ARGUMENT));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(entry),
            crate::word_as(ARGUMENT_3),
            crate::word_as(-1)
        )
    );
}

// Typed from 00768a10
pub fn hacking_menu_common_positions(e: &mut Engine, _this: Ptr, a: u32, b: u32) -> u32 {
    if (a == 0) || (b == 0) {
        return 0;
    }
    let mut same = 0u32;
    let length_b = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(b))
    );
    let length_a = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(a))
    );
    let length = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5a0,
        crate::extra_data::arrays::min_word(e, crate::word_as(length_a), crate::word_as(length_b))
    );
    for i in 0..length {
        if e.mem.i8(a.wrapping_add(i)) == e.mem.i8(b.wrapping_add(i)) {
            same = same.wrapping_add(1);
        }
    }
    same
}

// Typed from 0076ad50
pub fn hacking_menu_make_guess_block(e: &mut Engine, this: Ptr) {
    const TILES: u32 = 0x10c;
    const TILE_SIZE: u32 = 4;
    const HACKING_MENU: u32 = 0x011d_95b8;
    const GUESS_BLOCK_TEMPLATE: u32 = 0x0107_2b90;
    const GUESS_TILES: u32 = 0x174;
    const ARGUMENT: u32 = 0xfac;
    const FRAME_BYTES: u32 = 8;
    const GUESS_BLOCK_FORMAT: u32 = 0x0107_2b88;
    let base = this.addr();
    let header = e.mem.u32(base.wrapping_add(TILES + TILE_SIZE));
    let menu = e.mem.u32(HACKING_MENU);
    let tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_ddb0,
        crate::dispatch::menu_archive::render_template(
            e,
            crate::word_as(menu),
            crate::word_as(header),
            crate::word_as(GUESS_BLOCK_TEMPLATE),
            Ptr::new(0)
        )
    )
    .addr();
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, base + GUESS_TILES)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(tile),
            crate::word_as(ARGUMENT),
            crate::word_as(count)
        )
    );
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), tile);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004e_d8c0,
            crate::scene::unplaced_a_004::list_push_item(
                e,
                crate::word_as(base + GUESS_TILES),
                crate::word_as(slot)
            )
        );
    });
    e.with_stack(FRAME_BYTES, |e, text| {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
        );
        let count = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, base + GUESS_TILES)
        );
        let value = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_0300,
            crate::interface::interface_ranges::fn_00700300(e, crate::word_as(tile))
        );
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, GUESS_BLOCK_FORMAT, value, count]); words text, GUESS_BLOCK_FORMAT, value, count);
        let characters = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, text)
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_7e10,
            crate::interface::interface_cpp_p2::fn_00707e10(
                e,
                crate::word_as(tile),
                crate::word_as(characters)
            )
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

// Typed from 0076b240
pub fn hackingmenu_update_strlen(e: &mut Engine, this: Ptr, word: u32) {
    const FRAME_BYTES: u32 = 4;
    let size = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(word))
    )
    .wrapping_add(1);
    let copy = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(copy),
            crate::word_as(size),
            crate::word_as(word)
        )
    );
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), copy);
        crate::forms::unplaced_a_005::prepend(e, this, slot);
    });
}

// Typed from 00778a90
pub fn hud_main_menu_display_water_health(
    e: &mut Engine,
    health: i32,
    amount_tile_id: u32,
    label_tile_id: u32,
) {
    const FRAME_BYTES: u32 = 0x10c;
    const RECORD: u32 = 0x0102_0774;
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_28: u32 = 0x28;
    const STRIDE: u32 = 4;
    const RECORD_2: u32 = 0x011d_300c;
    e.with_stack(FRAME_BYTES, |e, buffer| {
        e.call(0x00ec_623a, &args![buffer, RECORD, health]);
        let tile = e
            .mem
            .u32((e.mem.u32(GLOBAL) + FIELD_28) + (amount_tile_id * STRIDE));
        component_hud_set_text(e, tile, buffer.addr());
    });
    let label = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(RECORD_2))
    );
    let tile = e
        .mem
        .u32((e.mem.u32(GLOBAL) + FIELD_28) + (label_tile_id * STRIDE));
    component_hud_set_text(e, tile, label);
}

// Typed from 0077f2f0
pub fn hudmainmenu_invoke_global(e: &mut Engine, resource: Ptr) {
    const GLOBAL: u32 = 0x011d_96c0;
    const RECORD: u32 = 0x011d_9770;
    const SLOT: u32 = 0x14;
    const GLOBAL_2: u32 = 0x011c_3b3c;
    const SLOT_2: u32 = 0xdc;
    const FRAME_BYTES: u32 = 0xc;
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
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0077_f270,
        crate::interface::components::hudmainmenu_initialize_globals(e)
    );
    if resource.is_null()
        || (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(resource))
        ) == 0)
    {
        return;
    }
    let owner = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RECORD)
    );
    let filename = e.vcall(resource.addr(), SLOT, &args![]).u32();
    let loader = e.mem.u32(GLOBAL_2);
    let model = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_7080,
        crate::cell_refs::model_requests::model_loader_load_file(
            e,
            crate::word_as(loader),
            crate::word_as(filename),
            crate::word_as(0u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    ; words loader, filename, 0u32, 1u32, 0u32, 0u32, 0u32))
    .u32();
    e.vcall(owner, SLOT_2, &args![model, 1u32]);
    let camera = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RECORD)
    );
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(camera), 1u8); words camera, 1u32);
    e.with_stack(FRAME_BYTES, |e, vector| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(vector), 0.0f32, 0u8, 0u8); words vector, 0.0f32, 0u32, 0u32);
        let camera = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, RECORD)
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(camera), crate::word_as(vector)));
    });
}

// Typed from 00781b10
pub fn inventory_menu_clear_current_item(e: &mut Engine, this: Ptr) {
    const CURRENT_ITEM: u32 = 0x011d_9ea8;
    const ARGUMENT: u32 = 0x58;
    const TRAIT_VISIBLE: i32 = 0xfa3;
    const FIELD_54: u32 = 0x54;
    const FIELD_78: u32 = 0x78;
    const TRAIT_VISIBLE_2: u32 = 0xfa3;
    const ARGUMENT_2: u32 = 0x80;
    const ARGUMENT_3: u32 = 0x3c;
    const STEP: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(CURRENT_ITEM, 0u32);
    let stats = e.mem.u32(base.wrapping_add(ARGUMENT));
    component_set_trait_from_int(e, stats, TRAIT_VISIBLE, 0);
    for offset in [FIELD_54, FIELD_78] {
        let tile = e.mem.u32(base.wrapping_add(offset));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(TRAIT_VISIBLE_2), crate::word_as(0.0f32.to_bits()), 0u8); words tile, TRAIT_VISIBLE_2, 0.0f32.to_bits(), 0u32);
    }
    let name = e.mem.u32(base.wrapping_add(ARGUMENT_2));
    component_set_trait_from_int(e, name, TRAIT_VISIBLE, 0);
    let tile = e.mem.u32(base.wrapping_add(ARGUMENT_3));
    let slot = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0073_ac90,
        crate::interface::interface_ranges::fn_0073ac90(e, crate::word_as(tile.wrapping_add(STEP)))
    );
    let icon = e.mem.u32(slot);
    component_set_trait_from_int(e, icon, TRAIT_VISIBLE, 0);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0078_1680, crate::interface::inventory_dialog::inventory_menu_update_buttons(e, crate::word_as(this)); inline);
}

// Typed from 00785150
pub fn levelupmenu_is_true_ov2(e: &mut Engine, this: Ptr, object: u32) -> bool {
    const FRAME_BYTES: u32 = 4;
    const FIELD_40: u32 = 0x40;
    e.with_stack(FRAME_BYTES, |e, result| {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x0068_0c60, crate::scripts::condition::condition_is_true_ov2(e, crate::word_as(this.addr() + FIELD_40), crate::word_as(object), 0u32, crate::word_as(result), 0u8); words this.addr() + FIELD_40, object, 0u32, result, 0u32)
    })
}

// Typed from 00785e20
pub fn level_up_menu_do_idle(e: &mut Engine, this: Ptr) {
    const FIELD_24: u32 = 0x24;
    const LIMIT: u32 = 4;
    const SOUND_CHECK_HOLDER: u32 = 0x011f_2250;
    const FRAME_BYTES: u32 = 0xc;
    const SUCCESS_SOUND_TEXT: u32 = 0x0107_3de0;
    const ARGUMENT: u32 = 0x901;
    if (e.mem.u32(this.addr() + FIELD_24)) != LIMIT {
        return;
    }
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0052_5430,
        crate::game_update::readers::word_8_set(e, crate::word_as(SOUND_CHECK_HOLDER))
    ) {
        return;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4040,
        crate::cell_refs::operations::interface_manager_read_global(e)
    ) {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, handle| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let found = e
            .call(
                0x00ad_7550,
                &args![audio, handle, SUCCESS_SOUND_TEXT, ARGUMENT],
            )
            .u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(found), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        );
        words this, 0u32
    );
}

// Typed from 00786110
pub fn level_up_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    button: u32,
    _unused_1: u32,
) -> u8 {
    const LIMIT: u32 = 0xb;
    const ARGUMENT: u32 = 7;
    const MENU_TILES: u32 = 0x2c;
    const VALUE: u32 = 4;
    const ARGUMENT_2: u32 = 0xfaf;
    const SLOT: u32 = 0xc;
    let base = this.addr();
    if button != LIMIT {
        return 0;
    }
    let next = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT);
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(next), crate::word_as(ARGUMENT_2))
    ) {
        return 0;
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_6f30,
        crate::interface::interface_cpp_p2::interface_play_menu_sound(e, 1u32)
    );
    e.vcall(base, SLOT, &args![ARGUMENT, 0u32]);
    1
}

// Typed from 00787950
pub fn levelupmenu_update_in_order(e: &mut Engine, this: Ptr, element: u32) -> u32 {
    const P_BUFFER: u32 = 4;
    const STRIDE: u32 = 0x14;
    const COUNT: u32 = 5;
    const VALUE: u32 = 4;
    let index = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_81d0,
        crate::interface::methods::levelupmenu_update_array_is_full(e, crate::word_as(this))
    );
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_8260,
        crate::interface::framed::levelupmenu_invoke_placement_new(
            e,
            crate::word_as(this),
            crate::word_as(index.wrapping_mul(STRIDE).wrapping_add(buffer)),
            1u32
        ); inline);
    let slot = e
        .mem
        .u32(this.byte_add(P_BUFFER).addr())
        .wrapping_add(index.wrapping_mul(STRIDE));
    for word in 0..COUNT {
        let value = e.mem.u32(element + VALUE * word);
        e.mem.set_u32(slot + VALUE * word, value);
    }
    index
}

// Typed from 00788260
pub fn levelupmenu_invoke_placement_new(e: &mut Engine, this: Ptr, place: u32, count: u32) {
    const ARGUMENT: u32 = 0x14;
    const STRIDE: u32 = 0x14;
    const FIELD_1: u32 = 1;
    let _ = this;
    let mut index = 0u32;
    while index < count {
        let element = e
            .call(
                0x006e_6da0,
                &args![ARGUMENT, index.wrapping_mul(STRIDE).wrapping_add(place)],
            )
            .u32();
        if element != 0 {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_3ba0,
                crate::magic::lifecycle::effect_item_data_initialize_i_area(
                    e,
                    crate::word_as(element)
                )
            );
        }
        index += FIELD_1;
    }
}

// Typed from 0078adc0
pub fn loadingmenu_invoke_minimum(e: &mut Engine, this: Ptr, list: u32) {
    const SETTING_MAX_SCREENS: u32 = 0x011d_a138;
    const ARGUMENT: u32 = 5;
    const SETTING_MAX_SCREENS_OVERLAY: u32 = 0x011d_a124;
    const P_LOCATION: u32 = 0x1e8;
    const SETTING_LOCATION_SCREENS: u32 = 0x011d_a108;
    const LOAD_SCREENS: u32 = 0x1d0;
    const FIELD_1: u32 = 1;
    let mut limit = component_setting_int(e, SETTING_MAX_SCREENS);
    if component_flag(e, this, ARGUMENT) {
        limit = component_setting_int(e, SETTING_MAX_SCREENS_OVERLAY);
    } else {
        if (((Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION).addr()))).addr()) != 0)
            && (!engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_a930,
                crate::interface::fields::loadingmenu_read_list_locked(e)
            ))
        {
            let per_location = component_setting_int(e, SETTING_LOCATION_SCREENS);
            limit = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_f5a0,
                crate::extra_data::arrays::min_word(
                    e,
                    crate::word_as(limit),
                    crate::word_as(per_location)
                )
            );
        }
    }
    let mut count = e
        .call(0x005a_e380, &args![this.byte_add(LOAD_SCREENS).addr()])
        .u32();
    while count < limit {
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, list)
        )) == 0
        {
            break;
        }
        let size = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, list)
        );
        let index = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_00a0,
            crate::scripts::conditions::fn_005a00a0(e, crate::word_as(size))
        );
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, list, index)
        );
        let screen = e.mem.u32(slot);
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_ab20,
            crate::interface::lanes::loadingmenu_test_form_type(
                e,
                crate::word_as(this),
                crate::word_as(screen)
            ); inline)
        {
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0087_7a30,
                engine_core::typed::leaf::array_element(e, list, index)
            );
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::list_append(
                    e,
                    crate::word_as(this.byte_add(LOAD_SCREENS).addr()),
                    crate::word_as(slot)
                )
            );
            count += FIELD_1;
        }
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_4320,
            crate::ai::methods::bs_simple_array_body_part_move_items(
                e,
                crate::word_as(list),
                crate::word_as(index),
                1u32
            )
        );
    }
}

// Typed from 0078d6b0
pub fn loadingmenu_update_process_value(e: &mut Engine, buffer: u32) {
    const TIP_TEXT_OWNER: u32 = 0x011d_a168;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 4;
    const TIP_SCALE: u32 = 0x011d_a16c;
    const TIP_VALUE: u32 = 0x011d_a170;
    const LIST_LOCKED: u32 = 0x011c_abb8;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_d670,
        crate::interface::operations::loadingmenu_initialize_globals_2(e)
    );
    let owner = e.mem.u32(TIP_TEXT_OWNER);
    let form_id = if owner != 0 {
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(owner))
        )
    } else {
        0u32
    };
    let handle = if owner != 0 {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, owner)
        )
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form_id), 0u32)
    );
    e.with_stack(FRAME_BYTES, |e, cell| {
        e.mem.set_u32(cell.addr(), handle);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(cell),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
    });
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(TIP_SCALE),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(TIP_VALUE),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    let locked = e.mem.u8(LIST_LOCKED);
    e.with_stack(1, |e, cell| {
        e.mem.set_u8(cell.addr(), locked);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(cell),
                1u32,
                0u32
            )
        );
    });
}

// Typed from 0078d770
pub fn loadingmenu_update_load_form_id(e: &mut Engine, buffer: u32) {
    const FORM_TYPE_DESCRIPTOR: u32 = 0x0118_3028;
    const OWNER_TYPE_DESCRIPTOR: u32 = 0x0118_6500;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 4;
    const TIP_TEXT_OWNER: u32 = 0x011d_a168;
    const TIP_SCALE: u32 = 0x011d_a16c;
    const TIP_VALUE: u32 = 0x011d_a170;
    const SETTING_LEVEL_CAP: u32 = 0x011d_0c60;
    const MENU_INSTANCE: u32 = 0x011d_a0c0;
    const SLOT_WHEEL: u32 = 0x54;
    const ARGUMENT_2: u32 = 0xfa3;
    const ARGUMENT_3: u32 = 8;
    let form_id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
    );
    let owner = e
        .call(
            0x00ec_43fb,
            &args![
                form,
                0u32,
                FORM_TYPE_DESCRIPTOR,
                OWNER_TYPE_DESCRIPTOR,
                0u32
            ],
        )
        .u32();
    let handle = e.with_stack(FRAME_BYTES, |e, cell| {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(cell),
                crate::word_as(ARGUMENT)
            )
        );
        e.mem.u32(cell.addr())
    });
    let process = if owner != 0 {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0060_c8e0,
            crate::scripts::quest::fn_0060c8e0(e, crate::word_as(owner), crate::word_as(handle))
        )
    } else {
        0u32
    };
    e.mem.set_u32(TIP_TEXT_OWNER, process);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(TIP_SCALE),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(TIP_VALUE),
            crate::word_as(ARGUMENT)
        )
    );
    let cap = component_setting_int(e, SETTING_LEVEL_CAP);
    if e.mem.u32(TIP_VALUE) >= cap {
        e.mem.set_f32(TIP_SCALE, 0.0f32);
    }
    let byte = e.with_stack(1, |e, cell| {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(cell),
                1u32
            )
        );
        e.mem.u8(cell.addr())
    });
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_25e0, crate::scripts::fields::tesscriptfunctions_write_global_u8_2(e, crate::word_as(u32::from(byte))); words u32::from(byte));
    let menu = e.mem.u32(MENU_INSTANCE);
    if menu != 0 {
        let menu = Ptr::<()>::new(menu);
        let wheel = e.mem.u32(menu.addr() + SLOT_WHEEL);
        component_set_tile_int(e, wheel, ARGUMENT_2, 1);
        component_set_flag(e, menu, ARGUMENT_3, 0);
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_81c0, crate::cell_refs::tes_p2::fn_004581c0(e, 1u8); words 1u32);
}

// Typed from 00794d30
pub fn lovetestermenu_query_hardcore(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_48: u32 = 0x48;
    const LIMIT: i32 = 8;
    const FIELD_4C: u32 = 0x4c;
    const STEP: i32 = 4;
    const FIELD_4: i32 = 4;
    let base = this.addr();
    if (e.mem.i32(base + FIELD_48) == LIMIT) && (engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_71d0, crate::game_update::readers::platform_swap(e); registers ).u8() != 0) {
        return e.mem.i32(base + FIELD_4C).wrapping_add(STEP);
    }
    let state = e.mem.i32(base + FIELD_48);
    if (state > 0) && (state < LIMIT) {
        state + FIELD_4
    } else {
        -1
    }
}

// Typed from 007aa480
pub fn messagemenu_initialize_globals(e: &mut Engine) {
    const ENTRY_LIST: u32 = 0x011d_a53c;
    const FIELD_1: u32 = 1;
    const START_INDEX: u32 = 0x011d_a4f4;
    let mut index = 0u32;
    while index
        < (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, ENTRY_LIST)
        ))
    {
        let element = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(ENTRY_LIST), crate::word_as(index))
        );
        let entry = e.mem.u32(element);
        if entry != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007a_a500,
                crate::interface::destroy::messagemenu_scalar_deleting_destructor(
                    e,
                    crate::word_as(Ptr::<()>::new(entry)),
                    1u32
                )
            );
        }
        index += FIELD_1;
    }
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(ENTRY_LIST), 1u8); words ENTRY_LIST, 1u32);
    e.mem.set_u32(START_INDEX, 0u32);
}

// Typed from 007aa530
pub fn message_menu_clear_message_queue_head(e: &mut Engine) {
    const START_INDEX: u32 = 0x011d_a4f4;
    const ENTRY_LIST: u32 = 0x011d_a53c;
    const MESSAGE_MENU: u32 = 0x011d_a4f0;
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_92a0,
        crate::interface::components::messagemenu_read_global_entry_list(e)
    ))
    .ptr::<()>()
    .is_null()
    {
        let index = e.mem.u32(START_INDEX);
        let element = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(ENTRY_LIST), crate::word_as(index))
        );
        let entry = e.mem.u32(element);
        if entry != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007a_a500,
                crate::interface::destroy::messagemenu_scalar_deleting_destructor(
                    e,
                    crate::word_as(Ptr::<()>::new(entry)),
                    1u32
                )
            );
        }
        let index = e.mem.u32(START_INDEX);
        engine_core::typed_call!(crate::ai::FAMILY, 0x006b_f8f0, crate::ai::methods::bs_simple_array_item_change_remove(e, crate::word_as(ENTRY_LIST), crate::word_as(index), true); words ENTRY_LIST, index, 1u32);
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_92a0,
        crate::interface::components::messagemenu_read_global_entry_list(e)
    ))
    .ptr::<()>()
    .is_null()
    {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_8df0,
            crate::interface::components::message_menu_close(e)
        );
    } else {
        if e.mem.u32(MESSAGE_MENU) != 0 {
            let me = e.mem.u32(MESSAGE_MENU);
            e.inline_helper()
                .call(0x007a_92e0, &args![Ptr::<()>::new(me)]);
        }
    }
}

// Typed from 007aafe0
pub fn messagemenu_update_std_string_find_chars(
    e: &mut Engine,
    this: u32,
    character: u32,
    pos: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let slot = frame.addr() + FIELD_C;
        e.mem.set_u32(slot, character);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_03d0,
            crate::forms::file_records::query_string_data(
                e,
                crate::word_as(this),
                crate::word_as(slot),
                crate::word_as(pos),
                crate::word_as(1u32)
            )
        )
    })
}

// Typed from 007ab000
pub fn messagemenu_query_frame_bytes(
    e: &mut Engine,
    this: u32,
    out: u32,
    pos: u32,
    count: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_B: u32 = 0xb;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let copy = e
            .call(0x007a_b230, &args![this, frame.addr() + FIELD_B])
            .u32();
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_b050,
            crate::interface::framed::messagemenu_update_allocator_copy(
                e,
                crate::word_as(out),
                crate::word_as(this),
                crate::word_as(pos),
                crate::word_as(count),
                crate::word_as(copy)
            ); inline);
    });
    out
}

// Typed from 007ab050
pub fn messagemenu_update_allocator_copy(
    e: &mut Engine,
    this: u32,
    source: u32,
    pos: u32,
    count: u32,
    allocator: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 0xc;
    let kept = e.with_stack(FRAME_BYTES, |e, frame| {
        let slot = frame.addr();
        e.mem.set_u32(slot, this);
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0065_de30,
            crate::facegen::unplaced_a_007::allocator_copy_construct(
                e,
                crate::word_as(slot),
                allocator
            )
        );
        e.mem.u32(slot)
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a7b0,
        crate::forms::debug_string::construct_proxy(e, crate::word_as(this), crate::word_as(kept))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0044_a730, crate::forms::debug_string::tidy(e, crate::word_as(this), false, 0u32); words this, 0u32, 0u32);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a580,
        crate::forms::debug_string::assign_range(
            e,
            crate::word_as(this),
            crate::word_as(source),
            crate::word_as(pos),
            crate::word_as(count)
        )
    );
    this
}

// Typed from 007ac9f0
pub fn fo_rendered_menu_race_sex_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RENDERED_MENU_VTABLE: u32 = 0x0107_59ec;
    const FIELD_D8: u32 = 0xd8;
    const ARGUMENT: u32 = 4;
    const NI_POINTER_DEFAULT_CONSTRUCT: u32 = 0x0066_94e0;
    const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
    const FIELD_E8: u32 = 0xe8;
    const FIELD_F8: u32 = 0xf8;
    const FIELD_FC: u32 = 0xfc;
    const FIELD_100: u32 = 0x100;
    const FIELD_104: u32 = 0x104;
    const FIELD_108: u32 = 0x108;
    const FIELD_10C: u32 = 0x10c;
    const FIELD_110: u32 = 0x110;
    const FIELD_11C: u32 = 0x11c;
    const FIELD_140: u32 = 0x140;
    let base = this.addr();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_aa20,
        crate::interface::run_007fa8d0::fn_007faa20(e, crate::word_as(this))
    );
    e.mem.set_u32(base, RENDERED_MENU_VTABLE);
    e.call(
        0x00ec_782f,
        &args![
            base + FIELD_D8,
            ARGUMENT,
            ARGUMENT,
            NI_POINTER_DEFAULT_CONSTRUCT,
            NI_POINTER_DESTRUCT
        ],
    );
    e.call(
        0x00ec_782f,
        &args![
            base + FIELD_E8,
            ARGUMENT,
            ARGUMENT,
            NI_POINTER_DEFAULT_CONSTRUCT,
            NI_POINTER_DESTRUCT
        ],
    );
    for slot in [
        FIELD_F8, FIELD_FC, FIELD_100, FIELD_104, FIELD_108, FIELD_10C,
    ] {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(base + slot),
                engine_core::Ptr::new(0)
            )
        );
    }
    for member in [FIELD_110, FIELD_11C, FIELD_140] {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, base + member)
        );
    }
    this
}

// Typed from 007af520
pub fn race_sex_menu_validate_hair_option_list(e: &mut Engine, this: Ptr) {
    const FIELD_34: u32 = 0x34;
    const ARGUMENT: u32 = 7;
    const FIELD_D8: u32 = 0xd8;
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_8: u32 = 8;
    const SETTING_23A0: u32 = 0x011d_23a0;
    const CAPTION_FORMAT: u32 = 0x0107_5b28;
    const ARGUMENT_2: u32 = 0x3e;
    const ARGUMENT_3: u32 = 2;
    const LIST_ITEM_TEMPLATE: u32 = 0x0107_5b10;
    let base = this.addr();
    let list = e.mem.u32(base + FIELD_34);
    let has_entry = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_4210,
        crate::interface::control::racesexmenu_update_list_advance_2(
            e,
            crate::word_as(list),
            crate::word_as(ARGUMENT)
        )
    ) != 0;
    let player_base = e.mem.u32(base + FIELD_D8);
    let male = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_0cc0,
        crate::forms::actor_base::get_sex(e, crate::word_as(player_base))
    ))
    .u32()
        == 0;
    if male && (!has_entry) {
        e.with_stack(FRAME_BYTES, |e, frame| {
            let text = frame.addr() + FIELD_8;
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_37b0,
                crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
            );
            let caption = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(SETTING_23A0))
            );
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, CAPTION_FORMAT, caption, ARGUMENT_2]); words text, CAPTION_FORMAT, caption, ARGUMENT_2);
            let name = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, text)
            );
            let list = e.mem.u32(base + FIELD_34);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007b_3d50,
                crate::interface::framed::menu_option_list_insert_menu_option(
                    e,
                    crate::word_as(list),
                    crate::word_as(ARGUMENT_3),
                    crate::word_as(name),
                    crate::word_as(LIST_ITEM_TEMPLATE),
                    crate::word_as(ARGUMENT)
                )
            );
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(text))
            );
        });
    } else {
        if has_entry && (!male) {
            let list = e.mem.u32(base + FIELD_34);
            engine_core::typed_call!(
                super::FAMILY,
                0x007b_3dd0,
                super::option_list::remove_option(e, list, ARGUMENT)
            );
        }
    }
}

// Typed from 007b1ae0
pub fn racesexmenu_invoke_player_node_getter(e: &mut Engine, _this: Ptr) {
    const PLAYER: u32 = 0x011d_ea3c;
    const ARGUMENT: u32 = 3;
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_4: u32 = 4;
    let player = e.mem.u32(PLAYER);
    let object = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 0u8); words player, 0u32);
    let scene = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(ARGUMENT))
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00b5_d9f0, crate::cell_refs::lighting::update_object_lighting(e, crate::word_as(scene), crate::word_as(object), 0u8); words scene, object, 0u32);
    e.with_stack(FRAME_BYTES, |e, frame| {
        let point = frame.addr() + FIELD_4;
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), 0.0f32, 0u8, 0u8); words point, 0.0f32, 0u32, 0u32);
        let scene = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, crate::word_as(ARGUMENT)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(scene), crate::word_as(point)));
    });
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
        let rendered = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_7af0,
            crate::interface::interface_cpp_p2::fn_00707af0(e, crate::word_as(interface))
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x007f_d660,
            super::rendered::scale_player(e, crate::word_as(rendered), 1.0f32)
        );
    }
}

// Typed from 007b3d50
pub fn menu_option_list_insert_menu_option(
    e: &mut Engine,
    this: Ptr,
    index: i32,
    caption: u32,
    template: u32,
    id: u32,
) -> Ptr {
    const RACE_SEX_MENU_ME: u32 = 0x011d_a634;
    const FIELD_78: u32 = 0x78;
    const P_TEMPLATE_TILE: u32 = 0x14;
    let me = e.mem.u32(RACE_SEX_MENU_ME);
    if (((caption == 0) || (me == 0)) || (e.mem.u32(me + FIELD_78) == 0))
        || (e.mem.u32(this.byte_add(P_TEMPLATE_TILE).addr()) == 0)
    {
        return Ptr::<()>::new(0);
    }
    let mut node = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    let mut index = index;
    while (node != 0) && (index != 0) {
        node = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x007b_52d0,
            crate::multibound::getters::next_position(
                e,
                crate::word_as(this),
                crate::word_as(node)
            )
        );
        index = index.wrapping_sub(1);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x007b_4650,
        super::option_list::add_option(e, this, caption, template, id, node)
    )
}

// Typed from 007b5180
pub fn race_sex_menu_choose_default_preset(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const ARGUMENT_2: u32 = 0x18;
    const FIELD_C4: u32 = 0xc4;
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    let base = this.addr();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_f610,
        crate::interface::operations::race_sex_menu_make_preset_head_list(e, crate::word_as(this))
    );
    let list = e.mem.u32(base + FIELD_30);
    let option = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_4210,
        crate::interface::control::racesexmenu_update_list_advance_2(
            e,
            crate::word_as(Ptr::<()>::new(list)),
            crate::word_as(ARGUMENT_2)
        ); inline);
    e.mem.set_u32(base + FIELD_C4, option);
    let min = e.with_stack(FRAME_BYTES, |e, range| {
        let option = e.mem.u32(base + FIELD_C4);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007b_3840,
            crate::interface::control::racesexmenu_update_get_float_trait(
                e,
                crate::word_as(Ptr::<()>::new(option)),
                range.addr(),
                crate::word_as(range.addr() + FIELD_4)
            ); inline);
        e.mem.i32(range.addr())
    });
    let option = e.mem.u32(base + FIELD_C4);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3760, crate::interface::character_menus::menu_option_set_value(e, crate::word_as(Ptr::<()>::new(option)), crate::word_as(min)); inline);
    e.inline_helper().call(0x007b_4b50, &args![this]);
    e.mem.set_u32(base + FIELD_C4, 0);
}

// Typed from 007c56e0
pub fn slotmachinemenu_update_random(e: &mut Engine, this: Ptr) -> u32 {
    const COUNT: u32 = 3;
    const REEL_RESULTS: u32 = 0xe8;
    const VALUE: u32 = 4;
    const REEL_START: u32 = 0xdc;
    const I_NUM_ACTIVE_SYMBOLS: u32 = 0xd0;
    const STRIDE: i32 = 2;
    const ACTIVE_SYMBOLS: u32 = 0x2c;
    const STRIDE_2: u32 = 4;
    let base = this.addr();
    for reel in 0..COUNT {
        let last = e.mem.u32((base + REEL_RESULTS) + VALUE * reel);
        e.mem.set_u32((base + REEL_START) + VALUE * reel, last);
        let symbols = e.mem.i32(this.byte_add(I_NUM_ACTIVE_SYMBOLS).addr());
        let limit = u32::from_ne_bytes(symbols.wrapping_mul(STRIDE).wrapping_sub(1).to_ne_bytes());
        let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_4460,
            crate::ai::operations::playercharacter_query_in_order(
                e,
                crate::word_as(0u32),
                crate::word_as(limit)
            )
        ))
        .u32();
        let symbol = e.mem.u32(
            base.wrapping_add(ACTIVE_SYMBOLS)
                .wrapping_add(index.wrapping_mul(STRIDE_2)),
        );
        e.mem.set_u32((base + REEL_RESULTS) + VALUE * reel, symbol);
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x007c_5760, crate::interface::character_menus::slot_machine_menu_interpret_spin(e, crate::word_as(this)); inline)).u32()
}

// Typed from 007ca530
pub fn specialbookmenu_invoke_special_book_menu(e: &mut Engine, item: u32) {
    const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
    const AVAILABLE_POINTS: u32 = 0x58;
    const FIELD_4: u32 = 4;
    const FIELD_1B0: u32 = 0x1b0;
    const SLOT: u32 = 0xfc;
    const FIELD_1B4: u32 = 0x1b4;
    const FIELD_1B8: u32 = 0x1b8;
    let used = {
        let words = args![Ptr::<()>::new(e.mem.u32(SPECIAL_BOOK_MENU))];
        e.inline_helper().call(0x0079_4d80, &words)
    }
    .u32();
    let left = i32::from_ne_bytes(
        ((e.mem.u32(e.mem.u32(SPECIAL_BOOK_MENU) + AVAILABLE_POINTS)).wrapping_sub(used))
            .to_ne_bytes(),
    );
    let property = e.mem.u32(item + FIELD_4);
    if left > 1 {
        let image = {
            let slot = e.mem.u32(SPECIAL_BOOK_MENU) + FIELD_1B0;
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, slot)
            )
        };
        e.vcall(property, SLOT, &args![0u32, image]);
    } else {
        if left == 1 {
            let image = {
                let slot = e.mem.u32(SPECIAL_BOOK_MENU) + FIELD_1B4;
                engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, slot)
                )
            };
            component_show_texture(e, property, image);
        } else {
            if left == 0 {
                let image = {
                    let slot = e.mem.u32(SPECIAL_BOOK_MENU) + FIELD_1B8;
                    engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0055_9450,
                        engine_core::typed::leaf::word_at_0(e, slot)
                    )
                };
                component_show_texture(e, property, image);
            }
        }
    }
}

// Typed from 007cb5b0
pub fn startmenu_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_START_MENU: u32 = 0x0107_6d1c;
    const ARGUMENT: u32 = 0x40;
    const VOLUME_OBJECT: u32 = 0x011d_9774;
    const ARGUMENT_2: u32 = 0x7d0;
    const CALLBACK_OWNER: u32 = 0x011d_e134;
    const START_MENU: u32 = 0x011d_aac0;
    const SCRIPT_LIST: u32 = 0x011d_abd8;
    const FIELD_1B8: u32 = 0x1b8;
    const FIELD_174: u32 = 0x174;
    const FIELD_144: u32 = 0x144;
    const FIELD_114: u32 = 0x114;
    const FIELD_E4: u32 = 0xe4;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_84: u32 = 0x84;
    e.mem.set_u32(this.addr(), VTABLE_START_MENU);
    if component_menu_flag(e, this, ARGUMENT) {
        let volume = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0410,
            crate::cell_refs::methods::tes_query_setting_value_address_float(
                e,
                crate::word_as(VOLUME_OBJECT)
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0077_e430,
            crate::interface::hud_main_menu::fn_0077e430(e, crate::word_as(volume))
        );
    }
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_bc00,
        crate::dispatch::forward::forward_14(e, crate::word_as(audio))
    );
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_edf0,
        crate::dispatch::xui::xui_up(e)
    ) {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0076_1460, crate::interface::fields::creditsmenu_write_global_u8(e, 0u8); words 0u32);
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x0083_0680,
            crate::audio::media::fn_00830680(e, crate::word_as(ARGUMENT_2), crate::word_as(0u32))
        );
    }
    let owner = e.mem.u32(CALLBACK_OWNER);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0085_1540,
        crate::save::manager_ops::fn_00851540(e, crate::word_as(owner))
    );
    e.mem.set_u32(START_MENU, 0u32);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(SCRIPT_LIST)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007c_b710,
        crate::interface::methods::startmenu_construct(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007c_b7a0,
        crate::interface::methods::startmenu_initialize_globals(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(FIELD_1B8)))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_7d30,
        crate::interface::operations::list_box_file_entry_destruct(
            e,
            crate::word_as(this.byte_add(FIELD_174))
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0076_43c0,
        crate::interface::operations::dialogmenu_destruct(
            e,
            crate::word_as(this.byte_add(FIELD_144))
        )
    );
    for offset in [FIELD_114, FIELD_E4, FIELD_B4, FIELD_84] {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007c_b560,
            crate::dispatch::forward::startmenu_forward_list_box_base_destroy(
                e,
                crate::word_as(this.byte_add(offset))
            )
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 007cfd20
pub fn start_menu_update_can_load_status(e: &mut Engine, this: Ptr) {
    const ENABLED_TRAIT: u32 = 0x1d0;
    const FIELD_1C4: u32 = 0x1c4;
    const FIELD_1C0: u32 = 0x1c0;
    let enabled_trait = e.mem.u32(this.byte_add(ENABLED_TRAIT).addr());
    for offset in [FIELD_1C4, FIELD_1C0] {
        let tile = e.mem.u32(this.addr() + offset);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(enabled_trait),
                crate::word_as(1u32)
            )
        );
    }
}

// Typed from 007d3b60
pub fn start_menu_prep_save_load(e: &mut Engine, this: Ptr) {
    const LIST_SAVE_LOAD: u32 = 0x174;
    const NEW_SAVE_TEMPLATE: u32 = 0x0107_6fbc;
    const SETTING: u32 = 0x011d_39c0;
    const TRAIT_0FC4: u32 = 0xfc4;
    const ENABLED_TRAIT: u32 = 0x1d0;
    const FADE_TARGET_VALUE: u32 = 0x0101_2054;
    const TILE_SAVE_LOAD_CONTAINER: u32 = 6;
    const TRAIT_DEFAULT: u32 = 0x8000_0000;
    const TILE_BACK_BUTTON: u32 = 5;
    const SETTING_2: u32 = 0x011d_29e8;
    const TILE_DEFAULTS_BUTTON: u32 = 4;
    const TILES: u32 = 0x28;
    const VALUE: u32 = 4;
    const TRAIT_0FAF: u32 = 0xfaf;
    const FLAG_LOADING_SAVEGAMES: u32 = 0x0010_0000;
    let list = this.byte_add(LIST_SAVE_LOAD);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x007d_6e70,
        crate::bs_core::xgamerprofile::xgamer_profile_instance(e, crate::word_as(list))
    ))
    .bool()
    {
        let item = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_7da0,
            crate::interface::menu_lists::file_entry_add_item(
                e,
                crate::word_as(list),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(NEW_SAVE_TEMPLATE)
            )
        );
        let text = component_setting_text(e, SETTING);
        component_set_string(e, item, TRAIT_0FC4, text, true);
        let enabled_trait = e.mem.u32(this.byte_add(ENABLED_TRAIT).addr());
        component_set_int_2(e, item, enabled_trait, 0);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d_8810, crate::interface::menu_lists::file_entry_set_enabled(e, list, 1u8); words list, true);
        let fade_value = e.mem.f32(FADE_TARGET_VALUE);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(this), crate::word_as(TILE_SAVE_LOAD_CONTAINER), true, crate::word_as(TRAIT_DEFAULT), crate::word_as(fade_value)); inline);
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(this), crate::word_as(TILE_BACK_BUTTON), true, crate::word_as(TRAIT_DEFAULT), crate::word_as(fade_value)); inline);
        let text = component_setting_text(e, SETTING_2);
        let defaults_button = Ptr::<()>::new(
            e.mem
                .u32((this.addr() + TILES) + VALUE * TILE_DEFAULTS_BUTTON),
        );
        component_set_string(e, defaults_button, TRAIT_0FC4, text, true);
        let back_button =
            Ptr::<()>::new(e.mem.u32((this.addr() + TILES) + VALUE * TILE_BACK_BUTTON));
        component_set_int_2(e, back_button, TRAIT_0FAF, 0);
        component_set_flag_2(e, this, FLAG_LOADING_SAVEGAMES, true);
    } else {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_8450,
            crate::interface::menu_lists::filter_files(e, crate::word_as(list), 0u32)
        );
        e.inline_helper().call(0x007d_3c70, &args![this]);
    }
}

// Typed from 007d4c50
pub fn startmenu_invoke_close_message_menu(
    e: &mut Engine,
    index: i32,
    count: i32,
    _unused_3: u32,
    name: u32,
) {
    const START_MENU_INSTANCE: u32 = 0x011d_aac0;
    const FRAME_BYTES: u32 = 0x80;
    const ARGUMENT: u32 = 0x80;
    const LIST_DOWNLOADS: u32 = 0x144;
    if (index == (-1)) && (count == (-1)) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_4000,
            crate::interface::interface_cpp::interface_close_message_menu(e)
        );
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_4bc0,
            crate::interface::components::startmenu_invoke_list_count(e, crate::word_as(menu))
        );
    } else {
        let wide_name = engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00b0_08d0,
            crate::archives::file_cache::package_name(e, crate::word_as(name))
        );
        e.with_stack(FRAME_BYTES, |e, narrow| {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_acb2,
                crate::crt::misc2::wcstombs(
                    e,
                    crate::word_as(narrow),
                    crate::word_as(wide_name),
                    crate::word_as(ARGUMENT)
                )
            );
            let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
            let downloads = menu.byte_add(LIST_DOWNLOADS);
            engine_core::typed_call!(crate::interface::FAMILY, 0x0076_4430, crate::interface::inventory_dialog::list_box_int_add_item(e, crate::word_as(downloads), crate::word_as(0u32), crate::word_as(narrow), crate::word_as(0u32), crate::word_as(0u32)); registers downloads, 0u32, narrow, 0u32, 0u32);
        });
    }
}

// Typed from 007d4ce0
pub fn start_menu_display_option(e: &mut Engine, this: Ptr, option: u32, tile: u32) {
    const FRAME_BYTES: u32 = 4;
    const LIST_OPTIONS: u32 = 0x114;
    const I_VAL: u32 = 0x14;
    const E_TYPE: u32 = 0x1c;
    const I_NUM_SETTINGS: u32 = 0x20;
    const LIMIT: i32 = 2;
    const TRAIT_1004: u32 = 0x1004;
    const P_VALUE_STRINGS: u32 = 0x28;
    const VALUE: u32 = 4;
    const TRAIT_1006: u32 = 0x1006;
    const ARGUMENT: i32 = 2;
    let mut tile = tile;
    if (option != 0) && (tile == 0) {
        let found = e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), option);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007a_22d0,
                crate::interface::lanes::list_box_get_tile_for(
                    e,
                    crate::word_as(this.byte_add(LIST_OPTIONS)),
                    crate::word_as(slot)
                )
            )
            .addr()
        });
        tile = found;
    }
    if (option == 0) || (tile == 0) {
        return;
    }
    let tile = Ptr::<()>::new(tile);
    let option = Ptr::<()>::new(option);
    let value = e.mem.i32(option.byte_add(I_VAL).addr());
    let kind = e.mem.i32(option.byte_add(E_TYPE).addr());
    let count = e.mem.u32(option.byte_add(I_NUM_SETTINGS).addr());
    if kind == LIMIT {
        component_set_int_2(e, tile, TRAIT_1004, value);
    } else {
        let strings = e.mem.u32(option.byte_add(P_VALUE_STRINGS).addr());
        if ((strings != 0) && (value >= 0))
            && ((u32::from_ne_bytes(value.to_ne_bytes())) <= count.wrapping_sub(1))
        {
            let text = e
                .mem
                .u32(strings + (VALUE * u32::from_ne_bytes(value.to_ne_bytes())));
            component_set_string(e, tile, TRAIT_1004, text, true);
        }
    }
    if kind == 0 {
        component_set_int_2(e, tile, TRAIT_1006, 1);
    } else {
        if value == 0 {
            component_set_int_2(e, tile, TRAIT_1006, ARGUMENT);
        } else {
            if value == i32::from_ne_bytes(count.wrapping_sub(1).to_ne_bytes()) {
                component_set_int_2(e, tile, TRAIT_1006, 0);
            } else {
                component_set_int_2(e, tile, TRAIT_1006, 1);
            }
        }
    }
}

// Typed from 007d5f80
pub fn start_menu_hide_options_container(e: &mut Engine, this: Ptr) {
    const TILE_VERSION_TEXT: u32 = 0xa;
    const TILES: u32 = 0x28;
    const VALUE: u32 = 4;
    const TRAIT_0FA3: u32 = 0xfa3;
    const LIST_OPTIONS: u32 = 0x114;
    const FADE_TARGET_VALUE: u32 = 0x0101_2054;
    const TILE_OPTIONS_CONTAINER: u32 = 2;
    const TRAIT_DEFAULT: u32 = 0x8000_0000;
    const FLAG_ACTION_MAPPING: u32 = 0x1000;
    const ACTION_MAPPING_ITEM_FN: u32 = 0x007c_e970;
    const RECORD: u32 = 0x7fff_ffff;
    const TILE_DEVICE_BUTTON: u32 = 0xf;
    const TRAIT_1004: u32 = 0x1004;
    const TILE_CONTROLS_HEADER: u32 = 0x10;
    let version = Ptr::<()>::new(e.mem.u32((this.addr() + TILES) + VALUE * TILE_VERSION_TEXT));
    component_set_int_2(e, version, TRAIT_0FA3, 0);
    let options = this.byte_add(LIST_OPTIONS);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_74f0, crate::interface::menu_lists::option_set_enabled(e, options, 0u8); words options, false);
    let fade_value = e.mem.f32(FADE_TARGET_VALUE);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(this), crate::word_as(TILE_OPTIONS_CONTAINER), false, crate::word_as(TRAIT_DEFAULT), crate::word_as(fade_value)); inline);
    if component_get_flag(e, this, FLAG_ACTION_MAPPING) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_14c0,
            crate::interface::barter_menu::fn_007314c0(
                e,
                crate::word_as(this.byte_add(LIST_OPTIONS)),
                crate::word_as(ACTION_MAPPING_ITEM_FN),
                crate::word_as(0u32),
                crate::word_as(RECORD)
            )
        );
        component_set_flag_2(e, this, FLAG_ACTION_MAPPING, false);
        let device_button = Ptr::<()>::new(
            e.mem
                .u32((this.addr() + TILES) + VALUE * TILE_DEVICE_BUTTON),
        );
        component_set_int_2(e, device_button, TRAIT_1004, 0);
        let header = Ptr::<()>::new(
            e.mem
                .u32((this.addr() + TILES) + VALUE * TILE_CONTROLS_HEADER),
        );
        component_set_int_2(e, header, TRAIT_0FA3, 0);
    }
}

// Typed from 007d67b0
pub fn start_menu_initialize_save_load_list_item(e: &mut Engine, tile: Ptr, entry: Ptr) {
    const TRAIT_NAME_INITIALIZED: u32 = 0x0107_7058;
    const SETTING: u32 = 0x011d_3f10;
    const TRAIT_1004: u32 = 0x1004;
    const SETTING_2: u32 = 0x011d_4e1c;
    const SETTING_3: u32 = 0x011d_4e04;
    const FRAME_BYTES: u32 = 0x1c;
    const FIELD_8: u32 = 8;
    const FORMAT_SAVE_NUMBER: u32 = 0x0107_7050;
    const SETTING_4: u32 = 0x011d_46e4;
    const TRAIT_1005: u32 = 0x1005;
    if tile.is_null() || entry.is_null() {
        return;
    }
    let initialized = component_user_trait(e, TRAIT_NAME_INITIALIZED);
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(initialized))
    ) {
        return;
    }
    if (engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_6af0,
        crate::save::save_file::is_autosave(e, crate::word_as(entry))
    ) != 0)
    {
        let text = component_setting_text(e, SETTING);
        component_set_string(e, tile, TRAIT_1004, text, true);
    } else {
        if (engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_6ad0,
            crate::save::save_file::fn_00846ad0(e, crate::word_as(entry))
        ) != 0)
        {
            let text = component_setting_text(e, SETTING_2);
            component_set_string(e, tile, TRAIT_1004, text, true);
        } else {
            if (engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_6b10,
                crate::save::save_file::fn_00846b10(e, crate::word_as(entry))
            ) != 0)
            {
                let text = component_setting_text(e, SETTING_3);
                component_set_string(e, tile, TRAIT_1004, text, true);
            } else {
                e.with_stack(FRAME_BYTES, |e, frame| {
                    let text_object = frame.addr() + FIELD_8;
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37b0,
                        crate::magic::lifecycle::calendar_get_date_string(
                            e,
                            crate::word_as(text_object)
                        )
                    );
                    let number = engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x007d_6950,
                        crate::interface::lifecycle::startmenu_query_file_entry_load_data_4(
                            e,
                            crate::word_as(entry)
                        )
                    );
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text_object, FORMAT_SAVE_NUMBER, number]); words text_object, FORMAT_SAVE_NUMBER, number);
                    let characters = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0055_9450,
                        engine_core::typed::leaf::word_at_0(e, text_object)
                    );
                    component_set_string(e, tile, TRAIT_1004, characters, true);
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37d0,
                        crate::magic::lifecycle::destruct(e, crate::word_as(text_object))
                    );
                });
            }
        }
    }
    let location = if (engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_6b30,
        crate::save::save_file::is_corrupt(e, crate::word_as(entry))
    ) != 0)
    {
        component_setting_text(e, SETTING_4)
    } else {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_6970,
            crate::interface::lifecycle::startmenu_query_file_entry_load_data_5(
                e,
                crate::word_as(entry)
            )
        )
    };
    component_set_string(e, tile, TRAIT_1005, location, true);
    let initialized = component_user_trait(e, TRAIT_NAME_INITIALIZED);
    component_set_int_2(e, tile, initialized, 1);
}

// Typed from 007d6c90
pub fn start_menu_end_credits(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 8;
    const FRAME_BYTES: u32 = 0x40;
    const ARGUMENT_2: u32 = 0x40;
    const FORMAT_CREDITS_MEDIA: u32 = 0x0107_6f3c;
    const ARGUMENT_3: u32 = 0x3e8;
    const FLAG_FADE_IN: u32 = 0x10;
    const FLAG_SHOWING_CREDITS: u32 = 0x0001_0000;
    const FLAG_BYTE_MAIN_LIST: u32 = 0x011d_aacd;
    const TES_GLOBAL_POINTER: u32 = 0x011c_3f3c;
    if component_get_flag(e, this, 1) {
        return;
    }
    if engine_core::typed_call!(crate::audio::FAMILY, 0x0083_0750, crate::audio::media::fallout_audio_media_media_is_playing(e, crate::word_as(ARGUMENT), true); words ARGUMENT, 1u32)
    {
        e.with_stack(FRAME_BYTES, |e, path| {
            engine_core::typed_call!(crate::crt::FAMILY, 0x0040_3d30, crate::crt::mem::memset_wrapper(e, crate::word_as(path), crate::word_as(0u32), crate::word_as(ARGUMENT_2)));
            e.call(0x0040_6d00, &args![path, ARGUMENT_2, FORMAT_CREDITS_MEDIA]);
            engine_core::typed_call!(crate::interface::FAMILY, 0x0076_1460, crate::interface::fields::creditsmenu_write_global_u8(e, 1u8); words 1u32);
            engine_core::typed_call!(crate::audio::FAMILY, 0x0083_00c0, crate::audio::media::fn_008300c0(e, crate::word_as(ARGUMENT), crate::word_as(path), crate::word_as(ARGUMENT_3), 1u8, 1u8, 0.0f32, 0u32); words ARGUMENT, path, ARGUMENT_3, 1u32, 1u32, 0.0f32, 0u32);
            engine_core::typed_call!(crate::audio::FAMILY, 0x0083_04c0, crate::audio::media::fn_008304c0(e));
        });
    }
    component_set_flag_2(e, this, FLAG_FADE_IN, true);
    component_set_flag_2(e, this, FLAG_SHOWING_CREDITS, false);
    e.mem.set_u8(FLAG_BYTE_MAIN_LIST, 1);
    let global = e.mem.u32(TES_GLOBAL_POINTER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_dce0,
        crate::forms::fields::tesdatahandler_write_f32_at_24(e, crate::word_as(global), 0.0f32)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_cfc0,
        crate::interface::operations::loading_menu_suspend_background_thread(e)
    );
}

// Typed from 007d9e80
pub fn startmenu_invoke_array_element_destroy(
    e: &mut Engine,
    _unused_this: Ptr,
    elements: u32,
    count: u32,
) {
    const STRIDE: u32 = 0xc;
    for index in 0..count {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_a3f0,
            crate::scripts::tesscript::fn_005aa3f0(
                e,
                crate::word_as(index.wrapping_mul(STRIDE).wrapping_add(elements)),
                0u32
            )
        );
    }
}

// Typed from 007da1a0
pub fn start_menu_invoke_place(e: &mut Engine, _this: Ptr, place: u32, count: u32) {
    const ARGUMENT: u32 = 0xc;
    const STRIDE: u32 = 0xc;
    const FIELD_1: u32 = 1;
    let mut i = 0u32;
    while i < count {
        let element = e
            .call(
                0x006e_6da0,
                &args![ARGUMENT, i.wrapping_mul(STRIDE).wrapping_add(place)],
            )
            .u32();
        if element != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_a240,
                crate::interface::lifecycle::start_menu_video_res_video_res(
                    e,
                    crate::word_as(Ptr::<()>::new(element))
                )
            );
        }
        i += FIELD_1;
    }
}

// Typed from 007e5540
pub fn surgerymenu_get_limit(_e: &mut Engine, _this: Ptr, condition: i32) -> u32 {
    const LIMIT: i32 = 0x64;
    const LIMIT_2: i32 = 0x4b;
    const LIMIT_3: i32 = 0x32;
    const VALUE: u32 = 2;
    const LIMIT_4: i32 = 0x19;
    const VALUE_2: u32 = 3;
    const VALUE_3: u32 = 4;
    if condition >= LIMIT {
        0
    } else {
        if condition >= LIMIT_2 {
            1
        } else {
            if condition >= LIMIT_3 {
                VALUE
            } else {
                if condition >= LIMIT_4 {
                    VALUE_2
                } else {
                    VALUE_3
                }
            }
        }
    }
}

// Typed from 007e71b0
pub fn trait_menu_update_point_counter(e: &mut Engine, this: Ptr) {
    const MAX_POINTS: u32 = 0x50;
    const CURR_POINTS: u32 = 0x4c;
    const COUNTER_FORMAT_ONE: u32 = 0x011d_4558;
    const COUNTER_FORMAT_MANY: u32 = 0x011d_2c10;
    const FRAME_BYTES: u32 = 0x40;
    const ARGUMENT: u32 = 0x40;
    const ARGUMENT_2: u32 = 4;
    const TILES: u32 = 0x28;
    const VALUE: u32 = 4;
    const ARGUMENT_3: u32 = 0xfc4;
    const ARGUMENT_4: u32 = 0xfa3;
    let base = this.addr();
    let left = e
        .mem
        .u32(base + MAX_POINTS)
        .wrapping_sub(e.mem.u32(base + CURR_POINTS));
    let format_setting = if left == 1 {
        COUNTER_FORMAT_ONE
    } else {
        COUNTER_FORMAT_MANY
    };
    e.with_stack(FRAME_BYTES, |e, buffer| {
        let format = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(format_setting)));
        e.call(0x0040_6d00, &args![buffer, ARGUMENT, format, left]);
        let tile = e.mem.u32((base + TILES) + VALUE * ARGUMENT_2);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(ARGUMENT_3), crate::word_as(buffer), 1u8); words tile, ARGUMENT_3, buffer, 1u32);
        let tile = e.mem.u32((base + TILES) + VALUE * ARGUMENT_2);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(tile), crate::word_as(ARGUMENT_4), crate::word_as(1u32)));
    });
}

// Typed from 007f68a0
pub fn vatsmenu_invoke_convert_4_a3_e00(e: &mut Engine, this: u32, point: u32) {
    const FRAME_BYTES: u32 = 0x20;
    e.with_stack(FRAME_BYTES, |e, local| {
        let local = local.addr();
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, local)
        );
        let converted = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(local), crate::word_as(point))
        )
        .addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f90,
            crate::cell_refs::operations::hk_length_call_member_hk_length(
                e,
                crate::word_as(this),
                crate::word_as(converted)
            )
        );
    });
}

// Typed from 007f7ce0
pub fn fo_pipboy_manager_destruct(e: &mut Engine, this: Ptr) {
    const FO_PIPBOY_MANAGER_VTABLE: u32 = 0x0107_80ac;
    const FIELD_154: u32 = 0x154;
    const KNOBS: u32 = 0x100;
    const BUTTON_GLOWS: u32 = 0xf4;
    const BUTTONS: u32 = 0xe8;
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 3;
    const NI_POINTER_DESTRUCT: u32 = 0x0045_cec0;
    const FIELD_E4: u32 = 0xe4;
    const FIELD_E0: u32 = 0xe0;
    const FIELD_DC: u32 = 0xdc;
    const FIELD_D8: u32 = 0xd8;
    let t = this.addr();
    e.mem.set_u32(t, FO_PIPBOY_MANAGER_VTABLE);
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5ea0,
        crate::interface::interface_cpp_p2::interface_is_in_game_loading_menu_open(e)
    ) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_3610,
            crate::interface::interface_cpp::interface_hide_menus(e)
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(t + FIELD_154))
    );
    for array in [KNOBS, BUTTON_GLOWS, BUTTONS] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(t + array),
                crate::word_as(ARGUMENT),
                crate::word_as(ARGUMENT_2),
                crate::word_as(NI_POINTER_DESTRUCT)
            )
        );
    }
    for offset in [FIELD_E4, FIELD_E0, FIELD_DC, FIELD_D8] {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(t + offset))
        );
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_ad10,
        crate::interface::framed::fo_rendered_menu_destruct(e, crate::word_as(this))
    );
}

// Typed from 007f7e00
pub fn fo_pipboy_manager_update_ni_pointer_assign(e: &mut Engine, this: Ptr) {
    const FIELD_D8: u32 = 0xd8;
    const FIELD_DC: u32 = 0xdc;
    const FIELD_E4: u32 = 0xe4;
    const COUNT: u32 = 3;
    const BUTTONS: u32 = 0xe8;
    const BUTTON_GLOWS: u32 = 0xf4;
    const KNOBS: u32 = 0x100;
    const VALUE: u32 = 4;
    const KNOB_POSITIONS: u32 = 0x10c;
    const KNOB_TARGETS: u32 = 0x118;
    const KNOB_RATES: u32 = 0x124;
    const FIELD_E0: u32 = 0xe0;
    let t = this.addr();
    for offset in [FIELD_D8, FIELD_DC, FIELD_E4] {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(t + offset),
                engine_core::Ptr::new(0)
            )
        );
    }
    for i in 0..COUNT {
        for array in [BUTTONS, BUTTON_GLOWS, KNOBS] {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as((t + array) + VALUE * i),
                    engine_core::Ptr::new(0)
                )
            );
        }
        for array in [KNOB_POSITIONS, KNOB_TARGETS, KNOB_RATES] {
            e.mem.set_f32((t + array) + VALUE * i, 0.0f32);
        }
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(t + FIELD_E0),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_adf0,
        crate::interface::framed::fo_rendered_menu_clear(e, crate::word_as(this))
    );
}

// Typed from 007f7f40
pub fn fo_pipboy_manager_reset_colors(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, color| {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(color),
                0.0f32,
                0.0f32,
                0.0f32,
                0.0f32
            )
        );
        let colors = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_8b60,
            crate::interface::operations::system_color_manager_get_instance(e)
        )
        .addr();
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_9060,
            crate::interface::operations::system_color_manager_get_color(
                e,
                crate::word_as(colors),
                crate::word_as(ARGUMENT),
                crate::word_as(color)
            )
        ) {
            e.inline_helper()
                .call(0x007f_7fe0, &args![this, color.addr()]);
            e.inline_helper()
                .call(0x007f_7fb0, &args![this, color.addr()]);
            engine_core::typed_call!(super::FAMILY, 0x007f_9840, super::pipboy::init_light(e, this); inline);
        }
    });
}

// Typed from 007f8010
pub fn fo_pipboy_manager_on_menu_open(e: &mut Engine, this: Ptr) {
    const MASK: u32 = 0xff;
    const MENU_OPEN_BYTE: u32 = 0x011d_890a;
    const PIPBOY_OPEN: u32 = 0x011d_b378;
    const HUM_SOUND: u32 = 0x154;
    const SOUND_HANDLE_SIZE: u32 = 0xc;
    const SOUND_HUM: u32 = 0x0107_8100;
    const ARGUMENT: u32 = 0x31;
    const BURST_FLOAT: u32 = 0x0101_6248;
    const SETTING: u32 = 0x011d_b43c;
    const SETTING_2: u32 = 0x011d_b480;
    if (engine_core::typed_call!(crate::ai::FAMILY, 0x0097_4d90, crate::ai::movement::byte_at_28(e, crate::word_as(this)); registers this).u32() & MASK) == 0 {
        return;
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x007f_a8d0, crate::interface::operations::fo_rendered_menu_invoke_set_app_culled(e, crate::word_as(this), 0u8); words this, 0u32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_7f40,
        crate::interface::framed::fo_pipboy_manager_reset_colors(e, crate::word_as(this)); inline);
    e.mem.set_u8(MENU_OPEN_BYTE, 1u8);
    e.mem.set_u8(PIPBOY_OPEN, 1u8);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0070_2c80, crate::interface::interface_cpp::interface_isolate_menu_elements(e, 1u8, 1u8); words 1u32, 1u32);
    let hum = this.addr() + HUM_SOUND;
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_88f0,
        crate::bs_audio::handle::stop(e, crate::word_as(hum))
    );
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8d10,
        crate::bs_audio::handle::release(e, crate::word_as(hum))
    );
    e.with_stack(SOUND_HANDLE_SIZE, |e, temporary| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let found = e
            .call(0x00ad_7550, &args![audio, temporary, SOUND_HUM, ARGUMENT])
            .u32();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(hum),
                crate::word_as(found)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(hum), crate::word_as(0u32))
    );
    let last = engine_core::x87::x87_quiet_bits(e.mem.u32(BURST_FLOAT));
    let second = component_setting_float_bits(e, SETTING);
    let first = component_setting_float_bits(e, SETTING_2);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_b150,
        crate::interface::streams::fo_rendered_menu_trigger_burst(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(last)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_b040,
        crate::interface::methods::fo_rendered_menu_on_menu_open(e, crate::word_as(this))
    );
    let modifier = e.call(0x005d_2860, &args![]).u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_9c90,
        crate::cell_refs::scene_effects::form_stop(e, crate::word_as(modifier))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_8160,
        crate::interface::methods::fopipboymanager_set_open_state(e, 0u32)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_e8c0,
        crate::forms::fields::write_flare_fade_in(e, crate::word_as(0.0f32.to_bits()))
    );
}

// Typed from 007fa010
pub fn fopipboymanager_invoke_pipboy_state(e: &mut Engine, this: Ptr, button: u32) {
    const COUNT: u32 = 3;
    const BUTTON_GLOW: u32 = 0xf4;
    const VALUE: u32 = 4;
    const STRIDE: u32 = 4;
    const STEP: u32 = 0xf0;
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_4d90,
        crate::ai::movement::byte_at_28(e, crate::word_as(this))
    ) == 0
    {
        return;
    }
    for index in 0..COUNT {
        let slot = (this.addr() + BUTTON_GLOW) + VALUE * index;
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, slot)
        )) != 0
        {
            let glow = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, slot)
            );
            engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(glow), 1u8); words glow, 1u32);
        }
    }
    if button != 0 {
        let slot = this
            .addr()
            .wrapping_add(button.wrapping_mul(STRIDE))
            .wrapping_add(STEP);
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, slot)
        )) != 0
        {
            let glow = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, slot)
            );
            engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(glow), 0u8); words glow, 0u32);
        }
    }
}

// Typed from 007fad10
pub fn fo_rendered_menu_destruct(e: &mut Engine, this: Ptr) {
    const FO_RENDERED_MENU_VTABLE: u32 = 0x0107_841c;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_BC: u32 = 0xbc;
    const FIELD_24: u32 = 0x24;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    let t = this.addr();
    e.mem.set_u32(t, FO_RENDERED_MENU_VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_adf0,
        crate::interface::framed::fo_rendered_menu_clear(e, crate::word_as(this)); inline);
    for offset in [
        FIELD_D4, FIELD_BC, FIELD_24, FIELD_1C, FIELD_14, FIELD_10, FIELD_C, FIELD_8, FIELD_4,
    ] {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(t + offset))
        );
    }
}

// Typed from 007fadf0
pub fn fo_rendered_menu_clear(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_24: u32 = 0x24;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_28: u32 = 0x28;
    let t = this.addr();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_c6f0,
        crate::interface::methods::fo_rendered_menu_clear_menu_light(e, crate::word_as(this))
    );
    for offset in [
        FIELD_4, FIELD_14, FIELD_C, FIELD_10, FIELD_1C, FIELD_24, FIELD_D4,
    ] {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(t + offset),
                engine_core::Ptr::new(0)
            )
        );
    }
    e.mem.set_u8(t + FIELD_28, 0);
}

// Typed from 007fe950
pub fn forendered_menu_race_sex_light_button(e: &mut Engine, this: Ptr, index: u32) {
    const COUNT: u32 = 4;
    const FIELD_E8: u32 = 0xe8;
    const VALUE: u32 = 4;
    let me = this.addr();
    for i in 0..COUNT {
        let glow = {
            let slot = (me + FIELD_E8) + VALUE * i;
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, slot)
            )
        };
        if glow != 0 {
            let culled = u32::from(i != index);
            let glow = {
                let slot = (me + FIELD_E8) + VALUE * i;
                engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, slot)
                )
            };
            engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(glow), crate::word_as(culled)); words glow, culled);
        }
    }
}

// Typed from 007feb40
pub fn get_count(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    const COUNT: u32 = 4;
    const FIELD_C0: u32 = 0xc0;
    const VALUE: u32 = 4;
    for i in 0..COUNT {
        let word = e.mem.u32((this.addr() + FIELD_C0) + VALUE * i);
        e.mem.set_u32(out + VALUE * i, word);
    }
    out
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_fda0, animatingtext_update_free(Ptr)),
        entry!(
            0x0071_3da0,
            interface_manager_add_tile_to_update_list(Ptr, u32)
        ),
        entry!(
            0x0071_3de0,
            interfacemanager_update_array_find_index(Ptr, u32)
        ),
        entry!(0x0071_4f70, interface_manager_get_enter_stack(Ptr, u32) -> u32),
        entry!(
            0x0071_6010,
            interfacemanager_update_hud_forget_reference(Ptr, u32)
        ),
        entry!(0x0071_7600, interfacemanager_update_object(Ptr)),
        entry!(0x0071_81d0, interface_manager_enter_rendered_menu(Ptr, u32)),
        entry!(0x0071_82b0, interfacemanager_update_record(u32)),
        entry!(0x0071_8ab0, interface_manager_get_current_imagespace_mod(Ptr) -> u32),
        entry!(
            0x0071_8db0,
            interfacemanager_update_operator_new(Ptr, u32, u32, u32, u32, u32, i32)
        ),
        entry!(
            0x0071_8ee0,
            interfacemanager_update_operator_new_2(Ptr, u32, u32, u32, u32, i32)
        ),
        entry!(0x0071_8fb0, system_color_manager_find(Ptr, u32) -> u32),
        entry!(0x0071_9010, interfacemanager_destruct(Ptr)),
        entry!(0x0073_b0f0, book_menu_do_click(Ptr, i32, u32)),
        entry!(0x0073_b2f0, bookmenu_update_book_test(Ptr, u32, u32)),
        entry!(0x0073_b500, book_menu_use_workbook(Ptr)),
        entry!(0x0075_7a50, computers_menu_destruct(Ptr)),
        entry!(0x0075_8470, computers_menu_do_idle(Ptr)),
        entry!(0x0075_9850, computersmenu_invoke_text_list_is_empty(Ptr)),
        entry!(
            0x0075_9da0,
            computers_menu_animating_text_manager_add_item(Ptr, u32, u32, u32, i32)
        ),
        entry!(0x0075_b0d0, container_menu_container_menu(Ptr) -> Ptr),
        entry!(0x0075_d430, container_menu_do_gamepad_up_event(Ptr, i32, u32) -> bool),
        entry!(0x0075_f8e0, credits_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(0x0076_1760, creditsmenu_destruct(Ptr, u32, u32)),
        entry!(0x0076_40a0, dialog_menu_service_end(u32)),
        entry!(0x0076_4200, dialog_menu_set_pause(Ptr, u8)),
        entry!(0x0076_4290, dialog_menu_debug_reset_said_once_flags()),
        entry!(0x0076_7ff0, hacking_menu_do_leave(Ptr, u32, u32)),
        entry!(0x0076_8020, hacking_menu_clear_entry(Ptr)),
        entry!(0x0076_8a10, hacking_menu_common_positions(Ptr, u32, u32) -> u32),
        entry!(0x0076_ad50, hacking_menu_make_guess_block(Ptr)),
        entry!(0x0076_b240, hackingmenu_update_strlen(Ptr, u32)),
        entry!(
            0x0077_8a90,
            hud_main_menu_display_water_health(i32, u32, u32)
        ),
        entry!(0x0077_f2f0, hudmainmenu_invoke_global(Ptr)),
        entry!(0x0078_1b10, inventory_menu_clear_current_item(Ptr)),
        entry!(0x0078_5150, levelupmenu_is_true_ov2(Ptr, u32) -> bool),
        entry!(0x0078_5e20, level_up_menu_do_idle(Ptr)),
        entry!(0x0078_6110, level_up_menu_do_gamepad_up_event(Ptr, u32, u32) -> u8),
        entry!(0x0078_7950, levelupmenu_update_in_order(Ptr, u32) -> u32),
        entry!(0x0078_8260, levelupmenu_invoke_placement_new(Ptr, u32, u32)),
        entry!(0x0078_adc0, loadingmenu_invoke_minimum(Ptr, u32)),
        entry!(0x0078_d6b0, loadingmenu_update_process_value(u32)),
        entry!(0x0078_d770, loadingmenu_update_load_form_id(u32)),
        entry!(0x0079_4d30, lovetestermenu_query_hardcore(Ptr) -> i32),
        entry!(0x007a_a480, messagemenu_initialize_globals()),
        entry!(0x007a_a530, message_menu_clear_message_queue_head()),
        entry!(0x007a_afe0, messagemenu_update_std_string_find_chars(u32, u32, u32) -> u32),
        entry!(0x007a_b000, messagemenu_query_frame_bytes(u32, u32, u32, u32) -> u32),
        entry!(0x007a_b050, messagemenu_update_allocator_copy(u32, u32, u32, u32, u32) -> u32),
        entry!(0x007a_c9f0, fo_rendered_menu_race_sex_construct(Ptr) -> Ptr),
        entry!(0x007a_f520, race_sex_menu_validate_hair_option_list(Ptr)),
        entry!(0x007b_1ae0, racesexmenu_invoke_player_node_getter(Ptr)),
        entry!(0x007b_3d50, menu_option_list_insert_menu_option(Ptr, i32, u32, u32, u32) -> Ptr),
        entry!(0x007b_5180, race_sex_menu_choose_default_preset(Ptr)),
        entry!(0x007c_56e0, slotmachinemenu_update_random(Ptr) -> u32),
        entry!(0x007c_a530, specialbookmenu_invoke_special_book_menu(u32)),
        entry!(0x007c_b5b0, startmenu_destruct(Ptr)),
        entry!(0x007c_fd20, start_menu_update_can_load_status(Ptr)),
        entry!(0x007d_3b60, start_menu_prep_save_load(Ptr)),
        entry!(
            0x007d_4c50,
            startmenu_invoke_close_message_menu(i32, i32, u32, u32)
        ),
        entry!(0x007d_4ce0, start_menu_display_option(Ptr, u32, u32)),
        entry!(0x007d_5f80, start_menu_hide_options_container(Ptr)),
        entry!(
            0x007d_67b0,
            start_menu_initialize_save_load_list_item(Ptr, Ptr)
        ),
        entry!(0x007d_6c90, start_menu_end_credits(Ptr)),
        entry!(
            0x007d_9e80,
            startmenu_invoke_array_element_destroy(Ptr, u32, u32)
        ),
        entry!(0x007d_a1a0, start_menu_invoke_place(Ptr, u32, u32)),
        entry!(0x007e_5540, surgerymenu_get_limit(Ptr, i32) -> u32),
        entry!(0x007e_71b0, trait_menu_update_point_counter(Ptr)),
        entry!(0x007f_68a0, vatsmenu_invoke_convert_4_a3_e00(u32, u32)),
        entry!(0x007f_7ce0, fo_pipboy_manager_destruct(Ptr)),
        entry!(0x007f_7e00, fo_pipboy_manager_update_ni_pointer_assign(Ptr)),
        entry!(0x007f_7f40, fo_pipboy_manager_reset_colors(Ptr)),
        entry!(0x007f_8010, fo_pipboy_manager_on_menu_open(Ptr)),
        entry!(0x007f_a010, fopipboymanager_invoke_pipboy_state(Ptr, u32)),
        entry!(0x007f_ad10, fo_rendered_menu_destruct(Ptr)),
        entry!(0x007f_adf0, fo_rendered_menu_clear(Ptr)),
        entry!(0x007f_e950, forendered_menu_race_sex_light_button(Ptr, u32)),
        entry!(0x007f_eb40, get_count(Ptr, u32) -> u32),
    ]
}
