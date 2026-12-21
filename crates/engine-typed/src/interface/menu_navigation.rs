use super::components::{
    component_add_user_trait, component_assign_pointer, component_get_flag, component_hud_trait,
    component_menu_exists_with_flag, component_set_flag, component_set_flag_2, component_set_int,
    component_set_int_2, component_set_int_3, component_set_trait_from_int,
    component_setting_string, component_show_texture, component_show_texture_2,
    component_word_at_four,
};
use super::{
    control::{
        component_float_trait, component_ftol, component_get_value, component_player_value_3,
        component_set_float_bits, component_set_string, component_set_string_2,
        component_terminal_geometry,
    },
    framed::{component_flag, component_now, component_setting_float_bits},
    lanes::component_node_item_2,
    streams::{component_advance, component_text_byte, component_tile_at},
};
use crate::native::Real;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_pause_sound_and_voice(e: &mut Engine) {
    const FIELD_20: u32 = 0x20;
    const FIELD_21: u32 = 0x21;
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let sound = e.mem.u8(manager + FIELD_20).wrapping_add(1);
    e.mem.set_u8(manager + FIELD_20, sound);
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_bba0,
        crate::dispatch::forward::interfacemanager_forward_audio_pause_type(
            e,
            crate::word_as(Ptr::<()>::new(audio))
        )
    );
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let voice = e.mem.u8(manager + FIELD_21).wrapping_add(1);
    e.mem.set_u8(manager + FIELD_21, voice);
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_bbe0,
        crate::dispatch::forward::forward_13(e, crate::word_as(audio))
    );
}

fn component_unpause_voice_and_sound(e: &mut Engine) {
    const FIELD_21: u32 = 0x21;
    const FIELD_20: u32 = 0x20;
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if e.mem.u8(manager + FIELD_21) != 0 {
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        let voice = e.mem.u8(manager + FIELD_21).wrapping_sub(1);
        e.mem.set_u8(manager + FIELD_21, voice);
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
    }
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if e.mem.u8(manager + FIELD_20) != 0 {
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        let sound = e.mem.u8(manager + FIELD_20).wrapping_sub(1);
        e.mem.set_u8(manager + FIELD_20, sound);
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x0070_bbc0,
            crate::audio::bsaudio::bs_audio_un_pause_all_of_type(e, crate::word_as(audio))
        );
    }
}

fn component_message_word(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const STRIDE: u32 = 4;
    e.mem.u32(
        this.addr()
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
    )
}

fn component_set_message_word(e: &mut Engine, this: Ptr, index: i32, value: u32) {
    const STRIDE: u32 = 4;
    e.mem.set_u32(
        this.addr()
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
        value,
    );
}

fn component_new_item(e: &mut Engine, block: u32, tile: u32, value: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    if block == 0 {
        return 0;
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_62e0,
            crate::interface::map_menu::fn_007a62e0(
                e,
                crate::word_as(block),
                crate::word_as(tile),
                crate::word_as(slot)
            )
        )
        .addr()
    })
}

pub(super) fn component_get_value_q(e: &mut Engine, tile: u32, trait_id: u32) -> u32 {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0e90,
        crate::dispatch::tile::get_value_q(e, crate::word_as(tile), crate::word_as(trait_id))
    )
    .addr()
}

fn component_mark_highlight_box(e: &mut Engine, this: Ptr, mark: u32) {
    const P_CONTAINER_RECT: u32 = 0xc;
    const TEXT_LB_HIGHLIGHT_BOX: u32 = 0x0106_f898;
    const TEXT_TOP: u32 = 0x0106_f894;
    const ARGUMENT: u32 = 8;
    const TEXT_BOTTOM: u32 = 0x0106_f88c;
    const TEXT_LEFT: u32 = 0x0106_f884;
    const TEXT_RIGHT: u32 = 0x0106_f87c;
    let container = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
    let boxed = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_8b20,
        crate::dispatch::tile::find_by_path(
            e,
            crate::word_as(container),
            crate::word_as(TEXT_LB_HIGHLIGHT_BOX)
        )
    )
    .addr();
    if boxed == 0 {
        return;
    }
    let top = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3da0,
        crate::dispatch::tile::child_by_name(e, crate::word_as(boxed), crate::word_as(TEXT_TOP))
    )
    .addr();
    if top != 0 {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0071_aa60, crate::interface::item_list_box::fn_0071aa60(e, crate::word_as(top), crate::word_as(mark)); words top, mark);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7530,
            crate::dispatch::tile_graph::add_needs_update(
                e,
                crate::word_as(top),
                crate::word_as(ARGUMENT)
            )
        );
        for name in [TEXT_BOTTOM, TEXT_LEFT, TEXT_RIGHT] {
            let edge = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3da0,
                crate::dispatch::tile::child_by_name(
                    e,
                    crate::word_as(boxed),
                    crate::word_as(name)
                )
            )
            .addr();
            engine_core::typed_call!(crate::interface::FAMILY, 0x0071_aa60, crate::interface::item_list_box::fn_0071aa60(e, crate::word_as(edge), crate::word_as(mark)); words edge, mark);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7530,
                crate::dispatch::tile_graph::add_needs_update(
                    e,
                    crate::word_as(edge),
                    crate::word_as(ARGUMENT)
                )
            );
        }
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x0071_aa60, crate::interface::item_list_box::fn_0071aa60(e, crate::word_as(boxed), crate::word_as(mark)); words boxed, mark);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7530,
        crate::dispatch::tile_graph::add_needs_update(
            e,
            crate::word_as(boxed),
            crate::word_as(ARGUMENT)
        )
    );
}

fn component_play_named_sound(e: &mut Engine, name: u32) {
    const FRAME_BYTES: u32 = 0xc;
    const ARGUMENT: u32 = 0x121;
    e.with_stack(FRAME_BYTES, |e, handle| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let sound = engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_7550,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                e,
                crate::word_as(audio),
                crate::word_as(handle),
                crate::word_as(name),
                crate::word_as(ARGUMENT)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

fn component_play_bark(e: &mut Engine, editor_id: u32) {
    const TYPE_FORM: u32 = 0x0118_3028;
    const TYPE_TOPIC: u32 = 0x0118_4720;
    const CONTAINER_MENU: u32 = 0x011d_93f8;
    let form = e.call(0x0048_3a00, &args![editor_id]).u32();
    let topic = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0i32),
            crate::word_as(TYPE_FORM),
            crate::word_as(TYPE_TOPIC),
            crate::word_as(0i32)
        )
    );
    let menu = e.mem.u32(CONTAINER_MENU);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0075_ec60, crate::interface::inventory_dialog::container_menu_play_reactivity_bark(e, crate::word_as(menu), crate::word_as(topic)); registers menu, topic);
}

fn component_quest_text_showing(e: &mut Engine, this: Ptr, flag_offset: u32, tile_id: u32) -> bool {
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_28: u32 = 0x28;
    const STEP: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 0xfa3;
    if (e.mem.u8(this.addr() + flag_offset)) == 0 {
        return false;
    }
    let singleton = e.mem.u32(GLOBAL);
    let tile = e.mem.u32((singleton + FIELD_28) + tile_id * STEP);
    e.with_stack(FRAME_BYTES, |e, cursor| {
        let first = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, tile + FIELD_4)
        );
        e.mem.set_u32(cursor.addr(), first);
        while e.mem.u32(cursor.addr()) != 0 {
            let item = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(
                    e,
                    crate::word_as(tile + FIELD_4),
                    crate::word_as(cursor)
                )
            );
            let text_tile = e.mem.u32(item);
            if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(
                    e,
                    crate::word_as(text_tile),
                    crate::word_as(ARGUMENT)
                )
            ) {
                return true;
            }
        }
        e.mem.set_u8(this.addr() + flag_offset, 0);
        false
    })
}

fn component_hotkey_time(e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x011f_6394;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(RECORD))
    )
}

fn component_page_slot(e: &mut Engine) -> u32 {
    const TRAIT_FROM_NAME: u32 = 0x011d_9eb8;
    const INVENTORY_MENU: u32 = 0x011d_9ea4;
    const VALUE: u32 = 5;
    const FIELD_84: u32 = 0x84;
    let keyring = e.mem.u32(TRAIT_FROM_NAME);
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, e.mem.u32(INVENTORY_MENU))
    );
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(keyring))
    ) {
        VALUE
    } else {
        e.mem.u32(e.mem.u32(INVENTORY_MENU) + FIELD_84)
    }
}

fn component_overlay_active(e: &mut Engine) -> bool {
    const OVERLAY_OWNER: u32 = 0x011d_ea0c;
    let owner = e.mem.u32(OVERLAY_OWNER);
    (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_8ce0,
        crate::forms::schedule::date(e, crate::word_as(owner))
    ) != 0)
}

fn component_decals_begin(e: &mut Engine) {
    let manager = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    e.call(0x004a_0370, &args![manager]);
}

fn component_decals_end(e: &mut Engine) {
    let manager = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    e.call(0x004a_03c0, &args![manager]);
}

fn component_screen_or_default(e: &mut Engine, this: Ptr, item: u32) -> u32 {
    const P_NEXT_LOAD_SCREEN: u32 = 0x1d8;
    const LOAD_SCREENS: u32 = 0x1d0;
    if item != 0 {
        return item;
    }
    let next = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_NEXT_LOAD_SCREEN).addr()))).addr();
    if next != 0 {
        component_node_item_2(e, next)
    } else {
        component_node_item_2(e, this.byte_add(LOAD_SCREENS).addr())
    }
}

fn component_raise_page_value(e: &mut Engine, this: u32, index: i32) -> bool {
    const FIELD_58: u32 = 0x58;
    const LIMIT: i32 = 0xa;
    const SLOT: u32 = 0xc;
    const ARGUMENT: u32 = 2;
    if index == (-1) {
        return false;
    }
    let used = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0079_4d80,
        crate::interface::control::special_book_menu_get_total_points_used(e, crate::word_as(this))
    ) as i32;
    if used >= e.mem.i32(this + FIELD_58) {
        return false;
    }
    if component_player_value_3(e, u32::from_ne_bytes(index.to_ne_bytes())) >= LIMIT {
        return false;
    }
    e.vcall(this, SLOT, &args![ARGUMENT, 0u32]);
    true
}

fn component_lower_page_value(e: &mut Engine, this: u32, index: i32) -> bool {
    const SLOT: u32 = 0xc;
    const ARGUMENT: u32 = 3;
    if index == (-1) {
        return false;
    }
    if component_player_value_3(e, u32::from_ne_bytes(index.to_ne_bytes())) <= 1 {
        return false;
    }
    e.vcall(this, SLOT, &args![ARGUMENT, 0u32]);
    true
}

fn component_object_by_name(e: &mut Engine, root: u32, name: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x9c;
    e.with_stack(FRAME_BYTES, |e, string| {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(string),
                crate::word_as(name)
            )
        )
        .addr();
        let object = e.vcall(root, SLOT, &args![name]).u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(string))
        );
        object
    })
}

fn component_shader_property(e: &mut Engine, object: u32) -> u32 {
    const ARGUMENT: u32 = 3;
    const FIRST: i32 = 8;
    const LIMIT: i32 = 0xc;
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(object),
            crate::word_as(ARGUMENT)
        )
    ) == 0
    {
        return 0;
    }
    let property = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(object),
            crate::word_as(ARGUMENT)
        )
    );
    let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(property))
    ))
    .i32();
    if !((FIRST..=LIMIT).contains(&kind)) {
        return 0;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(object),
            crate::word_as(ARGUMENT)
        )
    )
}

fn component_play_sound_held(e: &mut Engine, name: u32) {
    const FRAME_BYTES: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 0x121;
    e.with_stack(FRAME_BYTES, |e, locals| {
        let handle = locals.addr();
        let found = locals.addr() + FIELD_C;
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let filled = engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_7550,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                e,
                crate::word_as(audio),
                crate::word_as(found),
                crate::word_as(name),
                crate::word_as(ARGUMENT)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(filled)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(found))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

fn component_lower_and_refresh(e: &mut Engine, index: i32) {
    const SOUND_VALUE_DOWN: u32 = 0x0107_47c4;
    const PLAYER: u32 = 0x011d_ea3c;
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    if index != (-1) {
        let value = component_player_value_3(e, u32::from_ne_bytes(index.to_ne_bytes()));
        if value > 1 {
            component_play_sound_held(e, SOUND_VALUE_DOWN);
        }
        let lowered = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_7b70,
            crate::forms::methods::object_get_3(
                e,
                crate::word_as(value.wrapping_sub(1)),
                crate::word_as(1u32)
            )
        ))
        .u32();
        let player = e.mem.u32(PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_a7c0,
            crate::ai::player_character::player_character_set_actor_base_value(
                e,
                crate::word_as(player),
                crate::word_as(index),
                crate::word_as(lowered)
            )
        );
    }
    let instance = e.mem.u32(MENU_INSTANCE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0079_5e20,
        crate::interface::lovetestermenu::love_tester_menu_refresh_page(
            e,
            crate::word_as(Ptr::<()>::new(instance))
        )
    );
}

fn component_play_sound(e: &mut Engine, name: u32) {
    const FRAME_BYTES: u32 = 0xc;
    const ARGUMENT: u32 = 0x121;
    e.with_stack(FRAME_BYTES, |e, handle| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let filled = engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_7550,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                e,
                crate::word_as(audio),
                crate::word_as(handle),
                crate::word_as(name),
                crate::word_as(ARGUMENT)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(filled), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

fn component_c_str(e: &mut Engine, string: Ptr) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, string)
    )
}

fn component_set_text(e: &mut Engine, tile: u32, text: u32) {
    const ARGUMENT: u32 = 0xfc4;
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(ARGUMENT), crate::word_as(text), 1u8); words tile, ARGUMENT, text, 1u32);
}

fn component_play_sound_held_2(e: &mut Engine, name: u32) {
    const FRAME_BYTES: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 0x121;
    e.with_stack(FRAME_BYTES, |e, locals| {
        let handle = locals.addr();
        let temporary = handle + FIELD_C;
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let made = engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_7550,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                e,
                crate::word_as(audio),
                crate::word_as(temporary),
                crate::word_as(name),
                crate::word_as(ARGUMENT)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(made)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

fn component_play_sound_2(e: &mut Engine, name: u32) {
    const FRAME_BYTES: u32 = 0xc;
    const ARGUMENT: u32 = 0x121;
    e.with_stack(FRAME_BYTES, |e, local| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let handle = engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_7550,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                e,
                crate::word_as(audio),
                crate::word_as(local),
                crate::word_as(name),
                crate::word_as(ARGUMENT)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(local))
        );
    });
}

fn component_color_option_callback(e: &mut Engine, option: Ptr, id: u32) {
    const ARGUMENT: u32 = 0x20;
    const FIELD_14: u32 = 0x14;
    const COLOR_TABLE: u32 = 0x011d_ac50;
    const STRIDE: u32 = 4;
    const FIELD_18: u32 = 0x18;
    const VALUE: u32 = 2;
    const FIELD_20: u32 = 0x20;
    if component_menu_exists_with_flag(e, ARGUMENT) {
        let index = e.mem.u32(option.addr() + FIELD_14);
        let color = e
            .mem
            .u32(COLOR_TABLE.wrapping_add(index.wrapping_mul(STRIDE)));
        let instance = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_8b60,
            crate::interface::operations::system_color_manager_get_instance(e)
        )
        .addr();
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_9120,
            crate::interface::operations::interfacemanager_test_slot(
                e,
                crate::word_as(instance),
                crate::word_as(id),
                crate::word_as(color)
            )
        );
        let manager = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        );
        let root = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(manager))
        )
        .addr();
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_b350,
            crate::dispatch::tile_graph::apply_system_color(
                e,
                crate::word_as(root),
                crate::word_as(id),
                crate::word_as(0.0f32)
            )
        );
    } else {
        e.mem.set_u32(option.addr() + FIELD_18, VALUE);
        e.mem.set_u32(option.addr() + FIELD_14, 0);
        loop {
            let index = e.mem.u32(option.addr() + FIELD_14);
            let instance = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_8b60,
                crate::interface::operations::system_color_manager_get_instance(e)
            )
            .addr();
            let current = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_90a0,
                crate::interface::operations::interfacemanager_query_slot(
                    e,
                    crate::word_as(instance),
                    crate::word_as(id)
                )
            );
            if e.mem
                .u32(COLOR_TABLE.wrapping_add(index.wrapping_mul(STRIDE)))
                == current
            {
                return;
            }
            let next = (e.mem.u32(option.addr() + FIELD_14)).wrapping_add(1);
            e.mem.set_u32(option.addr() + FIELD_14, next);
            if next >= (e.mem.u32(option.addr() + FIELD_20)) {
                let default = e.mem.u32(option.addr() + FIELD_18);
                e.mem.set_u32(option.addr() + FIELD_14, default);
                return;
            }
        }
    }
}

fn component_set_float(e: &mut Engine, tile: Ptr, trait_id: u32, value: f32, notify: bool) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(value), crate::word_as(notify)); words tile, trait_id, value, notify);
}

fn component_array_count(e: &mut Engine, array: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, array)
    )
}

fn component_array_item(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, array, index)
    );
    e.mem.u32(slot)
}

fn component_animation_sequence(e: &mut Engine, this: Ptr, manager: u32, local: u32) -> u32 {
    const FIELD_28: u32 = 0x28;
    const FORWARD_NAME: u32 = 0x0104_8458;
    const CASE: u32 = 2;
    const RIGHT_NAME: u32 = 0x0104_843c;
    const CASE_2: u32 = 3;
    const LEFT_NAME: u32 = 0x0104_8444;
    let name = match e.mem.u32(this.addr() + FIELD_28) {
        1 => FORWARD_NAME,
        CASE => RIGHT_NAME,
        CASE_2 => LEFT_NAME,
        _ => {
            return 0;
        }
    };
    let fixed = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8170,
        crate::cell_refs::methods::fixed_string_construct(
            e,
            crate::word_as(local),
            crate::word_as(name)
        )
    )
    .addr();
    let sequence = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a520,
        crate::forms::bgsopencloseform::fn_0047a520(
            e,
            crate::word_as(manager),
            crate::word_as(fixed)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_81b0,
        crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(local))
    );
    sequence
}

fn component_through_x87(value: f32) -> f32 {
    const MASK: u32 = 0x0040_0000;
    if value.is_nan() {
        f32::from_bits(value.to_bits() | MASK)
    } else {
        value
    }
}

fn component_me(e: &Engine) -> u32 {
    const TRAIT_SELECT_MENU_ME: u32 = 0x011d_b00c;
    e.mem.u32(TRAIT_SELECT_MENU_ME)
}

fn component_play_sound_3(e: &mut Engine, handle: u32, name: u32) {
    const ARGUMENT: u32 = 0x121;
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    let sound = engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_7550,
        crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
            e,
            crate::word_as(audio),
            crate::word_as(handle),
            crate::word_as(name),
            crate::word_as(ARGUMENT)
        )
    )
    .addr();
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
}

fn component_tile_float(e: &mut Engine, tile: u32, which: u32) -> u32 {
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(which)); registers tile, which).f64();
    crate::native::to_float(value).to_bits()
}

fn component_node_reference(e: &mut Engine, node: u32) -> u32 {
    let node = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    e.mem.u32(e.mem.u32(node))
}

fn component_select_held_long(e: &mut Engine, flag: u32) -> bool {
    const VATS_MENU: u32 = 0x011d_b0d4;
    const TIMER: u32 = 0x011f_6394;
    const FIELD_114: u32 = 0x114;
    const LIMIT: u32 = 0x1f4;
    let menu = e.mem.u32(VATS_MENU);
    if (menu == 0) || (e.mem.u8(menu + flag) == 0) {
        return false;
    }
    let time = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
    );
    let menu = e.mem.u32(VATS_MENU);
    time.wrapping_sub(e.mem.u32(menu + FIELD_114)) > LIMIT
}

fn component_setting_float(e: &mut Engine, setting: u32) -> f32 {
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    engine_core::x87::x87_quiet(e.mem.f32(address))
}

fn component_copy_color(e: &mut Engine, this: Ptr, offset: u32, color: u32) {
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    for i in 0..COUNT {
        let word = e.mem.u32(color.wrapping_add(VALUE * i));
        e.mem
            .set_u32(this.addr().wrapping_add(offset + VALUE * i), word);
    }
}

fn component_rendered_menu(e: &mut Engine) -> u32 {
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_4370,
        crate::interface::interface_ranges::fn_00704370(e, crate::word_as(interface))
    )
}

fn component_local(frame: Ptr, offset: u32) -> u32 {
    const FIELD_90: u32 = 0x90;
    (frame.addr() + FIELD_90) - offset
}

fn component_zero_point(e: &mut Engine, point: u32) -> u32 {
    engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), 0.0f32, crate::word_as(0.0f32), crate::word_as(0.0f32)); words point, 0.0f32, 0.0f32, 0.0f32);
    point
}

fn component_update_object(e: &mut Engine, object: u32) {
    const FRAME_BYTES: u32 = 0xc;
    e.with_stack(FRAME_BYTES, |e, data| {
engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), crate::word_as(crate::native::to_float(0.0f64).to_bits()), 0u8, 0u8); words data, crate::native::to_float(0.0f64).to_bits(), 0u32, 0u32);
engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(object), crate::word_as(data)));
});
}

// Typed from 0070b8f0
pub fn interface_manager_pre_idle_stuff(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0xd;
    const RECORD: u32 = 0x0106_ef50;
    const ARGUMENT_2: u32 = 0x33a;
    const CONTROLS_OWNER: u32 = 0x011d_ea0c;
    const C_MENU_MODE: u32 = 0xc;
    const LIMIT: u32 = 3;
    const B_LOCK_MENU_MODE_FOR_FADE: u32 = 0x11;
    const VALUE: u32 = 5;
    const B_SHOW_MOUSE: u32 = 0x7d;
    const P_CURSOR: u32 = 0x28;
    const ARGUMENT_3: u32 = 0xfa3;
    const STRING_HOLDER_A: u32 = 0x011d_475c;
    const ARGUMENT_4: u32 = 0xfcc;
    const P_MOUSE_OVER_TARGET: u32 = 0xbc;
    const B_MOUSE_IN_MOTION: u32 = 0xed;
    const LIMIT_2: u32 = 5;
    const VALUE_2: u32 = 2;
    const B_EXTERNAL_FORCED_MENU_MODE: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, guard_cell| {
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard_cell), crate::word_as(ARGUMENT), 1u8, crate::word_as(RECORD), crate::word_as(ARGUMENT_2)); words guard_cell, ARGUMENT, 1u32, RECORD, ARGUMENT_2);
let controls_owner = e.mem.u32(CONTROLS_OWNER);
let controls = engine_core::typed_call!(crate::game_update::FAMILY, 0x0087_7720, crate::game_update::readers::controls(e, crate::word_as(controls_owner)));
engine_core::typed_call!(crate::interface::FAMILY, 0x0071_6320, crate::interface::interface_manager::interface_manager_update_all_timers(e, crate::word_as(this)));
if (e.mem.u32(this.byte_add(C_MENU_MODE).addr()) == LIMIT) && (e.mem.u8(this.byte_add(B_LOCK_MENU_MODE_FOR_FADE).addr()) == 0) {
engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a2_37b0, crate::dispatch::runtime_objects::controls_clear_keystrokes(e, crate::word_as(controls)));
e.mem.set_u32(this.byte_add(C_MENU_MODE).addr(), VALUE);
let has_controller = engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_71d0, crate::game_update::readers::platform_swap(e));
if (!has_controller) || (e.mem.u8(this.byte_add(B_SHOW_MOUSE).addr()) != 0) {
let cursor = e.mem.u32(this.byte_add(P_CURSOR).addr());
let node = engine_core::typed_call!(crate::scene::FAMILY, 0x0056_c7f0, crate::scene::helpers::held_at_2c(e, crate::word_as(cursor)));
engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), 0u8); words node, 0u32);
let cursor = e.mem.u32(this.byte_add(P_CURSOR).addr());
component_set_int(e, cursor, ARGUMENT_3, 1);
}
let string = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(STRING_HOLDER_A)));
let cursor = e.mem.u32(this.byte_add(P_CURSOR).addr());
engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(cursor), crate::word_as(ARGUMENT_4), crate::word_as(string), 1u8); words cursor, ARGUMENT_4, string, 1u32);
let cursor = e.mem.u32(this.byte_add(P_CURSOR).addr());
engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_4640, crate::dispatch::tile_graph::update_tile(e, crate::word_as(cursor), crate::word_as(1u32)); words cursor, 1u32);
engine_core::typed_call!(crate::interface::FAMILY, 0x0077_5a00, crate::interface::hud_main_menu::hud_main_menu_set_info_for_ref(e, crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)));
e.mem.set_u32(this.byte_add(P_MOUSE_OVER_TARGET).addr(), 0);
let has_controller = engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_71d0, crate::game_update::readers::platform_swap(e));
if has_controller && (e.mem.u8(this.byte_add(B_SHOW_MOUSE).addr()) == 0) {
e.mem.set_u8(this.byte_add(B_MOUSE_IN_MOTION).addr(), 0);
}
let console = engine_core::typed_call!(crate::interface::FAMILY, 0x0071_b160, crate::interface::menu_console::menu_console_instance(e, 0u8); words 0u32).addr();
if console != 0 {
engine_core::typed_call!(crate::interface::FAMILY, 0x0071_d770, crate::interface::menu_console::menu_console_on_enter_menu_mode(e, crate::word_as(console)));
}
component_pause_sound_and_voice(e);
} else {
if e.mem.u32(this.byte_add(C_MENU_MODE).addr()) == LIMIT_2 {
e.mem.set_u32(this.byte_add(C_MENU_MODE).addr(), VALUE_2);
}
}
if e.mem.u32(this.byte_add(C_MENU_MODE).addr()) == 1 {
if engine_core::typed_call!(crate::interface::FAMILY, 0x0070_23a0, crate::interface::interface_cpp::fn_007023a0(e, crate::word_as(this))) {
if e.mem.u8(this.byte_add(B_EXTERNAL_FORCED_MENU_MODE).addr()) == 0 {
e.mem.set_u8(this.byte_add(B_EXTERNAL_FORCED_MENU_MODE).addr(), 1);
component_pause_sound_and_voice(e);
}
} else {
if e.mem.u8(this.byte_add(B_EXTERNAL_FORCED_MENU_MODE).addr()) != 0 {
e.mem.set_u8(this.byte_add(B_EXTERNAL_FORCED_MENU_MODE).addr(), 0);
component_unpause_voice_and_sound(e);
}
}
}
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard_cell)));
});
}

// Typed from 0070f690
pub fn interfacemanager_update(e: &mut Engine, this: Ptr, callback: u32) {
    const FIELD_4BC: u32 = 0x4bc;
    const LIMIT: u32 = 3;
    const VALUE: u32 = 4;
    const FIELD_4C0: u32 = 0x4c0;
    let mode_word = e.mem.u32(this.byte_add(FIELD_4BC).addr());
    if (mode_word == 0) && (callback != 0) {
        e.call(callback, &args![]);
    } else {
        if mode_word == LIMIT {
            e.mem.set_u32(this.byte_add(FIELD_4BC).addr(), VALUE);
            e.mem.set_u32(this.byte_add(FIELD_4C0).addr(), callback);
        }
    }
}

// Typed from 00713e20
pub fn interfacemanager_invoke_tile_image_node(e: &mut Engine, _this: Ptr) {
    const UPDATE_ARRAY: u32 = 0x011d_8b44;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_1: u32 = 1;
    const OWNER_OBJECT: u32 = 0x011d_ea0c;
    let mut index = 0u32;
    while index
        < (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, UPDATE_ARRAY)
        ))
    {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, UPDATE_ARRAY, index)
        );
        let tile = e.mem.u32(slot);
        let node = if tile != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0056_c7f0,
                crate::scene::helpers::held_at_2c(e, crate::word_as(tile))
            )
        } else {
            0u32
        };
        if node != 0 {
            e.with_stack(FRAME_BYTES, |e, update_data| {
engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update_data), 0.0f32, 0u8, 0u8); words update_data, 0.0f32, 0u32, 0u32);
engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update_data)));
});
        }
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_3ee0,
            crate::interface::fields::interfacemanager_write_u8_at_34(
                e,
                crate::word_as(Ptr::<()>::new(tile))
            )
        );
        index += FIELD_1;
    }
    let current = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fc90,
        crate::dispatch::refs::current_thread(e)
    );
    let owner = e.mem.u32(OWNER_OBJECT);
    if current
        == engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(owner))
        )
    {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(UPDATE_ARRAY), 1u8); words UPDATE_ARRAY, 1u32);
    }
}

// Typed from 007185e0
pub fn interfacemanager_clear_tutorial_message_count(
    e: &mut Engine,
    this: Ptr,
    index: i32,
) -> bool {
    const TUTORIAL_MESSAGE_COUNT: i32 = 0x29;
    const MASK: u32 = 2;
    if !((0..TUTORIAL_MESSAGE_COUNT).contains(&index)) {
        return false;
    }
    let word = component_message_word(e, this, index) & (!1);
    component_set_message_word(e, this, index, word);
    let word = component_message_word(e, this, index) | MASK;
    component_set_message_word(e, this, index, word);
    true
}

// Typed from 00718630
pub fn tutorial_manager_show_message(
    e: &mut Engine,
    this: Ptr,
    index: i32,
    menu_id: u32,
    delay: u32,
) -> bool {
    const TUTORIAL_MESSAGE_COUNT: i32 = 0x29;
    const MASK: u32 = 0xff;
    const MASK_2: u32 = 0x00ff_ffff;
    const SHIFT: u32 = 8;
    const FIRST_MENU_ID: u32 = 0x3e9;
    const LAST_MENU_ID: u32 = 0x43c;
    const MASK_3: u32 = 0x3f;
    const SHIFT_2: u32 = 2;
    const MASK_4: u32 = 0xffff_ff03;
    const TUTORIAL_FIRST_FORM_ID: u32 = 0x168;
    const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
    const CAST_TARGET_TYPE: u32 = 0x0118_6130;
    const MASK_5: u32 = 2;
    let mut result = false;
    if !((0..TUTORIAL_MESSAGE_COUNT).contains(&index)) {
        return result;
    }
    let word = (component_message_word(e, this, index) & MASK) | ((delay & MASK_2) << SHIFT);
    component_set_message_word(e, this, index, word);
    if ((FIRST_MENU_ID..=LAST_MENU_ID).contains(&menu_id)) || (menu_id == 0) {
        let word = component_message_word(e, this, index);
        if menu_id != 0 {
            let field = ((menu_id - FIRST_MENU_ID) & MASK_3) << SHIFT_2;
            component_set_message_word(e, this, index, (word & MASK_4) | field);
        } else {
            component_set_message_word(e, this, index, word & MASK_4);
        }
        let form_id =
            (u32::from_ne_bytes(index.to_ne_bytes())).wrapping_add(TUTORIAL_FIRST_FORM_ID);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
        );
        let message = if form != 0 {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(CAST_SOURCE_TYPE),
                    crate::word_as(CAST_TARGET_TYPE),
                    0u32
                )
            )
        } else {
            0u32
        };
        result = (((message != 0)
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0059_0ed0,
                crate::forms::fallout_shared::message_flag_1(e, crate::word_as(message))
            ))
            && (engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_4a40,
                crate::scripts::commands::fn_005d4a40(e)
            ) != 0))
            && ((component_message_word(e, this, index) & MASK_5) == 0);
    }
    let word = (component_message_word(e, this, index) & (!1)) | u32::from(result);
    component_set_message_word(e, this, index, word);
    result
}

// Typed from 00718840
pub fn interfacemanager_get_tutorial_message_count(e: &mut Engine, this: Ptr, index: i32) -> bool {
    const TUTORIAL_MESSAGE_COUNT: i32 = 0x29;
    const MASK: u32 = 2;
    ((0..TUTORIAL_MESSAGE_COUNT).contains(&index))
        && ((component_message_word(e, this, index) & MASK) != 0)
}

// Typed from 00753350
pub fn char_gen_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const LIMIT: i32 = 7;
    const TILES: u32 = 0x2c;
    const VALUE: u32 = 4;
    if (0..LIMIT).contains(&id) {
        e.mem.set_u32(
            this.addr()
                .wrapping_add(TILES + (VALUE * u32::from_ne_bytes(id.to_ne_bytes()))),
            tile,
        );
    }
}

// Typed from 007539a0
pub fn char_gen_menu_init_attribute_list(e: &mut Engine, this: Ptr) {
    const I_CURR_POINTS: u32 = 0x48;
    const B_ONLY_ADD_VALUES: u32 = 0x54;
    const I_MAX_POINTS: u32 = 0x4c;
    const STEP: i32 = 7;
    const ARGUMENT: u32 = 0x30;
    const ITEM_LIST: u32 = 0x58;
    const ATTRIBUTE_TEMPLATE_NAME: u32 = 0x0107_1c88;
    const ATTRIBUTE_LIST_TRAIT_VALUE: u32 = 0x0107_1c84;
    const TRAIT_0XFA2: u32 = 0xfa2;
    const SLOT: u32 = 0x34;
    const STEP_2: u32 = 0x4d4;
    const ARGUMENT_2: u32 = 0xc;
    const ARGUMENT_3: u32 = 0x1f4;
    const MASK: u32 = 0xff;
    const PLAYER: u32 = 0x011d_ea3c;
    const STEP_3: u32 = 0xa4;
    const SLOT_2: u32 = 0x1c;
    const TRAIT_ID: i32 = 0xfaa;
    const ARGUMENT_4: i32 = 8;
    const TRAIT_BASE_VALUE: u32 = 0x011d_9210;
    const TRAIT_ADDED_VALUE: u32 = 0x011d_9224;
    let menu = this.addr();
    e.mem.set_i32(this.byte_add(I_CURR_POINTS).addr(), 0);
    if e.mem.u8(this.byte_add(B_ONLY_ADD_VALUES).addr()) == 0 {
        let maximum = e.mem.i32(this.byte_add(I_MAX_POINTS).addr());
        e.mem.set_i32(
            this.byte_add(I_MAX_POINTS).addr(),
            maximum.wrapping_sub(STEP),
        );
    }
    let container = e.mem.u32(menu.wrapping_add(ARGUMENT));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0075_a0d0,
        crate::interface::methods::list_box_unsigned_int_initialize(
            e,
            crate::word_as(menu + ITEM_LIST),
            crate::word_as(container),
            crate::word_as(ATTRIBUTE_TEMPLATE_NAME)
        )
    );
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(ATTRIBUTE_LIST_TRAIT_VALUE));
    let container = e.mem.u32(menu.wrapping_add(ARGUMENT));
    component_set_float_bits(e, container, TRAIT_0XFA2, value);
    let class = e.vcall(menu, SLOT, &args![]).u32();
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8630,
        crate::interface::menu_navigation::tutorial_manager_show_message(
            e,
            crate::word_as(interface.wrapping_add(STEP_2)),
            crate::word_as(ARGUMENT_2),
            crate::word_as(class),
            crate::word_as(ARGUMENT_3)
        )
    );
    let mut index = 0u32;
    while index
        < engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0066_ecf0,
            crate::forms::actorvalue::actor_value_get_section_count(e, 0u32)
        )
    {
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0066_ec10, crate::forms::actorvalue::actor_value_to_actor_value(e, 0u32, crate::word_as(index & MASK)); words 0u32, index & MASK)).u32();
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0066_e950,
            crate::forms::actorvalue::actor_value_get_actor_value_name(e, crate::word_as(value))
        );
        let tile = engine_core::typed_call!(crate::interface::FAMILY, 0x0075_4690, crate::interface::menu_navigation::list_box_actor_value_add_item(e, crate::word_as(Ptr::<()>::new(menu + ITEM_LIST)), crate::word_as(value), crate::word_as(name), 0u32, 0u32); inline);
        let player = e.mem.u32(PLAYER);
        let points = e
            .vcall(player.wrapping_add(STEP_3), SLOT_2, &args![value])
            .i32();
        component_set_trait_from_int(e, tile, TRAIT_ID, ARGUMENT_4);
        let base_trait = e.mem.i32(TRAIT_BASE_VALUE);
        component_set_trait_from_int(e, tile, base_trait, points);
        let added = e.mem.u32(TRAIT_ADDED_VALUE);
        component_set_float_bits(e, tile, added, 0);
        e.inline_helper().call(0x0075_45a0, &args![this, tile]);
        if e.mem.u8(this.byte_add(B_ONLY_ADD_VALUES).addr()) == 0 {
            let spent = e.mem.i32(this.byte_add(I_CURR_POINTS).addr());
            e.mem.set_i32(
                this.byte_add(I_CURR_POINTS).addr(),
                points.wrapping_add(spent).wrapping_sub(1),
            );
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00754690
pub fn list_box_actor_value_add_item(
    e: &mut Engine,
    this: Ptr,
    value: u32,
    text: u32,
    compare: u32,
    template: u32,
) -> u32 {
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const TRAIT_ID: u32 = 0xfaa;
    const TRAIT_ID_2: i32 = 0xfaa;
    const TRAIT_STRING: i32 = 0xfc4;
    const ARGUMENT: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const TRAIT_LIST_INDEX: i32 = 0xfac;
    const LIST_SCROLL_TRAIT_NAME: u32 = 0x0106_f860;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const TRAIT_0XFB0: u32 = 0xfb0;
    const ARGUMENT_2: u32 = 0x7d0;
    const ARGUMENT_3: u32 = 0x7d3;
    let container = e.mem.u32(this.addr() + FIELD_C);
    if container == 0 {
        return 0;
    }
    let own_template = e.mem.u32(this.addr() + FIELD_18);
    if (own_template == 0) && (template == 0) {
        return 0;
    }
    let name = if template != 0 {
        template
    } else {
        own_template
    };
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(container))
    )
    .addr();
    let tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_ddb0,
        crate::dispatch::menu_archive::render_template(
            e,
            crate::word_as(menu),
            crate::word_as(container),
            crate::word_as(name),
            Ptr::new(0)
        )
    )
    .addr();
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0f30,
        crate::dispatch::tile::get_value(e, crate::word_as(tile), crate::word_as(TRAIT_ID))
    )
    .addr()
        == 0
    {
        component_set_trait_from_int(e, tile, TRAIT_ID_2, -1);
    }
    if text != 0 {
        component_set_string(e, tile, TRAIT_STRING, text);
    }
    if compare != 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let item = component_new_item(e, block, tile, value);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x007a_7eb0,
            crate::magic::active_effect::bs_simple_list_active_effect_insert(
                e,
                crate::word_as(this.addr() + FIELD_4),
                crate::word_as(item),
                crate::word_as(compare)
            )
        );
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_42c0,
            crate::interface::menu_manager_p2::fn_007242c0(e, crate::word_as(this), 0u32)
        ) {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_4360,
                crate::interface::menu_manager_p2::list_box_actor_value_synchronize(
                    e,
                    crate::word_as(this)
                )
            );
        }
    } else {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let item = component_new_item(e, block, tile, value);
        e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(
                    e,
                    crate::word_as(this.addr() + FIELD_4),
                    crate::word_as(slot)
                )
            );
        });
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_42c0,
            crate::interface::menu_manager_p2::fn_007242c0(e, crate::word_as(this), 0u32)
        ) {
            engine_core::typed_call!(crate::interface::FAMILY, 0x007269d0, crate::interface::menu_selection::list_box_init_tile_position(e, crate::word_as(this), crate::word_as(tile)); registers this, tile);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_4800,
                crate::interface::menu_manager_p2::list_box_actor_value_set_total_list_height(
                    e,
                    crate::word_as(this)
                )
            );
        }
        let next = e.mem.u16(this.addr() + FIELD_1C);
        e.mem.set_u16(this.addr() + FIELD_1C, next.wrapping_add(1));
        component_set_trait_from_int(e, tile, TRAIT_LIST_INDEX, i32::from(next));
    }
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6c40,
        crate::interface::small_units::fn_00726c40(e, crate::word_as(this))
    ) == 1
    {
        let scroll = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0940,
                crate::dispatch::tile_graph::add_user_trait(
                    e,
                    crate::word_as(LIST_SCROLL_TRAIT_NAME),
                    crate::word_as(-1)
                )
            )
            .to_ne_bytes(),
        );
        let container = e.mem.u32(this.addr() + FIELD_C);
        let amount = component_float_trait(e, container, scroll);
        if amount > e.mem.f64(ZERO_DOUBLE) {
            let container = e.mem.u32(this.addr() + FIELD_C);
            let action_list = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_0e90,
                crate::dispatch::tile::get_value_q(
                    e,
                    crate::word_as(container),
                    crate::word_as(TRAIT_0XFB0)
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9200,
                crate::dispatch::tile::clear_actions(e, crate::word_as(action_list))
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9130,
                crate::dispatch::tile_graph::add_reference_action(
                    e,
                    crate::word_as(action_list),
                    crate::word_as(ARGUMENT_2),
                    crate::word_as(tile),
                    crate::word_as(TRAIT_0XFB0)
                )
            );
            let scroll = u32::from_ne_bytes(
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_0940,
                    crate::dispatch::tile_graph::add_user_trait(
                        e,
                        crate::word_as(LIST_SCROLL_TRAIT_NAME),
                        crate::word_as(-1)
                    )
                )
                .to_ne_bytes(),
            );
            let container = e.mem.u32(this.addr() + FIELD_C);
            let amount = component_float_trait(e, container, scroll);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9080,
                crate::dispatch::tile_graph::value_add_action(
                    e,
                    crate::word_as(action_list),
                    crate::word_as(ARGUMENT_3),
                    crate::word_as(crate::native::to_float(amount).to_bits())
                )
            );
            e.call(0x00a0_9410, &args![action_list, 0u32]);
        }
    }
    tile
}

// Typed from 0075a110
pub fn computersmenu_update_tile_get_menu(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    text: u32,
    after: u32,
    template: u32,
) -> u32 {
    const P_CONTAINER_RECT: u32 = 0xc;
    const P_TEMPLATE_NAME: u32 = 0x18;
    const TRAIT_ID: u32 = 0xfaa;
    const TRAIT_STRING: u32 = 0xfc4;
    const FRAME_BYTES: u32 = 4;
    const STEP: u32 = 4;
    const ARGUMENT: u32 = 0xc;
    const US_NEXT_INDEX: u32 = 0x1c;
    const TRAIT_LIST_INDEX: u32 = 0xfac;
    const TEXT_NUMBER_OF_VISIBLE_ITEMS: u32 = 0x0106_f860;
    const ZERO: u32 = 0x0101_2060;
    const TRAIT_HEIGHT: u32 = 0xfb0;
    const ACTION_COPY: u32 = 0x7d0;
    const ACTION_ADD: u32 = 0x7d3;
    if ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).is_null())
        || (((Ptr::<()>::new(e.mem.u32(this.byte_add(P_TEMPLATE_NAME).addr()))).is_null())
            && (template == 0))
    {
        return 0;
    }
    let template = if template != 0 {
        template
    } else {
        (Ptr::<()>::new(e.mem.u32(this.byte_add(P_TEMPLATE_NAME).addr()))).addr()
    };
    let container = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(container))
    )
    .addr();
    let tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_ddb0,
        crate::dispatch::menu_archive::render_template(
            e,
            crate::word_as(menu),
            crate::word_as(container),
            crate::word_as(template),
            Ptr::new(0)
        )
    )
    .addr();
    if component_get_value(e, tile, TRAIT_ID) == 0 {
        component_set_int(e, tile, TRAIT_ID, u32::MAX);
    }
    if text != 0 {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(TRAIT_STRING), crate::word_as(text), 1u8); words tile, TRAIT_STRING, text, 1u32);
    }
    e.with_stack(FRAME_BYTES, |e, object_slot| {
e.mem.set_u32(object_slot.addr(), object);
let list = this.addr().wrapping_add(STEP);
if after != 0 {
let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))).addr();
let item = if block != 0 { engine_core::typed_call!(crate::interface::FAMILY, 0x007a_62e0, crate::interface::map_menu::fn_007a62e0(e, crate::word_as(block), crate::word_as(tile), crate::word_as(object_slot))).addr() } else { 0u32 };
engine_core::typed_call!(crate::magic::FAMILY, 0x007a_7eb0, crate::magic::active_effect::bs_simple_list_active_effect_insert(e, crate::word_as(list), crate::word_as(item), crate::word_as(after)));
if engine_core::typed_call!(crate::interface::FAMILY, 0x0072_42c0, crate::interface::menu_manager_p2::fn_007242c0(e, crate::word_as(this), 0u32)) {
engine_core::typed_call!(crate::interface::FAMILY, 0x0075_aa50, crate::interface::inventory_dialog::list_box_terminal_menu_item_synchronize(e, crate::word_as(this)); inline);
}
} else {
let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))).addr();
let item = if block != 0 { engine_core::typed_call!(crate::interface::FAMILY, 0x007a_62e0, crate::interface::map_menu::fn_007a62e0(e, crate::word_as(block), crate::word_as(tile), crate::word_as(object_slot))).addr() } else { 0u32 };
e.with_stack(FRAME_BYTES, |e, item_slot| {
e.mem.set_u32(item_slot.addr(), item);
engine_core::typed_call!(crate::ai::FAMILY, 0x0090_5820, crate::ai::actor_state::highprocess_update_operator_new(e, crate::word_as(list), crate::word_as(item_slot)));
});
if engine_core::typed_call!(crate::interface::FAMILY, 0x0072_42c0, crate::interface::menu_manager_p2::fn_007242c0(e, crate::word_as(this), 0u32)) {
engine_core::typed_call!(crate::interface::FAMILY, 0x007269d0, crate::interface::menu_selection::list_box_init_tile_position(e, crate::word_as(this), crate::word_as(tile)); registers this, tile);
engine_core::typed_call!(crate::interface::FAMILY, 0x0075_aef0, crate::interface::menu_navigation::list_box_terminal_menu_item_set_total_list_height(e, crate::word_as(this)); inline);
}
let index = u32::from(e.mem.u16(this.byte_add(US_NEXT_INDEX).addr()));
let next = e.mem.u16(this.byte_add(US_NEXT_INDEX).addr()).wrapping_add(1);
e.mem.set_u16(this.byte_add(US_NEXT_INDEX).addr(), next);
component_set_int(e, tile, TRAIT_LIST_INDEX, index);
}
});
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6c40,
        crate::interface::small_units::fn_00726c40(e, crate::word_as(this))
    ) == 1
    {
        let id = component_add_user_trait(e, TEXT_NUMBER_OF_VISIBLE_ITEMS);
        let container = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
        let visible = component_float_trait(e, container, id);
        if visible > e.mem.f64(ZERO) {
            let container =
                (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
            let height = component_get_value_q(e, container, TRAIT_HEIGHT);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9200,
                crate::dispatch::tile::clear_actions(e, crate::word_as(height))
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9130,
                crate::dispatch::tile_graph::add_reference_action(
                    e,
                    crate::word_as(height),
                    crate::word_as(ACTION_COPY),
                    crate::word_as(tile),
                    crate::word_as(TRAIT_HEIGHT)
                )
            );
            let id = component_add_user_trait(e, TEXT_NUMBER_OF_VISIBLE_ITEMS);
            let container =
                (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
            let visible =
                crate::native::to_float(component_float_trait(e, container, id)).to_bits();
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9080,
                crate::dispatch::tile_graph::value_add_action(
                    e,
                    crate::word_as(height),
                    crate::word_as(ACTION_ADD),
                    crate::word_as(visible)
                )
            );
            e.call(0x00a0_9410, &args![height, 0u32]);
        }
    }
    tile
}

// Typed from 0075abd0
pub fn list_box_terminal_menu_item_update_highlight_box_pos(e: &mut Engine, this: Ptr) {
    const HIGHLIGHT_GUARD: u32 = 0x011d_93e8;
    const TEXT_HIGHLIGHT_Y: u32 = 0x0106_f8c0;
    const HIGHLIGHT_Y_TRAIT: u32 = 0x011d_93e4;
    const MASK: u32 = 2;
    const TEXT_SELECTED_HEIGHT: u32 = 0x0106_f8ac;
    const SELECTED_HEIGHT_TRAIT: u32 = 0x011d_93e0;
    const P_CONTAINER_RECT: u32 = 0xc;
    const P_HIGHLIGHTED_ITEM: u32 = 0x10;
    const ACTION_COPY: u32 = 0x7d0;
    const TRAIT_Y: u32 = 0xfa2;
    const TRAIT_HEIGHT: u32 = 0xfb0;
    if (e.mem.u32(HIGHLIGHT_GUARD) & 1) == 0 {
        let guard = e.mem.u32(HIGHLIGHT_GUARD) | 1;
        e.mem.set_u32(HIGHLIGHT_GUARD, guard);
        let id = component_add_user_trait(e, TEXT_HIGHLIGHT_Y);
        e.mem.set_u32(HIGHLIGHT_Y_TRAIT, id);
    }
    if (e.mem.u32(HIGHLIGHT_GUARD) & MASK) == 0 {
        let guard = e.mem.u32(HIGHLIGHT_GUARD) | MASK;
        e.mem.set_u32(HIGHLIGHT_GUARD, guard);
        let id = component_add_user_trait(e, TEXT_SELECTED_HEIGHT);
        e.mem.set_u32(SELECTED_HEIGHT_TRAIT, id);
    }
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).is_null() {
        return;
    }
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_HIGHLIGHTED_ITEM).addr()))).is_null() {
        let container = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
        let id = e.mem.u32(HIGHLIGHT_Y_TRAIT);
        component_set_int(e, container, id, u32::MAX);
        let container = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
        let id = e.mem.u32(SELECTED_HEIGHT_TRAIT);
        component_set_int(e, container, id, 0);
        return;
    }
    let container = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
    let id = e.mem.u32(HIGHLIGHT_Y_TRAIT);
    let y = component_get_value(e, container, id);
    let container = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
    let id = e.mem.u32(SELECTED_HEIGHT_TRAIT);
    let height = component_get_value(e, container, id);
    let highlighted = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_HIGHLIGHTED_ITEM).addr()))).addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9130,
        crate::dispatch::tile_graph::add_reference_action(
            e,
            crate::word_as(y),
            crate::word_as(ACTION_COPY),
            crate::word_as(highlighted),
            crate::word_as(TRAIT_Y)
        )
    );
    e.call(0x00a0_9410, &args![y, 0u32]);
    let highlighted = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_HIGHLIGHTED_ITEM).addr()))).addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9130,
        crate::dispatch::tile_graph::add_reference_action(
            e,
            crate::word_as(height),
            crate::word_as(ACTION_COPY),
            crate::word_as(highlighted),
            crate::word_as(TRAIT_HEIGHT)
        )
    );
    e.call(0x00a0_9410, &args![height, 0u32]);
    let highlighted = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_HIGHLIGHTED_ITEM).addr()))).addr();
    if engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_aa80,
        crate::interface::item_list_box::fn_0071aa80(e, crate::word_as(highlighted))
    ) != 0
    {
        component_mark_highlight_box(e, this, 1);
    } else {
        component_mark_highlight_box(e, this, 0);
    }
}

// Typed from 0075aef0
pub fn list_box_terminal_menu_item_set_total_list_height(e: &mut Engine, this: Ptr) {
    const P_CONTAINER_RECT: u32 = 0xc;
    const TRAIT_HEIGHT: u32 = 0xfb0;
    const ZERO: u32 = 0x0101_2060;
    const F_TOTAL_LIST_HEIGHT: u32 = 0x20;
    const ARGUMENT: u32 = 2;
    const TEXT_SCROLL_DELTA: u32 = 0x0106_f90c;
    const P_SCROLL_BAR: u32 = 0x14;
    const TEXT_NUMBER_OF_ITEMS: u32 = 0x0106_f8f8;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).is_null() {
        return;
    }
    let container = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
    let height =
        crate::native::to_float(component_float_trait(e, container, TRAIT_HEIGHT)).to_bits();
    let mut steps = 1i32;
    let zero = e.mem.f64(ZERO);
    let total = e
        .mem
        .f32(this.byte_add(F_TOTAL_LIST_HEIGHT).addr())
        .to_bits();
    if (engine_core::x87::x87_m32(total) > zero) && (engine_core::x87::x87_m32(height) > zero) {
        let total = e
            .mem
            .f32(this.byte_add(F_TOTAL_LIST_HEIGHT).addr())
            .to_bits();
        if engine_core::x87::x87_m32(height) < engine_core::x87::x87_m32(total) {
            let unfiltered = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x0075_b020, crate::interface::inventory_dialog::list_box_terminal_menu_item_num_unfiltered(e, crate::word_as(this)); inline)).i32();
            let count = f64::from(u32::from_ne_bytes(unfiltered.to_ne_bytes()));
            let total = e
                .mem
                .f32(this.byte_add(F_TOTAL_LIST_HEIGHT).addr())
                .to_bits();
            let difference = (crate::native::Main24::narrow(engine_core::x87::x87_m32(total))
                - crate::native::Main24::narrow(engine_core::x87::x87_m32(height)))
            .wide();
            let product = (crate::native::Main24::narrow(count)
                * crate::native::Main24::narrow(difference))
            .wide();
            let total = e
                .mem
                .f32(this.byte_add(F_TOTAL_LIST_HEIGHT).addr())
                .to_bits();
            let share = crate::native::to_float(
                (crate::native::Main24::narrow(product)
                    / crate::native::Main24::narrow(engine_core::x87::x87_m32(total)))
                .wide(),
            )
            .to_bits();
            let rounded = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_4430, crate::cell_refs::operations::teswater_query(e, crate::word_as(share)); registers share).f64();
            let whole = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, rounded)
            ))
            .u32();
            steps = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0064_7b70,
                crate::forms::methods::object_get_3(
                    e,
                    crate::word_as(whole.wrapping_add(1)),
                    crate::word_as(ARGUMENT)
                )
            );
        }
        if steps > 1 {
            let total = e
                .mem
                .f32(this.byte_add(F_TOTAL_LIST_HEIGHT).addr())
                .to_bits();
            let difference = (crate::native::Main24::narrow(engine_core::x87::x87_m32(total))
                - crate::native::Main24::narrow(engine_core::x87::x87_m32(height)))
            .wide();
            let delta = crate::native::to_float(
                (crate::native::Main24::narrow(difference)
                    / crate::native::Main24::narrow(f64::from(steps.wrapping_sub(1))))
                .wide(),
            )
            .to_bits();
            let id = u32::from_ne_bytes(
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1860,
                    crate::dispatch::text_traits::lookup(e, crate::word_as(TEXT_SCROLL_DELTA))
                )
                .to_ne_bytes(),
            );
            let container =
                (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(container), crate::word_as(id), crate::word_as(delta), 1u8); words container, id, delta, 1u32);
        }
    }
    if !((Ptr::<()>::new(e.mem.u32(this.byte_add(P_SCROLL_BAR).addr()))).is_null()) {
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(TEXT_NUMBER_OF_ITEMS))
            )
            .to_ne_bytes(),
        );
        let scroll_bar = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_SCROLL_BAR).addr()))).addr();
        component_set_int(e, scroll_bar, id, u32::from_ne_bytes(steps.to_ne_bytes()));
    }
}

// Typed from 0075b210
pub fn container_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const LIMIT: i32 = 0x13;
    const VALUE: u32 = 0x28;
    const VALUE_2: u32 = 4;
    if (0..LIMIT).contains(&id) {
        e.mem.set_u32(
            this.addr()
                .wrapping_add(VALUE + (VALUE_2 * u32::from_ne_bytes(id.to_ne_bytes()))),
            tile,
        );
    }
}

// Typed from 0075baf0
pub fn container_menu_play_container_sound(
    e: &mut Engine,
    _this: Ptr,
    reference: u32,
    opening: u8,
) {
    const LIMIT: i32 = 0x1b;
    const LIMIT_2: i32 = 0x29;
    const LIMIT_3: i32 = 0x2b;
    const OPEN_SOUND_NAME: u32 = 0x0107_229c;
    const CLOSE_SOUND_NAME: u32 = 0x0107_2288;
    const FRAME_BYTES: u32 = 0xc;
    const ARGUMENT: u32 = 0x121;
    if reference == 0 {
        return;
    }
    let base = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let kind = i32::from_ne_bytes(engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32().to_ne_bytes());
    let mut sound = 0u32;
    if kind == LIMIT {
        let base = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, reference)
        );
        sound = if opening != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008c_e390,
                crate::ai::run_008ce180::word_at_8c(e, crate::word_as(base))
            )
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0051_6bf0,
                crate::forms::fields::tesobjectcont_read_u32_at_90(e, crate::word_as(base))
            )
        };
    } else {
        if (kind > LIMIT_2) && (kind <= LIMIT_3) {
            let name = if opening != 0 {
                OPEN_SOUND_NAME
            } else {
                CLOSE_SOUND_NAME
            };
            component_play_named_sound(e, name);
        }
    }
    if sound != 0 {
        e.with_stack(FRAME_BYTES, |e, handle| {
            let file = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0051_1840,
                crate::dispatch::forward::forward_to_member_get_location_name(
                    e,
                    crate::word_as(sound)
                )
            );
            let audio = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            let played = engine_core::typed_call!(
                crate::audio::FAMILY,
                0x00ad_7480,
                crate::audio::bsaudio::bs_audio_get_sound_handle_by_filename(
                    e,
                    crate::word_as(audio),
                    crate::word_as(handle),
                    crate::word_as(file),
                    crate::word_as(ARGUMENT),
                    crate::word_as(sound)
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, crate::word_as(played), crate::word_as(0u32))
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
            );
        });
    }
}

// Typed from 0075bc80
pub fn container_menu_init_container_mode(e: &mut Engine, this: Ptr) {
    const E_CONTAINER_MODE: u32 = 0x80;
    const CASE: i32 = 2;
    const P_CONTAINER_REF: u32 = 0x74;
    const CASE_2: i32 = 3;
    const COMPANION_SOUND: u32 = 0x0107_22b0;
    const COMPANION_OPEN_TOPIC: u32 = 0x0107_1f80;
    const ARGUMENT: u32 = 0x50;
    const TRAIT_VISIBLE: i32 = 0xfa3;
    const CASE_3: i32 = 4;
    const RECORD: u32 = 0x011d_3c40;
    const ARGUMENT_2: u32 = 0x2c;
    const TRAIT_STRING: i32 = 0xfc4;
    const PLAYER: u32 = 0x011d_ea3c;
    const STEP: u32 = 0x30;
    const FIELD_50: u32 = 0x50;
    const FIELD_28: u32 = 0x28;
    const FIELD_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_44: u32 = 0x44;
    match e.mem.i32(this.byte_add(E_CONTAINER_MODE).addr()) {
        1 | CASE => {
            if e.mem.u32(this.byte_add(P_CONTAINER_REF).addr()) != 0 {
                let reference = e.mem.u32(this.byte_add(P_CONTAINER_REF).addr());
                let name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
                );
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_e8c0, crate::interface::inventory_dialog::container_menu_set_container_title(e, crate::word_as(this), crate::word_as(name)); inline);
                let reference = e.mem.u32(this.byte_add(P_CONTAINER_REF).addr());
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_baf0, crate::interface::menu_navigation::container_menu_play_container_sound(e, crate::word_as(this), crate::word_as(reference), crate::word_as(1u8)); inline);
            }
        }
        CASE_2 => {
            if e.mem.u32(this.byte_add(P_CONTAINER_REF).addr()) != 0 {
                let reference = e.mem.u32(this.byte_add(P_CONTAINER_REF).addr());
                let name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_d520,
                    crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
                );
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_e8c0, crate::interface::inventory_dialog::container_menu_set_container_title(e, crate::word_as(this), crate::word_as(name)); inline);
                component_play_named_sound(e, COMPANION_SOUND);
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0076_3ff0,
                    crate::interface::operations::dialog_menu_service_start(e)
                );
                component_play_bark(e, COMPANION_OPEN_TOPIC);
            }
            let tile = {
                let object = this.addr();
                e.mem.u32(object.wrapping_add(ARGUMENT))
            };
            component_set_trait_from_int(e, tile, TRAIT_VISIBLE, 0);
        }
        CASE_3 => {
            let text = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(RECORD))
            );
            let tile = {
                let object = this.addr();
                e.mem.u32(object.wrapping_add(ARGUMENT_2))
            };
            component_set_string(e, tile, TRAIT_STRING, text);
            let player = e.mem.u32(PLAYER);
            if engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_1710,
                crate::ai::actor_update::current_weapon(e, crate::word_as(player))
            ) != 0
            {
                let player = e.mem.u32(PLAYER);
                let weapon = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008a_1710,
                    crate::ai::actor_update::current_weapon(e, crate::word_as(player))
                );
                let name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(weapon.wrapping_add(STEP))
                    )
                );
                engine_core::typed_call!(crate::interface::FAMILY, 0x0075_e8c0, crate::interface::inventory_dialog::container_menu_set_container_title(e, crate::word_as(this), crate::word_as(name)); inline);
            }
            for offset in [FIELD_50, FIELD_28, FIELD_30, FIELD_3C, FIELD_44] {
                let tile = {
                    let object = this.addr();
                    e.mem.u32(object.wrapping_add(offset))
                };
                component_set_trait_from_int(e, tile, TRAIT_VISIBLE, 0);
            }
        }
        _ => {}
    };
}

// Typed from 0075fb30
pub fn credits_menu_do_gamepad(e: &mut Engine, _this: Ptr, button: i32, _unused_2: u32) -> bool {
    const LIMIT: i32 = 4;
    const CREDITS_MENU_CLASS: u32 = 0x417;
    const ARGUMENT: u32 = 0x3e9;
    if (-1..=LIMIT).contains(&button) {
        return false;
    }
    if (!(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(
            e,
            crate::word_as(CREDITS_MENU_CLASS)
        )
    ) != 0))
        || (engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_27b0,
            crate::interface::interface_cpp::fn_007027b0(e, crate::word_as(ARGUMENT))
        ) != 0)
    {
        return false;
    }
    engine_core::typed_call!(super::FAMILY,0x0075_f750,super::credits::close(e); inline);
    true
}

// Typed from 00760b40
pub fn creditsmenu_initialize_limit(e: &mut Engine, this: Ptr) {
    const LIMIT: u8 = 0xa;
    const I_FILE_OFFSET: u32 = 0x34;
    const I_FILE_SIZE: u32 = 0x38;
    while (component_text_byte(e, this, 0) != LIMIT)
        && (e.mem.u32(this.byte_add(I_FILE_OFFSET).addr())
            < e.mem.u32(this.byte_add(I_FILE_SIZE).addr()))
    {
        component_advance(e, this, 1);
    }
}

// Typed from 00760bd0
pub fn creditsmenu_get_string(e: &mut Engine, this: Ptr, string: u32) {
    const FRAME_BYTES: u32 = 0x108;
    const LIMIT: u8 = 0xd;
    const LIMIT_2: u8 = 0x3c;
    const LIMIT_3: u8 = 0x3e;
    const LIMIT_4: u8 = 0x2a;
    const I_FILE_OFFSET: u32 = 0x34;
    const I_FILE_SIZE: u32 = 0x38;
    e.with_stack(FRAME_BYTES, |e, buffer| {
        let mut byte = component_text_byte(e, this, 0);
        let mut length = 0u32;
        while ((((byte != LIMIT) && (byte != LIMIT_2)) && (byte != LIMIT_3)) && (byte != LIMIT_4))
            && (e.mem.u32(this.byte_add(I_FILE_OFFSET).addr())
                < e.mem.u32(this.byte_add(I_FILE_SIZE).addr()))
        {
            e.mem.set_u8(buffer.addr().wrapping_add(length), byte);
            length = length.wrapping_add(1);
            component_advance(e, this, 1);
            if e.mem.u32(this.byte_add(I_FILE_OFFSET).addr())
                < e.mem.u32(this.byte_add(I_FILE_SIZE).addr())
            {
                byte = component_text_byte(e, this, 0);
            }
        }
        e.mem.set_u8(buffer.addr().wrapping_add(length), 0);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(string),
                crate::word_as(buffer),
                crate::word_as(0u32)
            )
        );
    });
}

// Typed from 007654f0
pub fn hacking_menu_hacking_menu(e: &mut Engine, this: Ptr) -> Ptr {
    const HACKING_MENU_VTABLE: u32 = 0x0107_28f4;
    const ENTRY_TEXT: u32 = 0xe0;
    const SOUNDS: u32 = 0x12c;
    const ARGUMENT: u32 = 0xc;
    const ARGUMENT_2: u32 = 5;
    const SOUND_HANDLE_CONSTRUCTOR: u32 = 0x0041_a250;
    const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
    const LOG_TILES: u32 = 0x168;
    const GUESS_TILES: u32 = 0x174;
    const WORD_LIST: u32 = 0x180;
    const USED_BONUSES: u32 = 0x188;
    const I_Y_START: u32 = 0x1b4;
    const I_Y_INTERVAL: u32 = 0x1b8;
    const VALUE: i32 = 0x1e;
    const TILES: u32 = 0x10c;
    const ARGUMENT_3: u32 = 0x20;
    const P_PASSWORD: u32 = 0x19c;
    const I_TOT_GUESSES: u32 = 0x1a4;
    const I_NUM_GUESSES: u32 = 0x1a0;
    const I_WORD_LENGTH: u32 = 0x1ac;
    const I_WORDS_HAVE: u32 = 0x1a8;
    const I_CURSOR_X: u32 = 0x1cc;
    const I_BUFFER_POS: u32 = 0x1b0;
    const E_STAGE: u32 = 0x1c4;
    const I_LAST_OFFSET: u32 = 0x1bc;
    const P_OVER_TILE: u32 = 0x1c8;
    const P_LAST_TARGET: u32 = 0x1c0;
    const B_TUTORIAL: u32 = 0x1da;
    const B_USED_RESET: u32 = 0x1d9;
    const B_SUPPRESS_ENTRY: u32 = 0x1d8;
    const DW_ACCESS_TIME: u32 = 0x1d0;
    const P_CURSOR_VIS: u32 = 0x1d4;
    const NAME: u32 = 0x0107_1fec;
    const FLAGS: u32 = 0x31;
    const SLOT: u32 = 0;
    const NAME_2: u32 = 0x0107_28d8;
    const FLAGS_2: u32 = 0x21;
    const SLOT_2: u32 = 1;
    const NAME_3: u32 = 0x0107_28c4;
    const SLOT_3: u32 = 2;
    const NAME_4: u32 = 0x0107_1fd8;
    const SLOT_4: u32 = 3;
    const NAME_5: u32 = 0x0107_1fc4;
    const SLOT_5: u32 = 4;
    const FRAME_BYTES: u32 = 0xc;
    const VALUE_2: u32 = 0xc;
    const IO_LINES: u32 = 0x28;
    const ARGUMENT_4: u32 = 0xb8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c4a0,
        crate::dispatch::menu_lifetime::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, HACKING_MENU_VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6c90,
        crate::interface::small_units::fn_00726c90(e, crate::word_as(base + ENTRY_TEXT))
    );
    e.call(
        0x00ec_782f,
        &args![
            base + SOUNDS,
            ARGUMENT,
            ARGUMENT_2,
            SOUND_HANDLE_CONSTRUCTOR,
            SOUND_HANDLE_DESTRUCTOR
        ],
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f200,
        crate::animation::anim_object::list_construct(e, crate::word_as(base + LOG_TILES))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f200,
        crate::animation::anim_object::list_construct(e, crate::word_as(base + GUESS_TILES))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(base + WORD_LIST))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f200,
        crate::animation::anim_object::list_construct(e, crate::word_as(base + USED_BONUSES))
    );
    e.mem.set_i32(this.byte_add(I_Y_START).addr(), 0);
    e.mem.set_i32(this.byte_add(I_Y_INTERVAL).addr(), VALUE);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + TILES),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
    e.mem.set_u32(this.byte_add(P_PASSWORD).addr(), 0);
    e.mem.set_u32(this.byte_add(I_TOT_GUESSES).addr(), 0);
    e.mem.set_u32(this.byte_add(I_NUM_GUESSES).addr(), 0);
    e.mem.set_u32(this.byte_add(I_WORD_LENGTH).addr(), 0);
    e.mem.set_u32(this.byte_add(I_WORDS_HAVE).addr(), 0);
    e.mem.set_i32(this.byte_add(I_CURSOR_X).addr(), 0);
    e.mem.set_u32(this.byte_add(I_BUFFER_POS).addr(), 0);
    e.mem.set_u32(this.byte_add(E_STAGE).addr(), 0);
    e.mem.set_i32(this.byte_add(I_LAST_OFFSET).addr(), -1);
    e.mem.set_u32(this.byte_add(P_OVER_TILE).addr(), 0);
    e.mem.set_u32(this.byte_add(P_LAST_TARGET).addr(), 0);
    e.mem
        .set_u8(this.byte_add(B_TUTORIAL).addr(), u8::from(false));
    e.mem
        .set_u8(this.byte_add(B_USED_RESET).addr(), u8::from(false));
    e.mem
        .set_u8(this.byte_add(B_SUPPRESS_ENTRY).addr(), u8::from(false));
    e.mem.set_u32(this.byte_add(DW_ACCESS_TIME).addr(), 0);
    e.mem.set_u32(this.byte_add(P_CURSOR_VIS).addr(), 0);
    let manager = engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_9060,
        crate::audio::bsaudiomanager::bs_audio_manager_q_instance(e)
    )
    .addr();
    for (name, flags, slot) in [
        (NAME, FLAGS, SLOT),
        (NAME_2, FLAGS_2, SLOT_2),
        (NAME_3, FLAGS_2, SLOT_3),
        (NAME_4, FLAGS_2, SLOT_4),
        (NAME_5, FLAGS_2, SLOT_5),
    ] {
        e.with_stack(FRAME_BYTES, |e, handle| {
            let found = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_5680, crate::bs_audio::bsaudiomanager::bs_audio_manager_get_sound_handle_by_name(e,crate::word_as(manager),crate::word_as(handle),crate::word_as(name),crate::word_as(flags)); registers manager, handle, name, flags)
                .u32();
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as((base + SOUNDS) + VALUE_2 * slot),
                    crate::word_as(found)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
            );
        });
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + IO_LINES),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_4)
        )
    );
    this
}

// Typed from 00765880
pub fn hacking_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const TILE_COUNT: i32 = 8;
    const TILES: u32 = 0x10c;
    const VALUE: u32 = 4;
    if (0..TILE_COUNT).contains(&id) {
        e.mem.set_u32(
            this.addr()
                .wrapping_add(TILES + (VALUE * u32::from_ne_bytes(id.to_ne_bytes()))),
            tile,
        );
    }
}

// Typed from 0076a670
pub fn hacking_menu_get_garbage_string(e: &mut Engine, _this: Ptr, destination: u32, source: u32) {
    const OPEN_BRACKETS: u32 = 0x011a_0104;
    const CLOSE_BRACKETS: u32 = 0x011a_0100;
    const FIELD_1: u32 = 1;
    let mut length = 1u32;
    let open = e.mem.u32(OPEN_BRACKETS);
    let first = i32::from(e.mem.i8(source));
    let found = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7690,
        crate::crt::string::strchr(e, crate::word_as(open), crate::word_as(first))
    );
    if found != 0 {
        loop {
            let character = e.mem.i8(source.wrapping_add(length));
            if (character == 0)
                || (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_86e1,
                    crate::crt::misc5::isalpha(e, crate::word_as(i32::from(character)))
                ))
                .i32()
                    != 0)
            {
                length = 1;
                break;
            }
            let index = found.wrapping_sub(e.mem.u32(OPEN_BRACKETS));
            let close = e.mem.u32(CLOSE_BRACKETS);
            if character == e.mem.i8(close.wrapping_add(index)) {
                length += FIELD_1;
                break;
            }
            length += FIELD_1;
        }
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(length)
        )
    );
}

// Typed from 0076ae30
pub fn hackingmenu_grid_row(e: &mut Engine, this: Ptr, value: i32, out: Ptr) -> u8 {
    const FIELD_4: u32 = 4;
    const FIELD_1: u32 = 1;
    let mut count = 0u8;
    let mut i = 0u32;
    while i < (e.mem.u32(this.addr() + FIELD_4)) {
        let data = e.mem.u32(this.addr());
        if i32::from(e.mem.u8(data.wrapping_add(i))) == value {
            e.mem.set_u8(
                out.addr().wrapping_add(u32::from(count)),
                i.to_le_bytes()[0],
            );
            count = count.wrapping_add(1);
        }
        i += FIELD_1;
    }
    count
}

// Typed from 0076b960
#[allow(clippy::too_many_arguments)]
pub fn hudmainmenu_update_in_order(
    e: &mut Engine,
    title: Ptr,
    subtitle: Ptr,
    priority: i32,
    display_time: u32,
    mut title_font: i32,
    mut subtitle_font: i32,
    extra_text: Ptr,
) {
    const ARGUMENT: u32 = 0x324;
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 3;
    const FIELD_8: u32 = 8;
    const ARGUMENT_2: u32 = 0x104;
    const FIELD_10C: u32 = 0x10c;
    const FIELD_210: u32 = 0x210;
    const FIELD_214: u32 = 0x214;
    const ARGUMENT_3: u32 = 7;
    const RECORD: u32 = 0x0107_2d78;
    const FIELD_218: u32 = 0x218;
    const RECORD_2: u32 = 0x0107_2cf8;
    const FIELD_21C: u32 = 0x21c;
    const FIELD_220: u32 = 0x220;
    const LIMIT: i32 = 2;
    const RECORD_3: u32 = 0x0107_2c88;
    let update = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    e.mem.set_u32(update + FIELD_4, VALUE);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(update + FIELD_8),
            crate::word_as(ARGUMENT_2),
            crate::word_as(title)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(update + FIELD_10C),
            crate::word_as(ARGUMENT_2),
            crate::word_as(subtitle)
        )
    );
    e.mem.set_u32(update + FIELD_210, display_time);
    e.mem.set_u32(
        update + FIELD_214,
        u32::from_ne_bytes(priority.to_ne_bytes()),
    );
    if title_font == 0 {
        e.call(0x005b_5e40, &args![ARGUMENT_3, RECORD]);
        title_font = -1;
    }
    e.mem.set_u32(
        update + FIELD_218,
        u32::from_ne_bytes(title_font.to_ne_bytes()),
    );
    if subtitle_font == 0 {
        e.call(0x005b_5e40, &args![ARGUMENT_3, RECORD_2]);
        subtitle_font = -1;
    }
    e.mem.set_u32(
        update + FIELD_21C,
        u32::from_ne_bytes(subtitle_font.to_ne_bytes()),
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(update + FIELD_220),
            crate::word_as(ARGUMENT_2),
            crate::word_as(extra_text)
        )
    );
    if priority == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0076_baa0,
            crate::dispatch::unplaced_a_011::hud_list_insert_alt_and_sort(e, update)
        );
    } else {
        if !((1..=LIMIT).contains(&priority)) {
            e.call(0x005b_5e40, &args![ARGUMENT_3, RECORD_3, priority]);
        }
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0076_bad0,
            crate::dispatch::unplaced_a_011::hud_list_insert_and_sort(e, update)
        );
    }
}

// Typed from 0076bdd0
pub fn hud_main_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, attached_tile: Ptr) {
    const LIMIT: i32 = 0x56;
    const FIELD_28: u32 = 0x28;
    const STEP: u32 = 4;
    if (1..=LIMIT).contains(&id) {
        e.mem.set_u32(
            {
                let tile_id = u32::from_ne_bytes(id.to_ne_bytes());
                (this.addr() + FIELD_28) + (tile_id * STEP)
            },
            attached_tile.addr(),
        );
    }
}

// Typed from 00771540
pub fn hud_main_menu_update_actor_value(e: &mut Engine, this: Ptr, value: u32) {
    const GLOBAL: u32 = 0x011d_ea3c;
    const FIELD_A4: u32 = 0xa4;
    const CASE: u32 = 0xc;
    const SLOT: u32 = 0x20;
    const SLOT_2: u32 = 0xc;
    const ARGUMENT: u32 = 7;
    const FIELD_28: u32 = 0x28;
    const STEP: u32 = 4;
    const CASE_2: u32 = 0x10;
    const SLOT_3: u32 = 0x22c;
    const GLOBAL_2: u32 = 0x011d_96c0;
    const FIELD_2C: u32 = 0x2c;
    let player = e.mem.u32(GLOBAL);
    let actor_values = player + FIELD_A4;
    match value {
        CASE => {
            let maximum = e.vcall(actor_values, SLOT, &args![value]).f32();
            let maximum = engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(e, 0.0f32, crate::word_as(maximum))
            );
            let ratio = if maximum != 0.0f32 {
                let current = e.vcall(actor_values, SLOT_2, &args![value]).f32();
                let current = engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_4010,
                    crate::draw_f::helpers::float_max(e, 0.0f32, crate::word_as(current))
                );
                crate::native::to_float(f64::from(current) / f64::from(maximum))
            } else {
                0.0f32
            };
            let ratio = engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(e, crate::word_as(ratio), 1.0f32)
            );
            let meter = e.mem.u32((this.addr() + FIELD_28) + ARGUMENT * STEP);
            e.inline_helper().call(
                0x0077_48b0,
                &args![Ptr::<()>::new(meter), ratio, 1i32, 0i32, 0i32],
            );
        }
        CASE_2 => {
            let maximum = e.vcall(actor_values, SLOT, &args![value]).f32();
            let mut ratio = if maximum != 0.0f32 {
                let current = e.vcall(actor_values, SLOT_2, &args![value]).f32();
                let current = engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_4010,
                    crate::draw_f::helpers::float_max(e, 0.0f32, crate::word_as(current))
                );
                crate::native::to_float(f64::from(current) / f64::from(maximum))
            } else {
                0.0f32
            };
            if ratio > 1.0f32 {
                ratio = 1.0f32;
            }
            let should_animate = !e.vcall(player, SLOT_3, &args![0u32]).bool();
            let menu = e.mem.u32(GLOBAL_2);
            let meter = e.mem.u32(menu + FIELD_2C);
            e.inline_helper().call(
                0x0077_48b0,
                &args![
                    Ptr::<()>::new(meter),
                    ratio,
                    0i32,
                    i32::from(should_animate),
                    0i32
                ],
            );
        }
        _ => {}
    };
}

// Typed from 007735d0
pub fn hud_main_menu_is_quest_name_showing(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x260;
    const ARGUMENT_2: u32 = 0xe;
    component_quest_text_showing(e, this, ARGUMENT, ARGUMENT_2)
}

// Typed from 00773650
pub fn hud_main_menu_are_objectives_showing(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x261;
    const ARGUMENT_2: u32 = 0xd;
    component_quest_text_showing(e, this, ARGUMENT, ARGUMENT_2)
}

// Typed from 007738c0
pub fn hud_main_menu_set_radiation_level(e: &mut Engine, radiation: f32, accumulated: f32) {
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_1AC: u32 = 0x1ac;
    const ARGUMENT: u32 = 0x1f4;
    const FRAME_BYTES: u32 = 0xc;
    const RECORD: u32 = 0x0107_3498;
    const ARGUMENT_2: u32 = 0x11;
    let sum = crate::native::to_float(f64::from(radiation) + f64::from(accumulated));
    let menu = e.mem.u32(GLOBAL);
    if menu == 0 {
        return;
    }
    let sound = menu + FIELD_1AC;
    if sum.partial_cmp(&0.0f32) != Some(std::cmp::Ordering::Greater) {
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(sound))
        ))
        .bool()
        {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8da0,
                crate::bs_audio::handle::fade_out_and_release(
                    e,
                    crate::word_as(sound),
                    crate::word_as(ARGUMENT)
                )
            );
        }
    } else {
        let valid = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(sound))
        ))
        .bool();
        if (!valid) && (accumulated > 0.0f32) {
            e.with_stack(FRAME_BYTES, |e, handle| {
                let instance = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                );
                let sample = engine_core::typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_7550,
                    crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                        e,
                        crate::word_as(instance),
                        crate::word_as(handle),
                        crate::word_as(RECORD),
                        crate::word_as(ARGUMENT_2)
                    )
                )
                .addr();
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8900,
                    crate::extra_data::access::sound_handle_copy(
                        e,
                        crate::word_as(sound),
                        crate::word_as(sample)
                    )
                );
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                );
            });
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
            );
        }
        e.inline_helper().call(
            0x0077_37c0,
            &args![Ptr::<()>::new(menu), radiation, accumulated],
        );
    }
}

// Typed from 0077f420
pub fn hudmainmenu_update_in_order_2(e: &mut Engine, alternate: u8) {
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_24C: u32 = 0x24c;
    const FIELD_1BC: u32 = 0x1bc;
    const VALUE: u32 = 0x170;
    const VALUE_2: u32 = 0x154;
    const ARGUMENT: u32 = 0xfa3;
    let now = component_hotkey_time(e);
    let hud = e.mem.u32(GLOBAL);
    e.mem.set_u32(hud + FIELD_24C, now);
    let hud = e.mem.u32(GLOBAL);
    if (e.mem.u32(hud + FIELD_1BC) & 1) != 0 {
        let hud = e.mem.u32(GLOBAL);
        let offset = if alternate != 0 { VALUE } else { VALUE_2 };
        let tile = e.mem.u32(hud + offset);
        component_hud_trait(e, tile, ARGUMENT, 1);
    }
}

// Typed from 0077f490
pub fn hudmainmenu_update_in_order_3(e: &mut Engine, alternate: u8) {
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_250: u32 = 0x250;
    const FIELD_1BC: u32 = 0x1bc;
    const MASK: u32 = 8;
    const VALUE: u32 = 0x174;
    const VALUE_2: u32 = 0x158;
    const ARGUMENT: u32 = 0xfa3;
    let now = component_hotkey_time(e);
    let hud = e.mem.u32(GLOBAL);
    e.mem.set_u32(hud + FIELD_250, now);
    let hud = e.mem.u32(GLOBAL);
    if (e.mem.u32(hud + FIELD_1BC) & MASK) != 0 {
        let hud = e.mem.u32(GLOBAL);
        let offset = if alternate != 0 { VALUE } else { VALUE_2 };
        let tile = e.mem.u32(hud + offset);
        component_hud_trait(e, tile, ARGUMENT, 1);
    }
}

// Typed from 0077ffd0
pub fn inventory_menu_save_page_state(e: &mut Engine) {
    const INVENTORY_MENU: u32 = 0x011d_9ea4;
    const INVENTORY_LIST: u32 = 0xb8;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0xfac;
    const PAGE_STATES: u32 = 0x88;
    const VALUE: u32 = 8;
    const SCROLL_TRAIT_NAME: u32 = 0x0107_02d8;
    const FIELD_4: u32 = 4;
    let slot = component_page_slot(e);
    let list = e.mem.u32(INVENTORY_MENU) + INVENTORY_LIST;
    let row = if e.vcall(list, SLOT, &args![]).u32() != 0 {
        let list = e.mem.u32(INVENTORY_MENU) + INVENTORY_LIST;
        let tile = e.vcall(list, SLOT, &args![]).u32();
        let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(ARGUMENT)); registers tile, ARGUMENT).f64();
        component_ftol(e, value)
    } else {
        -1
    };
    e.mem.set_i32(
        e.mem
            .u32(INVENTORY_MENU)
            .wrapping_add(PAGE_STATES + (VALUE * slot)),
        row,
    );
    let trait_id = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(SCROLL_TRAIT_NAME))
        )
        .to_ne_bytes(),
    );
    let list = e.mem.u32(INVENTORY_MENU) + INVENTORY_LIST;
    let tile = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(list))
    );
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id)); registers tile, trait_id).f64();
    let scroll = component_ftol(e, value);
    e.mem.set_i32(
        e.mem
            .u32(INVENTORY_MENU)
            .wrapping_add((PAGE_STATES + (VALUE * slot)) + FIELD_4),
        scroll,
    );
}

// Typed from 007800c0
pub fn inventory_menu_load_page_state(e: &mut Engine) {
    const INVENTORY_MENU: u32 = 0x011d_9ea4;
    const PAGE_STATES: u32 = 0x88;
    const VALUE: u32 = 8;
    const FIELD_4: u32 = 4;
    const INVENTORY_LIST: u32 = 0xb8;
    let slot = component_page_slot(e);
    let state = e
        .mem
        .u32(INVENTORY_MENU)
        .wrapping_add(PAGE_STATES + (VALUE * slot));
    let scroll = crate::native::to_float(f64::from(e.mem.i32(state + FIELD_4))).to_bits();
    let row = crate::native::to_float(f64::from(e.mem.i32(state))).to_bits();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_32e0,
        crate::interface::methods::inventorymenu_update_list_restore_state(
            e,
            crate::word_as(Ptr::<()>::new(e.mem.u32(INVENTORY_MENU) + INVENTORY_LIST)),
            crate::word_as(row),
            crate::word_as(scroll)
        )
    );
}

// Typed from 00784b90
pub fn level_up_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const LIMIT: i32 = 0xa;
    const MENU_TILES: u32 = 0x2c;
    const VALUE: u32 = 4;
    if (0..LIMIT).contains(&id) {
        e.mem.set_u32(
            (this.addr() + MENU_TILES) + (VALUE * u32::from_ne_bytes(id.to_ne_bytes())),
            tile,
        );
    }
}

// Typed from 00785280
pub fn level_up_menu_do_enter(e: &mut Engine, this: Ptr, id: u32, tile: u32) {
    const CASE: u32 = 0xb;
    const SKILLS_LIST: u32 = 0x64;
    const ARGUMENT: u32 = 3;
    const MENU_TILES: u32 = 0x2c;
    const VALUE: u32 = 4;
    const ARGUMENT_2: u32 = 0xfcc;
    const ARGUMENT_3: u32 = 4;
    const ARGUMENT_4: u32 = 0xfc4;
    const ARGUMENT_5: u32 = 0xfa3;
    const ARGUMENT_6: u32 = 9;
    const CASE_2: u32 = 0xc;
    const PERKS_LIST: u32 = 0x94;
    const FIELD_2C: u32 = 0x2c;
    const FRAME_BYTES: u32 = 0x200;
    const ARGUMENT_7: u32 = 0x200;
    const CASE_3: u32 = 0xd;
    const CASE_4: u32 = 0xe;
    const SLOT: u32 = 0;
    const SLOT_2: u32 = 0x10;
    const ARGUMENT_8: u32 = 0xb;
    let base = this.addr();
    match id {
        CASE => {
            let value = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_1110,
                crate::interface::stats_menu::fn_007e1110(
                    e,
                    crate::word_as(base + SKILLS_LIST),
                    crate::word_as(tile)
                )
            );
            let icon = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0066_e9f0,
                crate::forms::actorvalue::actor_value_get_actor_value_icon(
                    e,
                    crate::word_as(value)
                )
            );
            let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT);
            component_set_string_2(e, target, ARGUMENT_2, icon);
            let value = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_1110,
                crate::interface::stats_menu::fn_007e1110(
                    e,
                    crate::word_as(base + SKILLS_LIST),
                    crate::word_as(tile)
                )
            );
            let description = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0066_e9b0,
                crate::forms::actorvalue::actor_value_get_actor_value_desc(
                    e,
                    crate::word_as(value)
                )
            );
            let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT_3);
            component_set_string_2(e, target, ARGUMENT_4, description);
            let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT);
            component_set_int(e, target, ARGUMENT_5, 1);
            let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT_3);
            component_set_int(e, target, ARGUMENT_5, 1);
            let value = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_1110,
                crate::interface::stats_menu::fn_007e1110(
                    e,
                    crate::word_as(base + SKILLS_LIST),
                    crate::word_as(tile)
                )
            );
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0066_ea20,
                crate::forms::actorvalue::actor_value_get_item_weapon_type_badge(
                    e,
                    crate::word_as(value)
                )
            ) != 0
            {
                let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT_6);
                component_set_int(e, target, ARGUMENT_5, 1);
                let value = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007e_1110,
                    crate::interface::stats_menu::fn_007e1110(
                        e,
                        crate::word_as(base + SKILLS_LIST),
                        crate::word_as(tile)
                    )
                );
                let badge = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0066_ea20,
                    crate::forms::actorvalue::actor_value_get_item_weapon_type_badge(
                        e,
                        crate::word_as(value)
                    )
                );
                let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT_6);
                component_set_string_2(e, target, ARGUMENT_2, badge);
            } else {
                let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT_6);
                component_set_int(e, target, ARGUMENT_5, 0);
            }
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_6f30,
                crate::interface::interface_cpp_p2::interface_play_menu_sound(
                    e,
                    crate::word_as(ARGUMENT_3)
                )
            );
        }
        CASE_2 => {
            let perk = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_1110,
                crate::interface::stats_menu::fn_007e1110(
                    e,
                    crate::word_as(base + PERKS_LIST),
                    crate::word_as(tile)
                )
            );
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(perk + FIELD_2C)
                )
            );
            let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT);
            component_set_string_2(e, target, ARGUMENT_2, name);
            e.with_stack(FRAME_BYTES, |e, buffer| {
                let perk = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007e_1110,
                    crate::interface::stats_menu::fn_007e1110(
                        e,
                        crate::word_as(base + PERKS_LIST),
                        crate::word_as(tile)
                    )
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005e_bac0,
                    crate::forms::perk::build_description(
                        e,
                        crate::word_as(perk),
                        crate::word_as(buffer),
                        crate::word_as(ARGUMENT_7)
                    )
                );
                let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT_3);
                component_set_string_2(e, target, ARGUMENT_4, buffer.addr());
            });
            let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT);
            let text = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11f0,
                crate::dispatch::tile::get_string(
                    e,
                    crate::word_as(target),
                    crate::word_as(ARGUMENT_2)
                )
            )
            .addr();
            let length = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(text))
            );
            let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT);
            component_set_int(e, target, ARGUMENT_5, u32::from(length > 1));
            let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT_3);
            component_set_int(e, target, ARGUMENT_5, 1);
            let target = e.mem.u32((base + MENU_TILES) + VALUE * ARGUMENT_6);
            component_set_int(e, target, ARGUMENT_5, 0);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_6f30,
                crate::interface::interface_cpp_p2::interface_play_menu_sound(
                    e,
                    crate::word_as(ARGUMENT_3)
                )
            );
        }
        CASE_3 | CASE_4 => {
            let parent = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0045_cd60,
                engine_core::typed::leaf::word_at_28(e, tile)
            );
            e.vcall(base + SKILLS_LIST, SLOT, &args![parent]);
            let parent = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0045_cd60,
                engine_core::typed::leaf::word_at_28(e, tile)
            );
            e.vcall(base, SLOT_2, &args![ARGUMENT_8, parent]);
        }
        _ => {}
    };
}

// Typed from 00788740
pub fn loading_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const TILE_COUNT: i32 = 0x26;
    const TILES: u32 = 0x28;
    const STEP: u32 = 4;
    if (tile != 0) && ((0..TILE_COUNT).contains(&id)) {
        e.mem.set_u32(
            (this.addr() + TILES) + (u32::from_ne_bytes(id.to_ne_bytes()) * STEP),
            tile,
        );
    }
}

// Typed from 00788ab0
pub fn loadingmenu_update_suspend_background_thread(e: &mut Engine, this: Ptr, location: u32) {
    const ARGUMENT: u32 = 3;
    const STEP: u32 = 0xfa0;
    const M__TILE_CROSS_FADE_START_TIME: u32 = 0x5b4;
    const SKIP_OWNER: u32 = 0x011d_df38;
    const MENU_REPLACED: u32 = 0x011d_8907;
    const SLOT: u32 = 0;
    const P_LOCATION: u32 = 0x1e8;
    const UI_NEXT_BACKGROUND_SWAP: u32 = 0x1e0;
    const COUNT: u32 = 2;
    const M__SLIDE_COUNT: u32 = 0x5b8;
    const SLOT_WHEEL: u32 = 0x54;
    const ARGUMENT_2: u32 = 0xfa3;
    const DO_TILE_UPDATE: u32 = 0x011a_0295;
    if !component_flag(e, this, ARGUMENT) {
        return;
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_cfc0,
        crate::interface::operations::loading_menu_suspend_background_thread(e)
    );
    let start = component_now(e).wrapping_sub(STEP);
    e.mem
        .set_u32(this.byte_add(M__TILE_CROSS_FADE_START_TIME).addr(), start);
    let skip_owner = e.mem.u32(SKIP_OWNER);
    if (e.mem.u8(MENU_REPLACED) != 0)
        || engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(skip_owner))
        )
    {
        let class = engine_core::typed_call!(
            super::FAMILY,
            0x0070_ede0,
            super::unplaced_a_012::constant_menu_id_3f5(e)
        );
        let found = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
        );
        let menu = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(found))
        )
        .addr();
        if (menu != 0)
            && (!engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_4080,
                crate::cell_refs::methods::get_offset_2(e, crate::word_as(menu), 1u32)
            ))
        {
            e.vcall(menu, SLOT, &args![1u32]);
        }
    }
    if component_overlay_active(e) {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0078_afa0, crate::interface::components::loadingmenu_invoke_argument(e, crate::word_as(this), crate::word_as(0u8)); words this, 0u8);
    } else {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0078_afa0, crate::interface::components::loadingmenu_invoke_argument(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_aec0,
            crate::interface::components::loadingmenu_invoke_skip_test(e, crate::word_as(this))
        );
    }
    e.mem.set_u32(
        this.byte_add(P_LOCATION).addr(),
        (Ptr::<()>::new(location)).addr(),
    );
    e.inline_helper().call(0x0078_a5a0, &args![this]);
    e.mem.set_u32(
        this.byte_add(P_LOCATION).addr(),
        (Ptr::<()>::new(location)).addr(),
    );
    let swap = component_now(e);
    e.mem
        .set_u32(this.byte_add(UI_NEXT_BACKGROUND_SWAP).addr(), swap);
    for _ in 0..COUNT {
        let count = e.mem.u32(this.byte_add(M__SLIDE_COUNT).addr());
        e.mem
            .set_u32(this.byte_add(M__SLIDE_COUNT).addr(), count.wrapping_add(1));
        e.inline_helper().call(0x0078_a280, &args![this, 0u32]);
        e.inline_helper().call(0x0078_a9f0, &args![this]);
        e.inline_helper().call(0x0078_a3e0, &args![this, 0u32]);
        e.inline_helper().call(0x0078_abd0, &args![this]);
    }
    component_set_flag(e, this, ARGUMENT, 0);
    component_decals_begin(e);
    let wheel = e.mem.u32(this.addr() + SLOT_WHEEL);
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_40a0,
        crate::dispatch::tile_graph::is_visible(e, crate::word_as(wheel))
    ) {
        component_set_int_2(e, wheel, ARGUMENT_2, 1);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_a230,
            crate::interface::operations::loadingmenu_invoke_tile_show_frame(
                e,
                crate::word_as(this)
            )
        );
    }
    let player = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let player_tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0045_cd60,
        engine_core::typed::leaf::word_at_28(e, player)
    );
    component_set_int_2(e, player_tile, ARGUMENT_2, 0);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_4200, crate::dispatch::tile_graph::update_all(e, crate::word_as(1u32)); words 1u32);
    component_decals_end(e);
    e.mem.set_u8(DO_TILE_UPDATE, 1);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_d020,
        crate::interface::operations::loading_menu_resume_background_thread(e)
    );
}

// Typed from 00788cc0
pub fn loading_menu_create(
    e: &mut Engine,
    location: u32,
    resume_thread: u8,
    hidden_flag: u8,
) -> u32 {
    const MENU_INSTANCE: u32 = 0x011d_a0c0;
    const ARGUMENT: u32 = 3;
    const ARGUMENT_2: u32 = 0xa;
    const READING_MENU_FILE: u32 = 0x011d_a0c8;
    const MENU_FILE_PATH: u32 = 0x0107_3f04;
    const SLOT: u32 = 0x34;
    const LOADING_THREAD: u32 = 0x011d_a0c4;
    const ARGUMENT_3: u32 = 0x4c;
    const SLOT_FADE_A: u32 = 0xa8;
    const ARGUMENT_4: u32 = 0xfa9;
    const SLOT_FADE_B: u32 = 0xac;
    const SLOT_2: u32 = 0;
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_8f20,
        crate::interface::fields::loadingmenu_return_constant(e)
    );
    let existing = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    );
    if existing != 0 {
        let menu = Ptr::<()>::new(e.mem.u32(MENU_INSTANCE));
        component_set_flag(e, menu, ARGUMENT, 1);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0078_8ab0, crate::interface::menu_navigation::loadingmenu_update_suspend_background_thread(e, crate::word_as(menu), crate::word_as(location)); inline);
        let menu = Ptr::<()>::new(e.mem.u32(MENU_INSTANCE));
        component_set_flag(e, menu, ARGUMENT_2, hidden_flag);
        return existing;
    }
    e.mem.set_u8(READING_MENU_FILE, 1);
    let player = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let root = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(player))
    )
    .addr();
    let tile_root = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(root),
            crate::word_as(MENU_FILE_PATH)
        )
    )
    .addr();
    e.mem.set_u8(READING_MENU_FILE, 0);
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile_root))
    )
    .addr();
    if menu != 0 {
        let class = e.vcall(menu, SLOT, &args![]).u32();
        if class
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_8f20,
                crate::interface::fields::loadingmenu_return_constant(e)
            )
        {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_7740,
                crate::interface::control::interface_manager_set_cursor_alpha(
                    e,
                    crate::word_as(0u32)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_dc70,
                crate::dispatch::menu_archive::set_tile(
                    e,
                    crate::word_as(menu),
                    crate::word_as(tile_root),
                    crate::word_as(0u32)
                );
                words menu, tile_root, 0u32
            );
            e.mem.set_u32(MENU_INSTANCE, menu);
            let me = Ptr::<()>::new(menu);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_b810,
                crate::interface::loading_menu::fn_0078b810(e, crate::word_as(me))
            );
            e.inline_helper().call(0x0078_8f30, &args![me]);
            e.inline_helper().call(0x0078_8f80, &args![me]);
            e.inline_helper().call(0x0078_9080, &args![me]);
            e.inline_helper().call(0x0078_8fe0, &args![me]);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_b6a0,
                crate::interface::loading_menu::fn_0078b6a0(
                    e,
                    crate::word_as(me),
                    crate::word_as(0u32)
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_b6f0,
                crate::interface::loading_menu::fn_0078b6f0(
                    e,
                    crate::word_as(me),
                    crate::word_as(0u32)
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_b650,
                crate::interface::loading_menu::fn_0078b650(
                    e,
                    crate::word_as(me),
                    crate::word_as(0u32)
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_b7c0,
                crate::interface::loading_menu::fn_0078b7c0(
                    e,
                    crate::word_as(me),
                    crate::word_as(0u32)
                )
            );
            e.inline_helper().call(0x0078_90e0, &args![me, location]);
            component_set_flag(e, me, ARGUMENT_2, hidden_flag);
            if e.mem.u32(LOADING_THREAD) == 0 {
                let block = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))
                )
                .addr();
                let thread = if block != 0 {
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0078_d2f0,
                        crate::interface::operations::loading_menu_thread_loading_menu_thread(
                            e,
                            crate::word_as(block)
                        )
                    )
                    .addr()
                } else {
                    0u32
                };
                e.mem.set_u32(LOADING_THREAD, thread);
            } else {
                if resume_thread != 0 {
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0078_d020,
                        crate::interface::operations::loading_menu_resume_background_thread(e)
                    );
                }
            }
            let fade_a = e.mem.u32(me.addr() + SLOT_FADE_A);
            component_set_int_2(e, fade_a, ARGUMENT_4, 0);
            let fade_b = e.mem.u32(me.addr() + SLOT_FADE_B);
            component_set_int_2(e, fade_b, ARGUMENT_4, 0);
            return tile_root;
        }
    }
    if (menu != 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, menu)
        )) != 0)
    {
        e.vcall(menu, SLOT_2, &args![1u32]);
    }
    0
}

// Typed from 0078afc0
pub fn loadingmenu_invoke_load_screen_type_folded(
    e: &mut Engine,
    this: Ptr,
    item: u32,
    value: f32,
    mode: i32,
) {
    const ARGUMENT: u32 = 6;
    const CASE: u32 = 2;
    const CASE_2: u32 = 3;
    const CASE_3: u32 = 4;
    if !component_flag(e, this, ARGUMENT) {
        return;
    }
    let item = component_screen_or_default(e, this, item);
    if item == 0 {
        return;
    }
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(item))
    ) == 0
    {
        return;
    }
    match engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_7130,
        crate::forms::load_screen::object_word(e, crate::word_as(item))
    ) {
        1 => {
            e.inline_helper()
                .call(0x0078_b360, &args![this, value, mode]);
        }
        CASE => {
            e.inline_helper()
                .call(0x0078_b190, &args![this, value, mode]);
        }
        CASE_2 => {
            e.inline_helper()
                .call(0x0078_b220, &args![this, value, mode]);
        }
        CASE_3 => {
            e.inline_helper()
                .call(0x0078_b100, &args![this, value, mode]);
        }
        _ => {}
    };
}

// Typed from 0078bb60
pub fn loadingmenu_update_load_screen_type_folded(e: &mut Engine, this: Ptr, item: u32) {
    const ARGUMENT: u32 = 6;
    const CASE: u32 = 2;
    const CASE_2: u32 = 3;
    const CASE_3: u32 = 4;
    const LAYOUT_FLAG: u32 = 0x011a_0296;
    if !component_flag(e, this, ARGUMENT) {
        return;
    }
    let item = component_screen_or_default(e, this, item);
    if item == 0 {
        return;
    }
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(item))
    ) != 0
    {
        let data = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_bc60,
            crate::interface::methods::loadingmenu_get_offset(e, crate::word_as(item))
        );
        e.inline_helper().call(0x0078_b9b0, &args![this, data]);
        match engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005a_7130,
            crate::forms::load_screen::object_word(e, crate::word_as(item))
        ) {
            1 => {
                e.inline_helper().call(0x0078_c210, &args![this, data]);
            }
            CASE => {
                e.inline_helper().call(0x0078_bf80, &args![this, data]);
            }
            CASE_2 => {
                e.inline_helper().call(0x0078_c770, &args![this, data]);
            }
            CASE_3 => {
                e.inline_helper().call(0x0078_bc80, &args![this, data]);
            }
            _ => {}
        };
    }
    e.mem.set_u8(LAYOUT_FLAG, 0);
}

// Typed from 007927a0
pub fn love_tester_menu_do_key(e: &mut Engine, this: Ptr, key: u32) -> u8 {
    const CASE: u32 = 0x8000_0001;
    const CASE_2: u32 = 0x8000_0002;
    const SLOT: u32 = 0xc;
    const LIMIT: u32 = 0x8000_0001;
    const CASE_3: u32 = 0x8000_0003;
    const CASE_4: u32 = 0x2b;
    const CASE_5: u32 = 0x3d;
    const CASE_6: u32 = 0x8000_0004;
    const CASE_7: u32 = 0x2d;
    const CASE_8: u32 = 0x5f;
    let base = this.addr();
    match key {
        CASE | CASE_2 => {
            e.vcall(base, SLOT, &args![u32::from(key == LIMIT), 0u32]);
            1
        }
        CASE_3 | CASE_4 | CASE_5 => {
            let index = e.inline_helper().call(0x0079_4d30, &args![this]).i32();
            u8::from(component_raise_page_value(e, base, index))
        }
        CASE_6 | CASE_7 | CASE_8 => {
            let index = e.inline_helper().call(0x0079_4d30, &args![this]).i32();
            u8::from(component_lower_page_value(e, base, index))
        }
        _ => 0,
    }
}

// Typed from 00794e70
pub fn love_tester_button_construct(
    e: &mut Engine,
    this: Ptr,
    click: u32,
    refresh: u32,
    name: u32,
) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_8),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(base, click);
    e.mem.set_u32(base + FIELD_4, refresh);
    let model = e.mem.u32(e.mem.u32(MENU_INSTANCE) + FIELD_5C);
    let object = component_object_by_name(e, model, name);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_8),
            crate::word_as(object)
        )
    );
    let model = e.mem.u32(e.mem.u32(MENU_INSTANCE) + FIELD_5C);
    let object = component_object_by_name(e, model, name);
    let image = component_shader_property(e, object);
    e.mem.set_u32(base + FIELD_C, image);
    this
}

// Typed from 00795700
pub fn lovetestermenu_invoke_get_total_points_used(e: &mut Engine, button: u32) {
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    const FIELD_48: u32 = 0x48;
    const LIMIT: i32 = 8;
    const FIELD_58: u32 = 0x58;
    const FIELD_200: u32 = 0x200;
    const FIELD_204: u32 = 0x204;
    const FIELD_C: u32 = 0xc;
    let instance = e.mem.u32(MENU_INSTANCE);
    let summary_with_points = (e.mem.i32(instance + FIELD_48) == LIMIT)
        && ({
            let used = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0079_4d80,
                crate::interface::control::special_book_menu_get_total_points_used(
                    e,
                    crate::word_as(instance)
                )
            ) as i32;
            used < (e.mem.i32(e.mem.u32(MENU_INSTANCE) + FIELD_58))
        });
    let slot = if summary_with_points {
        e.mem.u32(MENU_INSTANCE) + FIELD_200
    } else {
        e.mem.u32(MENU_INSTANCE) + FIELD_204
    };
    let texture = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    );
    let image = e.mem.u32(button + FIELD_C);
    component_show_texture(e, image, texture);
}

// Typed from 007957c0
pub fn lovetestermenu_invoke_menu_instance(e: &mut Engine, button: u32) {
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    const FIELD_24: u32 = 0x24;
    if e.mem.u32(MENU_INSTANCE) == 0 {
        return;
    }
    let index = e.mem.i32(button + FIELD_24);
    component_lower_and_refresh(e, index);
}

// Typed from 007958e0
pub fn lovetestermenu_invoke_menu_instance_2(e: &mut Engine, _unused_0: u32) {
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    if e.mem.u32(MENU_INSTANCE) == 0 {
        return;
    }
    let instance = e.mem.u32(MENU_INSTANCE);
    let index = e
        .inline_helper()
        .call(0x0079_4d30, &args![Ptr::<()>::new(instance)])
        .i32();
    component_lower_and_refresh(e, index);
}

// Typed from 00795a00
pub fn lovetestermenu_invoke_get_total_points_used_2(e: &mut Engine, button: u32) {
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    const FIELD_24: u32 = 0x24;
    const LIMIT: i32 = 0xa;
    const SOUND_VALUE_UP: u32 = 0x0107_47ac;
    const FIELD_58: u32 = 0x58;
    const ARGUMENT: u32 = 0xa;
    const PLAYER: u32 = 0x011d_ea3c;
    if e.mem.u32(MENU_INSTANCE) == 0 {
        return;
    }
    let index = e.mem.i32(button + FIELD_24);
    if index != (-1) {
        let value = component_player_value_3(e, u32::from_ne_bytes(index.to_ne_bytes()));
        if value < LIMIT {
            component_play_sound_held(e, SOUND_VALUE_UP);
        }
        let instance = e.mem.u32(MENU_INSTANCE);
        let used = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0079_4d80,
            crate::interface::control::special_book_menu_get_total_points_used(
                e,
                crate::word_as(instance)
            )
        ) as i32;
        if used < (e.mem.i32(e.mem.u32(MENU_INSTANCE) + FIELD_58)) {
            let raised = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004a_8f20,
                crate::forms::methods::object_get_2(
                    e,
                    crate::word_as(value.wrapping_add(1)),
                    crate::word_as(ARGUMENT)
                )
            ))
            .u32();
            let player = e.mem.u32(PLAYER);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0093_a7c0,
                crate::ai::player_character::player_character_set_actor_base_value(
                    e,
                    crate::word_as(player),
                    crate::word_as(index),
                    crate::word_as(raised)
                )
            );
        }
    }
    let instance = e.mem.u32(MENU_INSTANCE);
    e.inline_helper()
        .call(0x0079_5e20, &args![Ptr::<()>::new(instance)]);
}

// Typed from 00795b30
pub fn lovetestermenu_read_global(e: &mut Engine) {
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    const LIMIT: i32 = 0xa;
    const SOUND_VALUE_UP: u32 = 0x0107_47ac;
    const FIELD_58: u32 = 0x58;
    const ARGUMENT: u32 = 0xa;
    const PLAYER: u32 = 0x011d_ea3c;
    if e.mem.u32(MENU_INSTANCE) == 0 {
        return;
    }
    let instance = e.mem.u32(MENU_INSTANCE);
    let index = e
        .inline_helper()
        .call(0x0079_4d30, &args![Ptr::<()>::new(instance)])
        .i32();
    if index != (-1) {
        let value = component_player_value_3(e, u32::from_ne_bytes(index.to_ne_bytes()));
        if value < LIMIT {
            component_play_sound_held(e, SOUND_VALUE_UP);
        }
        let instance = e.mem.u32(MENU_INSTANCE);
        let used = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0079_4d80,
            crate::interface::control::special_book_menu_get_total_points_used(
                e,
                crate::word_as(instance)
            )
        ) as i32;
        if used < (e.mem.i32(e.mem.u32(MENU_INSTANCE) + FIELD_58)) {
            let raised = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004a_8f20,
                crate::forms::methods::object_get_2(
                    e,
                    crate::word_as(value.wrapping_add(1)),
                    crate::word_as(ARGUMENT)
                )
            ))
            .u32();
            let player = e.mem.u32(PLAYER);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0093_a7c0,
                crate::ai::player_character::player_character_set_actor_base_value(
                    e,
                    crate::word_as(player),
                    crate::word_as(index),
                    crate::word_as(raised)
                )
            );
        }
    }
    let instance = e.mem.u32(MENU_INSTANCE);
    e.inline_helper()
        .call(0x0079_5e20, &args![Ptr::<()>::new(instance)]);
}

// Typed from 00795ce0
pub fn love_tester_menu_close_callback(e: &mut Engine, _unused_0: u32) {
    const MENU_INSTANCE: u32 = 0x011d_a2c8;
    const FIELD_58: u32 = 0x58;
    const SOUND_FINISH: u32 = 0x0107_47f4;
    const SOUND_REFUSED: u32 = 0x0107_47e0;
    if e.mem.u32(MENU_INSTANCE) != 0 {
        let instance = e.mem.u32(MENU_INSTANCE);
        let used = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0079_4d80,
            crate::interface::control::special_book_menu_get_total_points_used(
                e,
                crate::word_as(instance)
            )
        ) as i32;
        if used == (e.mem.i32(e.mem.u32(MENU_INSTANCE) + FIELD_58)) {
            component_play_sound(e, SOUND_FINISH);
            e.inline_helper().call(0x0079_17a0, &[]);
            return;
        }
    }
    component_play_sound(e, SOUND_REFUSED);
}

// Typed from 007a8ab0
pub fn sleep_wait_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const LIMIT: i32 = 6;
    const TILES: u32 = 0x28;
    const STRIDE: u32 = 4;
    if (0..LIMIT).contains(&id) {
        let slot = this
            .addr()
            .wrapping_add(TILES)
            .wrapping_add((u32::from_ne_bytes(id.to_ne_bytes())).wrapping_mul(STRIDE));
        e.mem.set_u32(slot, tile);
    }
}

// Typed from 007aa110
pub fn message_menu_do_key(e: &mut Engine, this: Ptr, key: u32) -> bool {
    const FIELD_40: u32 = 0x40;
    const I_WARNING_CONTEXT: u32 = 0x2c;
    const LIMIT: u32 = 0x17;
    const SLOT: u32 = 0x14;
    const SLOT_2: u32 = 0xc;
    const ARGUMENT: u32 = 7;
    const LIMIT_2: u32 = 0x20;
    const STR_HOTKEYS: u32 = 0x20;
    const FRAME_BYTES: u32 = 0x40;
    const FIELD_10: u32 = 0x10;
    const FIELD_1: u32 = 1;
    let mut handled = false;
    let list = this.addr() + FIELD_40;
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_92a0,
        crate::interface::components::messagemenu_read_global_entry_list(e)
    ))
    .ptr::<()>()
    .is_null()
    {
        return handled;
    }
    let current = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_92a0,
        crate::interface::components::messagemenu_read_global_entry_list(e)
    ))
    .ptr::<()>();
    if (key == 1) && (e.mem.u32(current.byte_add(I_WARNING_CONTEXT).addr()) != LIMIT) {
        let count = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_6c40,
            crate::interface::small_units::fn_00726c40(e, crate::word_as(list))
        );
        let item = e
            .vcall(list, SLOT, &args![count.wrapping_sub(1), 0u32])
            .u32();
        e.vcall(this.addr(), SLOT_2, &args![ARGUMENT, item]);
        return true;
    }
    if key == LIMIT_2 {
        let item = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007d_6e90,
            crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(e, Ptr::new(list))
        );
        e.vcall(this.addr(), SLOT_2, &args![u32::MAX, item]);
        return true;
    }
    let hotkeys = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_92a0,
        crate::interface::components::messagemenu_read_global_entry_list(e)
    ))
    .ptr::<()>()
    .byte_add(STR_HOTKEYS);
    if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(hotkeys))
    ) > 0
    {
        let hotkeys = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007a_92a0,
            crate::interface::components::messagemenu_read_global_entry_list(e)
        ))
        .ptr::<()>()
        .byte_add(STR_HOTKEYS);
        let text = component_c_str(e, hotkeys);
        e.with_stack(FRAME_BYTES, |e, frame| {
            let keys = frame.addr() + FIELD_10;
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a4c0,
                crate::forms::debug_string::construct_from_text(
                    e,
                    crate::word_as(keys),
                    crate::word_as(text)
                )
            );
            let mut index = 0u32;
            while index
                < engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(keys))
                )
            {
                let at = engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007a_afb0,
                    crate::interface::methods::messagemenu_query_string_index_assert(
                        e,
                        crate::word_as(keys),
                        crate::word_as(index)
                    )
                );
                let character = u32::from_ne_bytes(i32::from(e.mem.i8(at)).to_ne_bytes());
                let upper = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_a7f4,
                    crate::crt::string::toupper(e, crate::word_as(character))
                );
                let upper_key = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_a7f4,
                    crate::crt::string::toupper(e, crate::word_as(key))
                );
                if upper == upper_key {
                    let item = e.vcall(list, SLOT, &args![index, 0u32]).u32();
                    e.vcall(this.addr(), SLOT_2, &args![ARGUMENT, item]);
                    handled = true;
                    break;
                }
                index += FIELD_1;
            }
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a540,
                crate::forms::debug_string::destruct(e, crate::word_as(keys))
            );
        });
    }
    handled
}

// Typed from 007ac1f0
pub fn race_sex_menu_race_sex_menu(e: &mut Engine, this: Ptr) -> Ptr {
    const RACE_SEX_MENU_VTABLE: u32 = 0x0107_5974;
    const FIELD_90: u32 = 0x90;
    const FIELD_98: u32 = 0x98;
    const FIELD_A0: u32 = 0xa0;
    const ARGUMENT: u32 = 0xc;
    const ARGUMENT_2: u32 = 2;
    const EMPTY_MEMBER_RETURNS_THIS: u32 = 0x0068_15c0;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_DC: u32 = 0xdc;
    const FIELD_F0: u32 = 0xf0;
    const ARGUMENT_3: u32 = 4;
    const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
    const EMPTY_MEMBER: u32 = 0x0048_3710;
    const FIELD_124: u32 = 0x124;
    const ARGUMENT_4: u32 = 0x20;
    const FACE_COORD_CONSTRUCT: u32 = 0x0044_9610;
    const FACE_COORD_DESTRUCT: u32 = 0x0044_9680;
    const FIELD_78: u32 = 0x78;
    const ARGUMENT_5: u32 = 0x18;
    const FIELD_28: u32 = 0x28;
    const ARGUMENT_6: u32 = 0x50;
    const FIELD_B8: u32 = 0xb8;
    const FIELD_BC: u32 = 0xbc;
    const FIELD_EC: u32 = 0xec;
    const VALUE: u32 = 3;
    const FIELD_C8: u32 = 0xc8;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_CC: u32 = 0xcc;
    const COUNT: u32 = 3;
    const ZOOM_BOUND_DEFAULT: u32 = 0x011f_426c;
    const VALUE_2: u32 = 4;
    const FIELD_AC: u32 = 0xac;
    const SLOT: u32 = 0xf0;
    const SOUND_COMPUTER_TERMINAL: u32 = 0x0107_5958;
    const SLOT_2: u32 = 0xfc;
    const SOUND_BIRTH_ROOM: u32 = 0x0107_5948;
    const SLOT_3: u32 = 0x108;
    const SOUND_FACE_GEN_ZOOM: u32 = 0x0107_5938;
    const SLOT_4: u32 = 0x114;
    const SOUND_FACE_GEN_ROTATE: u32 = 0x0107_5924;
    const FRAME_BYTES: u32 = 0xc;
    const ARGUMENT_7: u32 = 0x31;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_120: u32 = 0x120;
    const VALUE_3: u32 = 0x14;
    let base = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c4a0,
        crate::dispatch::menu_lifetime::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, RACE_SEX_MENU_VTABLE);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + FIELD_90))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(base + FIELD_98))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(base + FIELD_A0),
            crate::word_as(ARGUMENT),
            crate::word_as(ARGUMENT_2),
            crate::word_as(EMPTY_MEMBER_RETURNS_THIS)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_D4),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_0560,
        crate::scripts::operations::tesscriptfunctions_construct_8(
            e,
            crate::word_as(base + FIELD_DC)
        )
    );
    e.call(
        0x00ec_782f,
        &args![
            base + FIELD_F0,
            ARGUMENT,
            ARGUMENT_3,
            SOUND_HANDLE_CONSTRUCT,
            EMPTY_MEMBER
        ],
    );
    e.call(
        0x00ec_782f,
        &args![
            base + FIELD_124,
            ARGUMENT_4,
            ARGUMENT_3,
            FACE_COORD_CONSTRUCT,
            FACE_COORD_DESTRUCT
        ],
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + FIELD_78),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_5)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + FIELD_28),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_6)
        )
    );
    e.mem.set_f32(base + FIELD_B8, 0.0f32);
    e.mem.set_u32(base + FIELD_BC, 0);
    e.mem.set_u32(base + FIELD_EC, VALUE);
    e.mem.set_f32(base + FIELD_C8, 0.0f32);
    e.mem.set_f32(base + FIELD_D0, 0.0f32);
    e.mem.set_f32(base + FIELD_CC, 0.0f32);
    for word in 0..COUNT {
        let value = e.mem.u32(ZOOM_BOUND_DEFAULT + VALUE_2 * word);
        e.mem.set_u32((base + FIELD_AC) + VALUE_2 * word, value);
    }
    for word in 0..COUNT {
        let value = e.mem.u32((base + FIELD_AC) + VALUE_2 * word);
        e.mem.set_u32((base + FIELD_A0) + VALUE_2 * word, value);
    }
    let audio = engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_9060,
        crate::audio::bsaudiomanager::bs_audio_manager_q_instance(e)
    )
    .addr();
    for (slot, name) in [
        (SLOT, SOUND_COMPUTER_TERMINAL),
        (SLOT_2, SOUND_BIRTH_ROOM),
        (SLOT_3, SOUND_FACE_GEN_ZOOM),
        (SLOT_4, SOUND_FACE_GEN_ROTATE),
    ] {
        e.with_stack(FRAME_BYTES, |e, handle| {
            let found = engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_5680, crate::bs_audio::bsaudiomanager::bs_audio_manager_get_sound_handle_by_name(e,crate::word_as(audio),crate::word_as(handle),crate::word_as(name),crate::word_as(ARGUMENT_7)); registers audio, handle, name, ARGUMENT_7)
                .u32();
            let slot_handle = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8900,
                crate::extra_data::access::sound_handle_copy(
                    e,
                    crate::word_as(base + slot),
                    crate::word_as(found)
                )
            );
            e.call(0x004f_15a0, &args![slot_handle, 1u32]);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
            );
        });
    }
    e.mem.set_u32(base + FIELD_C4, 0);
    e.mem.set_u32(base + FIELD_C0, 0);
    e.mem.set_u32(base + FIELD_120, VALUE_3);
    this
}

// Typed from 007ac500
pub fn race_sex_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const LIMIT: i32 = 6;
    const FIELD_78: u32 = 0x78;
    const VALUE: u32 = 4;
    if (0..LIMIT).contains(&id) {
        e.mem.set_u32(
            (this.addr() + FIELD_78) + (VALUE * u32::from_ne_bytes(id.to_ne_bytes())),
            tile,
        );
    }
}

// Typed from 007ac560
pub fn race_sex_menu_destructor(e: &mut Engine, this: Ptr) {
    const RACE_SEX_MENU_VTABLE: u32 = 0x0107_5974;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x37c;
    const COUNT: u32 = 0x14;
    const FIELD_28: u32 = 0x28;
    const VALUE: u32 = 4;
    const FIELD_DC: u32 = 0xdc;
    const COUNT_2: u32 = 4;
    const FIELD_F0: u32 = 0xf0;
    const STEP: u32 = 0xc;
    const FIELD_124: u32 = 0x124;
    const ARGUMENT: u32 = 0x20;
    const ARGUMENT_2: u32 = 4;
    const FACE_COORD_DESTRUCT: u32 = 0x0044_9680;
    const ARGUMENT_3: u32 = 0xc;
    const EMPTY_MEMBER: u32 = 0x0048_3710;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_98: u32 = 0x98;
    const FIELD_90: u32 = 0x90;
    let base = this.addr();
    e.mem.set_u32(base, RACE_SEX_MENU_VTABLE);
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_81d0,
        crate::interface::framed::interface_manager_enter_rendered_menu(
            e,
            crate::word_as(interface),
            crate::word_as(0u32)
        )
    );
    let player = e.mem.u32(PLAYER);
    let race = e.vcall(player, SLOT, &args![]).u32();
    {
        let arg0 = race;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0061_3fd0, crate::forms::impact_records::tes_race_kill_egt_data(e, crate::word_as(arg0)); registers arg0)
    };
    for index in 0..COUNT {
        let list = e.mem.u32((base + FIELD_28) + VALUE * index);
        if list != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007a_c700,
                crate::interface::destroy::racesexmenu_scalar_deleting_destructor(
                    e,
                    crate::word_as(Ptr::<()>::new(list)),
                    1u32
                )
            );
        }
    }
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(base + FIELD_DC), 1u8); words base + FIELD_DC, 1u32);
    for index in 0..COUNT_2 {
        let handle = (base + FIELD_F0) + index * STEP;
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(handle))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(handle))
        );
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + FIELD_124),
            crate::word_as(ARGUMENT),
            crate::word_as(ARGUMENT_2),
            crate::word_as(FACE_COORD_DESTRUCT)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + FIELD_F0),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_2),
            crate::word_as(EMPTY_MEMBER)
        )
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_0590,
        crate::scripts::operations::bs_simple_array_destruct_3(e, crate::word_as(base + FIELD_DC))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + FIELD_D4))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(base + FIELD_98))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(base + FIELD_90))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 007b1ca0
pub fn racesexmenu_invoke_base_value_603_b50(e: &mut Engine, this: Ptr) {
    const FIELD_D8: u32 = 0xd8;
    let base = this.addr();
    let player_base = e.mem.u32(base + FIELD_D8);
    let current = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_3b50,
        crate::forms::components::tesnpc_query_get_sex(e, crate::word_as(player_base))
    )
    .addr();
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_dfa0,
        crate::forms::entry_conditions::tes_actor_base_test_actor(
            e,
            crate::word_as(current),
            crate::word_as(player_base)
        )
    ))
    .u8()
        == 0
    {
        let player_base = e.mem.u32(base + FIELD_D8);
        let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(player_base))
        ))
        .u32();
        let race = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(
                e,
                crate::word_as(e.mem.u32(base + FIELD_D8))
            )
        );
        let mut candidate = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_3870,
            crate::forms::components::tesrace_get_stride(
                e,
                crate::word_as(race),
                crate::word_as(sex)
            )
        );
        let race = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(
                e,
                crate::word_as(e.mem.u32(base + FIELD_D8))
            )
        );
        let mut node = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(race))
        );
        while (candidate == 0) && (node != 0) {
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            if e.mem.u32(slot) == 0 {
                break;
            }
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            let item = e.mem.u32(slot);
            if engine_core::typed_call!(crate::forms::FAMILY, 0x005f_df40, crate::forms::methods::tes_hair_get_offset(e, crate::word_as(item)); registers item).u8() != 0 {
let player_base = e.mem.u32(base + FIELD_D8);
let mut take = false;
if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x005f_0cc0, crate::forms::actor_base::get_sex(e, crate::word_as(player_base)))).u32() == 0 {
let slot = engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0068_15c0, engine_core::typed::leaf::same_word(e, node));
let item = e.mem.u32(slot);
take = engine_core::typed_call!(crate::forms::FAMILY, 0x005f_df60, crate::forms::fields::test_bit_1_at_48(e, crate::word_as(item)); registers item).u8() != 0;
}
if !take {
let player_base = e.mem.u32(base + FIELD_D8);
if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x005f_0cc0, crate::forms::actor_base::get_sex(e, crate::word_as(player_base)))).u32() == 1 {
let slot = engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0068_15c0, engine_core::typed::leaf::same_word(e, node));
let item = e.mem.u32(slot);
take = engine_core::typed_call!(crate::forms::FAMILY, 0x005f_df80, crate::forms::fields::test_bit_2_at_48(e, crate::word_as(item)); registers item).u8() != 0;
}
}
if take {
let slot = engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0068_15c0, engine_core::typed::leaf::same_word(e, node));
candidate = e.mem.u32(slot);
}
}
            node = component_word_at_four(e, node);
        }
        let player_base = e.mem.u32(base + FIELD_D8);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_31e0,
            crate::forms::records::set_tesnpc_p_hair(
                e,
                crate::word_as(player_base),
                crate::word_as(candidate)
            )
        );
        engine_core::typed_call!(crate::interface::FAMILY, 0x007b_2b50, crate::interface::character_menus::recolor_hair(e, crate::word_as(this), crate::word_as(true)); inline);
    }
    let player_base = e.mem.u32(base + FIELD_D8);
    let current = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0060_2150,
        crate::ai::actor_frame::process_animation(e, crate::word_as(player_base))
    );
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_c5f0,
        crate::forms::entry_conditions::tes_actor_base_test_frame_bytes(
            e,
            crate::word_as(current),
            crate::word_as(player_base)
        )
    ))
    .u8()
        == 0
    {
        let race = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(
                e,
                crate::word_as(e.mem.u32(base + FIELD_D8))
            )
        );
        let value = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007b_1e50,
            crate::interface::methods::racesexmenu_get_offset(e, crate::word_as(race))
        );
        let player_base = e.mem.u32(base + FIELD_D8);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_3200,
            crate::forms::records::set_tesnpc_p_eye_color(
                e,
                crate::word_as(player_base),
                crate::word_as(value)
            )
        );
        engine_core::typed_call!(crate::interface::FAMILY, 0x007b_27c0, crate::interface::character_menus::update_eyes(e, crate::word_as(this)); inline);
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 0u32, true); words this, 0u32, true);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 1u32, true); words this, 1u32, true);
}

// Typed from 007c0000
pub fn sleep_wait_menu_set_time_text(e: &mut Engine, this: Ptr) {
    const CALENDAR: u32 = 0x011d_e7b8;
    const SIXTY_DOUBLE: u32 = 0x0101_2638;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const ONE: u32 = 0x0101_2070;
    const THIRTEEN_DOUBLE: u32 = 0x0103_5708;
    const TWELVE_DOUBLE: u32 = 0x0103_5710;
    const VALUE: i32 = 0xc;
    const STEP: i32 = 0xc;
    const SETTING: u32 = 0x011d_24fc;
    const SETTING_2: u32 = 0x011d_27f0;
    const FRAME_BYTES: u32 = 0x118;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 0x104;
    const TIME_FORMAT: u32 = 0x0107_6488;
    const FIELD_34: u32 = 0x34;
    let hour = crate::native::to_float(engine_core::typed_call!(crate::save::FAMILY, 0x0086_7da0, crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR)); registers CALENDAR).f64()).to_bits();
    let whole = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(
            e,
            f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(hour)))
        )
    ))
    .i32();
    let sixty = e.mem.f64(SIXTY_DOUBLE);
    let fraction = (crate::native::Main24::narrow(engine_core::x87::x87_m32(hour))
        - crate::native::Main24::narrow(f64::from(whole)))
    .wide();
    let minutes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(
            e,
            (crate::native::Main24::narrow(fraction) * crate::native::Main24::narrow(sixty)).wide()
        )
    ))
    .u32();
    let zero = e.mem.f64(ZERO_DOUBLE);
    let one = e.mem.f64(ONE);
    let thirteen = e.mem.f64(THIRTEEN_DOUBLE);
    let twelve = e.mem.f64(TWELVE_DOUBLE);
    let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(hour)));
    let mut shown = whole;
    if (value >= zero) && (value < one) {
        shown = VALUE;
    } else {
        if value >= thirteen {
            shown = shown.wrapping_sub(STEP);
        }
    }
    let setting = if value < twelve { SETTING } else { SETTING_2 };
    let suffix = component_setting_string(e, setting);
    e.with_stack(FRAME_BYTES, |e, frame| {
        let date = frame.addr();
        let buffer = date + FIELD_C;
        let string = engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_7970,
            crate::save::calendar::calendar_get_date_string(
                e,
                crate::word_as(CALENDAR),
                crate::word_as(date)
            )
        )
        .addr();
        let chars = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, string)
        );
        let text = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0086_7f10,
            crate::dispatch::misc_018::fn_00867f10(e, crate::word_as(CALENDAR))
        );
        e.call(
            0x0040_6d00,
            &args![
                buffer,
                ARGUMENT,
                TIME_FORMAT,
                text,
                chars,
                shown,
                minutes,
                suffix
            ],
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(date))
        );
        let tile = e.mem.u32(this.addr() + FIELD_34);
        component_set_text(e, tile, buffer);
    });
}

// Typed from 007c03a0
pub fn sleep_wait_menu_do_idle(e: &mut Engine, this: Ptr) {
    const CURRENT_VALUE_TRAIT: u32 = 0x011d_a918;
    const TILE_1: u32 = 0x2c;
    const PREV_QUANTITY: u32 = 0x48;
    const FIELD_38: u32 = 0x38;
    const ARGUMENT: u32 = 0xfaf;
    const ARGUMENT_2: u32 = 4;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const SETTING: u32 = 0x011d_3ae0;
    const SETTING_2: u32 = 0x011d_448c;
    const ONE: u32 = 0x0101_2070;
    const FRAME_BYTES: u32 = 0x110;
    const ARGUMENT_3: u32 = 0x104;
    const HOURS_FORMAT: u32 = 0x0107_29ac;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    let trait_id = e.mem.u32(CURRENT_VALUE_TRAIT);
    let tile = e.mem.u32(base + TILE_1);
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id)); registers tile, trait_id).f64();
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + PREV_QUANTITY),
    ))) == value
    {
        return;
    }
    let tile = e.mem.u32(base + FIELD_38);
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(ARGUMENT))
    ) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_6f30,
            crate::interface::interface_cpp_p2::interface_play_menu_sound(
                e,
                crate::word_as(ARGUMENT_2)
            )
        );
    }
    let trait_id = e.mem.u32(CURRENT_VALUE_TRAIT);
    let tile = e.mem.u32(base + TILE_1);
    let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id)); registers tile, trait_id).f64();
    e.mem.set_u32(
        base + PREV_QUANTITY,
        crate::native::to_float(value).to_bits(),
    );
    let zero = e.mem.f64(ZERO_DOUBLE);
    let setting = if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + PREV_QUANTITY),
    ))) > zero
    {
        SETTING
    } else {
        SETTING_2
    };
    let text = component_setting_string(e, setting);
    let one = e.mem.f64(ONE);
    let next = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(e.mem.u32(base + PREV_QUANTITY)),
        ))) + crate::native::Main24::narrow(one))
        .wide(),
    )
    .to_bits();
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(
            e,
            crate::word_as(engine_core::x87::x87_quiet_bits(next))
        )
    ))
    .u32();
    e.with_stack(FRAME_BYTES, |e, buffer| {
        e.call(
            0x0040_6d00,
            &args![buffer, ARGUMENT_3, HOURS_FORMAT, count, text],
        );
        let tile = e.mem.u32(base + FIELD_30);
        component_set_text(e, tile, buffer.addr());
    });
}

// Typed from 007c0810
pub fn slot_machine_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const LIMIT: i32 = 0xa;
    const TILES: u32 = 0xa0;
    const VALUE: u32 = 4;
    if (0..LIMIT).contains(&id) {
        e.mem.set_u32(
            (this.addr() + TILES) + (VALUE * u32::from_ne_bytes(id.to_ne_bytes())),
            tile,
        );
    }
}

// Typed from 007ca030
pub fn specialbookmenu_query_interface_test(e: &mut Engine, this: Ptr) -> i32 {
    const STATE: u32 = 0x48;
    const LIMIT: i32 = 9;
    const LIMIT_2: i32 = 8;
    const INDEX_STATE: u32 = 0x4c;
    const STEP: i32 = 4;
    let base = this.addr();
    let page = e.mem.i32(base + STATE);
    if !((1..LIMIT).contains(&page)) {
        return -1;
    }
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) && (e.mem.i32(base + STATE) == LIMIT_2)
    {
        e.mem.i32(base + INDEX_STATE).wrapping_add(STEP)
    } else {
        e.mem.i32(base + STATE).wrapping_add(STEP)
    }
}

// Typed from 007ca8e0
pub fn specialbookmenu_invoke(e: &mut Engine, item: u32) {
    const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
    const AVAILABLE_POINTS: u32 = 0x58;
    const VALUE: u32 = 0x1d0;
    const VALUE_2: u32 = 0x1cc;
    const FIELD_C: u32 = 0xc;
    let used = {
        let active_menu = e.mem.u32(SPECIAL_BOOK_MENU);
        e.inline_helper()
            .call(0x0079_4d80, &args![Ptr::<()>::new(active_menu)])
    }
    .u32();
    let offset = if (i32::from_ne_bytes(used.to_ne_bytes()))
        < (e.mem.i32(e.mem.u32(SPECIAL_BOOK_MENU) + AVAILABLE_POINTS))
    {
        VALUE
    } else {
        VALUE_2
    };
    let image = {
        let slot = e.mem.u32(SPECIAL_BOOK_MENU) + offset;
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, slot)
        )
    };
    let property = e.mem.u32(item + FIELD_C);
    component_show_texture_2(e, property, image);
}

// Typed from 007ca960
pub fn special_book_menu_decrease_actor_value(e: &mut Engine, item: u32) {
    const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
    const FIELD_24: u32 = 0x24;
    const SPECIAL_NUMBER_SOUND: u32 = 0x0107_47ac;
    const PLAYER: u32 = 0x011d_ea3c;
    if e.mem.u32(SPECIAL_BOOK_MENU) == 0 {
        return;
    }
    let index = e.mem.u32(item + FIELD_24);
    if index != u32::MAX {
        let value = component_player_value_3(e, index);
        if value > 1 {
            component_play_sound_held_2(e, SPECIAL_NUMBER_SOUND);
        }
        let changed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_7b70,
            crate::forms::methods::object_get_3(
                e,
                crate::word_as(value.wrapping_sub(1)),
                crate::word_as(1u32)
            )
        ))
        .u32();
        let player = e.mem.u32(PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_a7c0,
            crate::ai::player_character::player_character_set_actor_base_value(
                e,
                crate::word_as(player),
                crate::word_as(index),
                crate::word_as(changed)
            )
        );
    }
    let book_menu = Ptr::<()>::new(e.mem.u32(SPECIAL_BOOK_MENU));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007c_acd0, crate::interface::character_menus::special_book_menu_refresh_page(e, crate::word_as(book_menu)); inline);
}

// Typed from 007caa80
pub fn special_book_menu_increase_actor_value(e: &mut Engine, item: u32) {
    const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
    const FIELD_24: u32 = 0x24;
    const LIMIT: i32 = 0xa;
    const SPECIAL_NUMBER_SOUND: u32 = 0x0107_47ac;
    const AVAILABLE_POINTS: u32 = 0x58;
    const ARGUMENT: u32 = 0xa;
    const PLAYER: u32 = 0x011d_ea3c;
    if e.mem.u32(SPECIAL_BOOK_MENU) == 0 {
        return;
    }
    let index = e.mem.u32(item + FIELD_24);
    if index != u32::MAX {
        let value = component_player_value_3(e, index);
        if value < LIMIT {
            component_play_sound_held_2(e, SPECIAL_NUMBER_SOUND);
        }
        let used = {
            let active_menu = e.mem.u32(SPECIAL_BOOK_MENU);
            e.inline_helper()
                .call(0x0079_4d80, &args![Ptr::<()>::new(active_menu)])
        }
        .u32();
        if (i32::from_ne_bytes(used.to_ne_bytes()))
            < (e.mem.i32(e.mem.u32(SPECIAL_BOOK_MENU) + AVAILABLE_POINTS))
        {
            let changed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004a_8f20,
                crate::forms::methods::object_get_2(
                    e,
                    crate::word_as(value.wrapping_add(1)),
                    crate::word_as(ARGUMENT)
                )
            ))
            .u32();
            let player = e.mem.u32(PLAYER);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0093_a7c0,
                crate::ai::player_character::player_character_set_actor_base_value(
                    e,
                    crate::word_as(player),
                    crate::word_as(index),
                    crate::word_as(changed)
                )
            );
        }
    }
    let book_menu = Ptr::<()>::new(e.mem.u32(SPECIAL_BOOK_MENU));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007c_acd0, crate::interface::character_menus::special_book_menu_refresh_page(e, crate::word_as(book_menu)); words book_menu);
}

// Typed from 007cac30
pub fn specialbookmenu_invoke_special_book_menu(e: &mut Engine, _unused_1: u32) {
    const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
    const AVAILABLE_POINTS: u32 = 0x58;
    const ACTIVATE_NOTHING_SOUND: u32 = 0x0107_47e0;
    if e.mem.u32(SPECIAL_BOOK_MENU) != 0 {
        let used = {
            let active_menu = e.mem.u32(SPECIAL_BOOK_MENU);
            e.inline_helper()
                .call(0x0079_4d80, &args![Ptr::<()>::new(active_menu)])
        }
        .u32();
        if used == (e.mem.u32(e.mem.u32(SPECIAL_BOOK_MENU) + AVAILABLE_POINTS)) {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007c_6120,
                crate::interface::character_menus::special_book_menu_close(e)
            );
            return;
        }
    }
    component_play_sound_2(e, ACTIVATE_NOTHING_SOUND);
}

// Typed from 007cb4e0
pub fn start_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: Ptr) {
    const LIMIT: i32 = 0x17;
    const FIELD_28: u32 = 0x28;
    const VALUE: u32 = 4;
    if (0..LIMIT).contains(&id) {
        e.mem.set_u32(
            (this.addr() + FIELD_28) + (VALUE * u32::from_ne_bytes(id.to_ne_bytes())),
            tile.addr(),
        );
    }
}

// Typed from 007ce6b0
pub fn startmenu_destruct(e: &mut Engine) {
    const OPTIONS_ARRAY: u32 = 0x011d_ab88;
    const USER_OPTIONS_ARRAY: u32 = 0x011d_ab50;
    const SLOT: u32 = 0;
    const FIELD_1: u32 = 1;
    const SAVE_LOAD_ENTRIES: u32 = 0x011d_aae0;
    for array in [OPTIONS_ARRAY, USER_OPTIONS_ARRAY] {
        let mut index = 0u32;
        while index
            < (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, array)
            ))
        {
            let option = component_array_item(e, array, index);
            if option != 0 {
                e.vcall(option, SLOT, &args![1u32]);
            }
            index += FIELD_1;
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(array), 1u8); words array, 1u32);
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_8e20, crate::interface::operations::startmenu_update_array_buffer_release(e, crate::word_as(SAVE_LOAD_ENTRIES), 1u8); words SAVE_LOAD_ENTRIES, 1u32);
}

// Typed from 007cfdc0
pub fn start_menu_reset_to_defaults(e: &mut Engine, argument: u32, item: Ptr) {
    const TYPE_DESCRIPTOR_OPTION: u32 = 0x011a_0960;
    const TYPE_DESCRIPTOR_USER_OPTION: u32 = 0x011a_0980;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const START_MENU: u32 = 0x011d_aac0;
    const FIELD_2C: u32 = 0x2c;
    const ARGUMENT: u32 = 2;
    let user_option = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(item),
            0u32,
            crate::word_as(TYPE_DESCRIPTOR_OPTION),
            crate::word_as(TYPE_DESCRIPTOR_USER_OPTION),
            0u32
        )
    );
    if user_option == 0 {
        return;
    }
    let value = e.mem.u32(user_option + FIELD_14);
    let default = e.mem.u32(user_option + FIELD_18);
    if value == default {
        return;
    }
    e.mem.set_u32(user_option + FIELD_14, default);
    let menu = e.mem.u32(START_MENU);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_4ce0,
        crate::interface::framed::start_menu_display_option(
            e,
            crate::word_as(menu),
            crate::word_as(user_option),
            crate::word_as(argument)
        )
    );
    let change = e.mem.u32(user_option + FIELD_2C);
    if change != 0 {
        e.call(change, &args![user_option]);
        let menu = e.mem.u32(START_MENU);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(menu), crate::word_as(ARGUMENT), 1u8); words menu, ARGUMENT, 1u32);
    }
}

// Typed from 007d1840
pub fn startmenu_update_in_order(e: &mut Engine, option: Ptr) {
    component_color_option_callback(e, option, 1);
}

// Typed from 007d1900
pub fn startmenu_update_argument(e: &mut Engine, option: Ptr) {
    const ARGUMENT: u32 = 4;
    component_color_option_callback(e, option, ARGUMENT);
}

// Typed from 007d49a0
pub fn startmenu_invoke_option_list_set_enabled(
    e: &mut Engine,
    this: Ptr,
    dialog_mode: u32,
    x_value: u32,
    y_value: u32,
    spacing: u32,
    warning: bool,
) {
    const LIST_CONFIRM: u32 = 0xe4;
    const SLOT: u32 = 0x1c;
    const FADE_TARGET_VALUE: u32 = 0x0101_2054;
    const TILE_CONFIRM_CONTAINER: u32 = 7;
    const TRAIT_DEFAULT: u32 = 0x8000_0000;
    const TILES: u32 = 0x28;
    const VALUE: u32 = 4;
    const TRAIT_0FA1: u32 = 0xfa1;
    const TRAIT_0FA2: u32 = 0xfa2;
    const TRAIT_0FB1: u32 = 0xfb1;
    const TILE_CONFIRM_WARNING: u32 = 0x14;
    const TRAIT_0FA3: u32 = 0xfa3;
    const OPTIONS_ARRAY: u32 = 0x011d_ab88;
    const P_DISPLAY_TEXT: u32 = 4;
    const TRAIT_0FC4: u32 = 0xfc4;
    const FIELD_1: u32 = 1;
    let confirm = this.byte_add(LIST_CONFIRM);
    e.vcall(confirm.addr(), SLOT, &args![]);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_74f0, crate::interface::menu_lists::option_set_enabled(e, crate::word_as(confirm), crate::word_as(true)); words confirm, true);
    let fade_value = e.mem.f32(FADE_TARGET_VALUE);
    e.inline_helper().call(
        0x007d_61e0,
        &args![
            this,
            TILE_CONFIRM_CONTAINER,
            true,
            TRAIT_DEFAULT,
            fade_value
        ],
    );
    let container = Ptr::<()>::new(
        e.mem
            .u32((this.addr() + TILES) + VALUE * TILE_CONFIRM_CONTAINER),
    );
    let sibling = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0045_cd60,
        engine_core::typed::leaf::word_at_28(e, container)
    ));
    let sum = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_13d0, crate::dispatch::tile::absolute_x(e, crate::word_as(sibling)); registers sibling).f64();
    let container = Ptr::<()>::new(
        e.mem
            .u32((this.addr() + TILES) + VALUE * TILE_CONFIRM_CONTAINER),
    );
    component_set_float(
        e,
        container,
        TRAIT_0FA1,
        (x87_step(f64::from(i32::from_ne_bytes(x_value.to_ne_bytes()))) - sum).single(),
        true,
    );
    let container = Ptr::<()>::new(
        e.mem
            .u32((this.addr() + TILES) + VALUE * TILE_CONFIRM_CONTAINER),
    );
    let sibling = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0045_cd60,
        engine_core::typed::leaf::word_at_28(e, container)
    ));
    let sum = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1440, crate::dispatch::tile::absolute_y(e, crate::word_as(sibling)); registers sibling).f64();
    let container = Ptr::<()>::new(
        e.mem
            .u32((this.addr() + TILES) + VALUE * TILE_CONFIRM_CONTAINER),
    );
    component_set_float(
        e,
        container,
        TRAIT_0FA2,
        (x87_step(f64::from(i32::from_ne_bytes(y_value.to_ne_bytes()))) - sum).single(),
        true,
    );
    let container = Ptr::<()>::new(
        e.mem
            .u32((this.addr() + TILES) + VALUE * TILE_CONFIRM_CONTAINER),
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(container),
            crate::word_as(TRAIT_0FB1),
            crate::word_as(spacing)
        )
    );
    let warning_tile = Ptr::<()>::new(
        e.mem
            .u32((this.addr() + TILES) + VALUE * TILE_CONFIRM_WARNING),
    );
    component_set_int_3(e, warning_tile, TRAIT_0FA3, i32::from(warning));
    let mut index = 0u32;
    while index < component_array_count(e, OPTIONS_ARRAY) {
        let option = component_array_item(e, OPTIONS_ARRAY, index);
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007c_c5d0,
            crate::interface::methods::startmenu_option(
                e,
                crate::word_as(option),
                crate::word_as(dialog_mode)
            )
        ) {
            let data = component_array_item(e, OPTIONS_ARRAY, index);
            let item = engine_core::typed_call!(crate::interface::FAMILY,0x007d_6ff0,crate::interface::menu_lists::option_add_item(e,crate::word_as(confirm),crate::word_as(data),crate::word_as(0u32),crate::word_as(0u32),crate::word_as(0u32)); inline);
            let text_option = Ptr::<()>::new(component_array_item(e, OPTIONS_ARRAY, index));
            let text = e.mem.u32(text_option.byte_add(P_DISPLAY_TEXT).addr());
            super::framed::component_set_string(e, item, TRAIT_0FC4, text, true);
            let text_option = Ptr::<()>::new(component_array_item(e, OPTIONS_ARRAY, index));
            let text = e.mem.u32(text_option.byte_add(P_DISPLAY_TEXT).addr());
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_7e10,
                crate::interface::interface_cpp_p2::fn_00707e10(
                    e,
                    crate::word_as(item),
                    crate::word_as(text)
                )
            );
        }
        index += FIELD_1;
    }
}

// Typed from 007d6550
pub fn startmenu_update_system_utility_instance(e: &mut Engine, this: Ptr) {
    const FLAG_SHOWING_CREDITS: u32 = 0x0001_0000;
    const LIST_SAVE_LOAD: u32 = 0x174;
    const SLOT: u32 = 0x1c;
    const FLAG_IIS_PREFADE: u32 = 0x0008_0000;
    const START_MENU_INSTANCE: u32 = 0x011d_aac0;
    const FLAG_DLC_WAIT_MESSAGE: u32 = 0x400;
    const FLAG_BYTE_PENDING: u32 = 0x011d_aace;
    const FLAG_DLC_NEEDS_UPDATE: u32 = 0x80;
    const FLAG_OPTIONS_DIRTY: u32 = 2;
    const FLAG_DONT_FORCE_BACK: u32 = 0x0002_0000;
    const COMPARE_ZERO: u32 = 0x0101_2060;
    const TES_GLOBAL_POINTER: u32 = 0x011c_3f3c;
    const FLAG_BYTE_MAIN_LIST: u32 = 0x011d_aacd;
    const FADE_TARGET_VALUE: u32 = 0x0101_2054;
    const TRAIT_DEFAULT: u32 = 0x8000_0000;
    const LIST_MAIN: u32 = 0x84;
    if !component_get_flag(e, this, FLAG_SHOWING_CREDITS) {
        e.vcall(this.byte_add(LIST_SAVE_LOAD).addr(), SLOT, &args![]);
        if !component_get_flag(e, this, FLAG_IIS_PREFADE) {
            e.inline_helper().call(0x007d_6730, &args![this]);
        }
        if !component_get_flag(e, this, 1) {
            let utility = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00af_2640,
                crate::crt::platform::system_utility(e)
            )
            .addr();
            let content_source = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x007d_6720,
                crate::dispatch::forward::startmenu_forward_network_system_utility_instance(
                    e,
                    crate::word_as(Ptr::<()>::new(utility))
                )
            );
            let has_content = (engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0093_73f0,
                crate::ai::movement::byte_at_0(e, crate::word_as(content_source))
            ) != 0);
            let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
            if (has_content && (!menu.is_null()))
                && (!component_get_flag(e, menu, FLAG_DLC_WAIT_MESSAGE))
            {
                let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
                component_set_flag_2(e, menu, FLAG_DLC_WAIT_MESSAGE, true);
                e.mem.set_u8(FLAG_BYTE_PENDING, 1);
            }
            component_set_flag_2(e, this, FLAG_DLC_NEEDS_UPDATE, true);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007c_fd20,
                crate::interface::framed::start_menu_update_can_load_status(
                    e,
                    crate::word_as(this)
                )
            );
        }
        e.inline_helper().call(0x007d_3aa0, &args![this]);
        component_set_flag_2(e, this, FLAG_OPTIONS_DIRTY, false);
    }
    if component_get_flag(e, this, FLAG_DONT_FORCE_BACK) {
        component_set_flag_2(e, this, FLAG_DONT_FORCE_BACK, false);
        return;
    }
    let zero = e.mem.f64(COMPARE_ZERO);
    let global = e.mem.u32(TES_GLOBAL_POINTER);
    if (global == 0)
        || (engine_core::typed_call!(crate::multibound::FAMILY, 0x0052_6ac0, crate::multibound::bsmultiboundcapsule::fn_00526ac0(e,crate::word_as(global)); registers global).f64().partial_cmp(&zero)
            != Some(std::cmp::Ordering::Greater))
    {
        e.mem.set_u8(FLAG_BYTE_MAIN_LIST, 0);
        let fade_value = e.mem.f32(FADE_TARGET_VALUE);
        e.inline_helper().call(
            0x007d_61e0,
            &args![this, 0u32, true, TRAIT_DEFAULT, fade_value],
        );
        {
            let word_0 = this.byte_add(LIST_MAIN);
            engine_core::typed_call!(crate::interface::FAMILY, 0x007d_74f0, crate::interface::menu_lists::option_set_enabled(e, crate::word_as(word_0), crate::word_as(true)); words word_0, true)
        };
    }
    if component_get_flag(e, this, FLAG_SHOWING_CREDITS) {
        let global = e.mem.u32(TES_GLOBAL_POINTER);
        if (global == 0)
            || (engine_core::typed_call!(crate::multibound::FAMILY, 0x0052_6ac0, crate::multibound::bsmultiboundcapsule::fn_00526ac0(e,crate::word_as(global)); registers global).f64().partial_cmp(&zero)
                != Some(std::cmp::Ordering::Greater))
        {
            {
                let word_0 = this.byte_add(LIST_MAIN);
                engine_core::typed_call!(crate::interface::FAMILY, 0x007d_7b50, crate::interface::menu_lists::option_deselect_all(e, crate::word_as(word_0), crate::word_as(true)); words word_0, true)
            };
            component_set_flag_2(e, this, FLAG_SHOWING_CREDITS, false);
        }
    }
}

// Typed from 007d69f0
pub fn startmenu_read_global(e: &mut Engine) {
    const DATA_HANDLER_OBJECT: u32 = 0x011c_3f2c;
    const FLAGGED_FORM_OBJECT: u32 = 0x011d_df38;
    const PROCESS_LISTS_OBJECT: u32 = 0x011e_0e80;
    const IDLE_MANAGER_OBJECT: u32 = 0x011c_b6a0;
    const START_MENU_INSTANCE: u32 = 0x011d_aac0;
    const FLAG_DLC_CORRUPT_MESSAGE: u32 = 0x0100_0000;
    const LIST_DOWNLOADS: u32 = 0x144;
    const SLOT: u32 = 0x1c;
    const SETTING: u32 = 0x011d_3ad4;
    const FRAME_BYTES: u32 = 0x104;
    const ARGUMENT: u32 = 0x104;
    let utility = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00af_2640,
        crate::crt::platform::system_utility(e)
    )
    .addr();
    let dlc = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005d_fa10,
        crate::dispatch::forward::tesscriptfunctions_forward_dlc_system_utility_instance(
            e,
            crate::word_as(utility)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00af_2940,
        crate::dispatch::platform::scan_packages(e, crate::word_as(dlc), 0u32, crate::word_as(-1))
    );
    let utility = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00af_2640,
        crate::crt::platform::system_utility(e)
    )
    .addr();
    let dlc = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005d_fa10,
        crate::dispatch::forward::tesscriptfunctions_forward_dlc_system_utility_instance(
            e,
            crate::word_as(utility)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00af_2b10,
        crate::dispatch::platform::report_packages(e, crate::word_as(dlc), 0u32, 0u32)
    );
    let handler = e.mem.u32(DATA_HANDLER_OBJECT);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_fdf0,
        crate::forms::fields::tesdatahandler_return_zero(e, crate::word_as(handler))
    ) != 0
    {
        let form = Ptr::<()>::new(e.mem.u32(FLAGGED_FORM_OBJECT));
        let saved = engine_core::typed_call!(crate::interface::FAMILY, 0x007d_6bd0, crate::interface::methods::startmenu_test_form_fn_570_f40(e, crate::word_as(form), false); words form, false);
        let handler = e.mem.u32(DATA_HANDLER_OBJECT);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_3070,
            crate::forms::data_handler::fn_00463070(
                e,
                crate::word_as(handler),
                crate::word_as(1u32)
            )
        );
        let handler = e.mem.u32(DATA_HANDLER_OBJECT);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_5040,
            crate::forms::record_values::tesdatahandler_invoke_list_getter_6377_e0(
                e,
                crate::word_as(handler)
            )
        );
        let form = Ptr::<()>::new(e.mem.u32(FLAGGED_FORM_OBJECT));
        engine_core::typed_call!(crate::interface::FAMILY, 0x007d_6bd0, crate::interface::methods::startmenu_test_form_fn_570_f40(e, crate::word_as(form), crate::word_as(saved)); words form, saved);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_0d50,
            crate::ai::process_lists::publish_calendar(e, crate::word_as(PROCESS_LISTS_OBJECT))
        );
        let handler = e.mem.u32(DATA_HANDLER_OBJECT);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_14e0,
            crate::forms::record_values::initialize_npc_values(e, crate::word_as(handler))
        );
    }
    let idle_manager = e.mem.u32(IDLE_MANAGER_OBJECT);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_03c0,
        crate::forms::idle_manager::rebuild_root_filename_lists(e, crate::word_as(idle_manager))
    );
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
    let utility = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00af_2640,
        crate::crt::platform::system_utility(e)
    )
    .addr();
    let dlc = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005d_fa10,
        crate::dispatch::forward::tesscriptfunctions_forward_dlc_system_utility_instance(
            e,
            crate::word_as(utility)
        )
    );
    let content_list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x007d_6bb0,
        crate::scene::frame::member_at_14(e, crate::word_as(dlc))
    ))
    .ptr::<()>();
    if !(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, content_list)
    )) {
        let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
        component_set_flag_2(e, menu, FLAG_DLC_CORRUPT_MESSAGE, true);
    }
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
    let downloads = menu.byte_add(LIST_DOWNLOADS);
    e.vcall(downloads.addr(), SLOT, &args![]);
    let text = component_setting_string(e, SETTING);
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU_INSTANCE));
    engine_core::typed_call!(crate::interface::FAMILY, 0x0076_4430, crate::interface::inventory_dialog::list_box_int_add_item(e, crate::word_as(menu.byte_add(LIST_DOWNLOADS)), crate::word_as(-1), crate::word_as(text), crate::word_as(0u32), crate::word_as(0u32)); registers menu.byte_add(LIST_DOWNLOADS), -1, text, 0u32, 0u32);
    let mut node = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(dlc))
    )
    .addr();
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let name = e.mem.u32(slot);
        if name != 0 {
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
                engine_core::typed_call!(crate::interface::FAMILY, 0x0076_4430, crate::interface::inventory_dialog::list_box_int_add_item(e, crate::word_as(menu.byte_add(LIST_DOWNLOADS)), crate::word_as(0u32), crate::word_as(narrow), crate::word_as(0u32), crate::word_as(0u32)); registers menu.byte_add(LIST_DOWNLOADS), 0u32, narrow, 0u32, 0u32);
            });
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 007e5c80
pub fn surgery_menu_set_animation(e: &mut Engine, this: Ptr, animation: u32) {
    const FIELD_28: u32 = 0x28;
    const FIELD_EC: u32 = 0xec;
    const SURGERY_MENU_ME: u32 = 0x011d_ada4;
    const FIELD_E0: u32 = 0xe0;
    const CONTROLLER_TYPE: u32 = 0x011f_36ac;
    const FRAME_BYTES: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_28, animation);
    e.mem
        .set_u32(base + FIELD_EC, crate::native::to_float(0.0f64).to_bits());
    let me = e.mem.u32(SURGERY_MENU_ME);
    let frame = e.mem.u32(me + FIELD_E0);
    let controller = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_c570,
        crate::scene::passes::get_controller(
            e,
            crate::word_as(frame),
            crate::word_as(CONTROLLER_TYPE)
        )
    )
    .addr();
    if controller != 0 {
        let sequence = e.with_stack(FRAME_BYTES, |e, name| {
            component_animation_sequence(e, this, controller, name.addr())
        });
        if sequence != 0 {
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0048_fef0,
                crate::animation::anim_object::deactivate_all(
                    e,
                    crate::word_as(controller),
                    crate::word_as(crate::native::to_float(0.0f64).to_bits())
                )
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(controller), crate::word_as(sequence), 0u8, 1u8, crate::word_as(crate::native::to_float(1.0f64).to_bits()), crate::word_as(crate::native::to_float(0.0f64).to_bits()), 0u32); words controller, sequence, 0u32, 1u32, crate::native::to_float(1.0f64).to_bits(), crate::native::to_float(0.0f64).to_bits(), 0u32);
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0047_aa40, crate::game_update::cell_frame::manager_set_active(e, crate::word_as(controller), 1u8); words controller, 1u32);
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_54c0,
                crate::animation::anim_object::reset_last_scaled_time(e, crate::word_as(sequence))
            );
        }
    }
    let me = e.mem.u32(SURGERY_MENU_ME);
    let frame = e.mem.u32(me + FIELD_E0);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(frame)); registers frame);
}

// Typed from 007e6320
pub fn test_tile_get_menu_by_class(
    e: &mut Engine,
    prompt: u32,
    start_text: u32,
    text_check: u32,
) -> bool {
    const TEXT_EDIT_CLASS: u32 = 0x41b;
    const SLOT: u32 = 0;
    const MENU_FILE: u32 = 0x0107_7910;
    const SLOT_2: u32 = 0x34;
    const TYPE_TILE: u32 = 0x0119_f4cc;
    const TYPE_TILE_MENU: u32 = 0x0119_f49c;
    const TYPE_MENU: u32 = 0x0119_f34c;
    const TYPE_TEXT_EDIT_MENU: u32 = 0x0119_f704;
    const TEXT_EDIT_MENU: u32 = 0x011d_aec4;
    const TRAIT_STACKING_TYPE: u32 = 0xfa7;
    const KIND_ONE_DOUBLE: u32 = 0x0107_04f0;
    const KIND_TWO_DOUBLE: u32 = 0x0107_04e8;
    const TRAIT_DEPTH: u32 = 0xfad;
    const ARGUMENT: u32 = 0x30;
    const TRAIT_STRING: u32 = 0xfc4;
    const ARGUMENT_2: u32 = 0x28;
    const TRAIT_WRAP_WIDTH: u32 = 0xfba;
    const EDITOR: u32 = 0x34;
    const SETTING_BUTTON: u32 = 0x011d_38b8;
    const ARGUMENT_3: u32 = 0x2c;
    const P_TEXT_CHECK: u32 = 0x58;
    let existing = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(TEXT_EDIT_CLASS))
    );
    if existing != 0 {
        e.vcall(existing, SLOT, &args![1u32]);
    }
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let depth = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1530,
        crate::dispatch::tile_graph::get_maximum_depth(e)
    );
    let reader = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(interface))
    )
    .addr();
    let root = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(reader),
            crate::word_as(MENU_FILE)
        )
    )
    .addr();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
    )
    .addr();
    if menu != 0 {
        let class = e.vcall(menu, SLOT_2, &args![]).u32();
        if class
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_65a0,
                crate::interface::lifecycle::get_text_edit_class(e)
            )
        {
            let tile_menu = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(root),
                    crate::word_as(0i32),
                    crate::word_as(TYPE_TILE),
                    crate::word_as(TYPE_TILE_MENU),
                    crate::word_as(0i32)
                )
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_dc70,
                crate::dispatch::menu_archive::set_tile(
                    e,
                    crate::word_as(menu),
                    crate::word_as(tile_menu),
                    crate::word_as(0u32)
                );
                words menu, tile_menu, 0u32
            );
            let this = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(menu),
                    crate::word_as(0i32),
                    crate::word_as(TYPE_MENU),
                    crate::word_as(TYPE_TEXT_EDIT_MENU),
                    crate::word_as(0i32)
                )
            );
            e.mem.set_u32(TEXT_EDIT_MENU, this);
            let kind = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(root),
                    crate::word_as(TRAIT_STACKING_TYPE)
                )
            );
            let kind_matches = (f64::from(kind) == e.mem.f64(KIND_ONE_DOUBLE))
                || ({
                    let again = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_11b0,
                        crate::dispatch::tile::get_float(
                            e,
                            crate::word_as(root),
                            crate::word_as(TRAIT_STACKING_TYPE)
                        )
                    );
                    f64::from(again) == e.mem.f64(KIND_TWO_DOUBLE)
                });
            if kind_matches {
                let depth = component_through_x87(depth);
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(root), crate::word_as(TRAIT_DEPTH), crate::word_as(depth), crate::word_as(true)); words root, TRAIT_DEPTH, depth, true);
            }
            let this = Ptr::<()>::new(e.mem.u32(TEXT_EDIT_MENU));
            let prompt_tile = e.mem.u32(this.addr() + ARGUMENT);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(prompt_tile), crate::word_as(TRAIT_STRING), crate::word_as(prompt), crate::word_as(true)); words prompt_tile, TRAIT_STRING, prompt, true);
            let this = Ptr::<()>::new(e.mem.u32(TEXT_EDIT_MENU));
            let text_tile = e.mem.u32(this.addr() + ARGUMENT_2);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(text_tile), crate::word_as(TRAIT_STRING), crate::word_as(start_text), crate::word_as(true)); words text_tile, TRAIT_STRING, start_text, true);
            let limit = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(text_tile),
                    crate::word_as(TRAIT_WRAP_WIDTH)
                )
            );
            let limit = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, f64::from(limit))
            ))
            .i32();
            let editor = ((Ptr::<()>::new(e.mem.u32(TEXT_EDIT_MENU))).addr()) + EDITOR;
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_6aa0,
                crate::interface::control::interfacemanager_update_get_manager(
                    e,
                    crate::word_as(editor),
                    crate::word_as(limit)
                )
            );
            let text = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11f0,
                crate::dispatch::tile::get_string(
                    e,
                    crate::word_as(text_tile),
                    crate::word_as(TRAIT_STRING)
                )
            )
            .addr();
            let editor = ((Ptr::<()>::new(e.mem.u32(TEXT_EDIT_MENU))).addr()) + EDITOR;
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_6a70,
                crate::interface::lifecycle::interfacemanager_invoke_string_set(
                    e,
                    crate::word_as(editor),
                    crate::word_as(text)
                )
            );
            let editor = ((Ptr::<()>::new(e.mem.u32(TEXT_EDIT_MENU))).addr()) + EDITOR;
            engine_core::typed_call!(crate::interface::FAMILY, 0x0071_7010, crate::interface::methods::interfacemanager_update_string_length(e, crate::word_as(editor), 1u8); words editor, 1u32);
            let editor = ((Ptr::<()>::new(e.mem.u32(TEXT_EDIT_MENU))).addr()) + EDITOR;
            engine_core::typed_call!(crate::interface::FAMILY, 0x007e_6580, crate::interface::fields::write_u8_at_22(e, crate::word_as(Ptr::<()>::new(editor)), crate::word_as(1u8)); words Ptr::<()>::new(editor), 1u8);
            let button = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(SETTING_BUTTON))
            );
            let this = Ptr::<()>::new(e.mem.u32(TEXT_EDIT_MENU));
            let button_tile = e.mem.u32(this.addr() + ARGUMENT_3);
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(button_tile), crate::word_as(TRAIT_STRING), crate::word_as(button), crate::word_as(true)); words button_tile, TRAIT_STRING, button, true);
            let this = Ptr::<()>::new(e.mem.u32(TEXT_EDIT_MENU));
            e.mem
                .set_u32(this.byte_add(P_TEXT_CHECK).addr(), text_check);
            let this = Ptr::<()>::new(e.mem.u32(TEXT_EDIT_MENU));
            engine_core::typed_call!(crate::interface::FAMILY, 0x007e_6700, crate::interface::menu_navigation::invoke_editor_display_text(e, crate::word_as(this)); inline);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_dc20,
                crate::dispatch::menu_archive::prepare_visibility(
                    e,
                    crate::word_as(menu),
                    crate::word_as(0u32)
                );
                words menu, 0u32
            );
            return true;
        }
    }
    if (menu != 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, menu)
        )) != 0)
    {
        e.vcall(menu, SLOT, &args![1u32]);
    }
    false
}

// Typed from 007e6700
pub fn invoke_editor_display_text(e: &mut Engine, this: Ptr) {
    const EDITOR: u32 = 0x34;
    const ARGUMENT: u32 = 0x28;
    const TRAIT_STRING: u32 = 0xfc4;
    const P_TEXT_CHECK: u32 = 0x58;
    const ARGUMENT_2: u32 = 0x2c;
    const TRAIT_TARGET: u32 = 0xfaf;
    let editor = this.addr() + EDITOR;
    let shown = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_70a0,
        crate::interface::interface_manager::fn_007170a0(e, crate::word_as(editor))
    );
    let text_tile = e.mem.u32(this.addr() + ARGUMENT);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(text_tile), crate::word_as(TRAIT_STRING), crate::word_as(shown), crate::word_as(true)); words text_tile, TRAIT_STRING, shown, true);
    let text_check = e.mem.u32(this.byte_add(P_TEXT_CHECK).addr());
    if text_check != 0 {
        let text = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8b50,
            crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(editor))
        );
        let accepted = e.call(text_check, &args![text]).u8();
        let button = e.mem.u32(this.addr() + ARGUMENT_2);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(button),
                crate::word_as(TRAIT_TARGET),
                crate::word_as(i32::from(accepted))
            )
        );
    }
}

// Typed from 007e68b0
pub fn trait_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const LIMIT: i32 = 9;
    const TILES: u32 = 0x28;
    const VALUE: u32 = 4;
    if (0..LIMIT).contains(&id) {
        e.mem.set_u32(
            (this.addr() + TILES) + (VALUE * u32::from_ne_bytes(id.to_ne_bytes())),
            tile,
        );
    }
}

// Typed from 007e7670
pub fn traitmenu_invoke_perk_requirements_met(e: &mut Engine, tile: u32, perk: u32) {
    const PLAYER: u32 = 0x011d_ea3c;
    const AVAILABLE_VALUE: u32 = 0x0102_3cd8;
    const UNAVAILABLE_VALUE: u32 = 0x0101_e704;
    const USER_TRAIT: u32 = 0x011d_af70;
    let player = e.mem.u32(PLAYER);
    let available = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_5150,
        crate::interface::framed::levelupmenu_is_true_ov2(
            e,
            crate::word_as(perk),
            crate::word_as(player)
        )
    ) && ({
        let level = i32::from(i8::from_ne_bytes(
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_abf0,
                crate::pathing::los::flag_byte(e, crate::word_as(perk))
            )
            .to_ne_bytes(),
        ));
        let player = e.mem.u32(PLAYER);
        level
            <= i32::from(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0087_f9f0,
                    crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(player))
                ))
                .u16(),
            )
    });
    let source = if available {
        AVAILABLE_VALUE
    } else {
        UNAVAILABLE_VALUE
    };
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(source));
    let trait_id = e.mem.u32(USER_TRAIT);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(trait_id), crate::word_as(value), 1u8); words tile, trait_id, value, 1u32);
}

// Typed from 007e7ad0
pub fn trait_select_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const LIMIT: i32 = 0x12;
    const TILES: u32 = 0x28;
    const VALUE: u32 = 4;
    if (0..LIMIT).contains(&id) {
        e.mem.set_u32(
            (this.addr() + TILES) + (VALUE * u32::from_ne_bytes(id.to_ne_bytes())),
            tile,
        );
    }
}

// Typed from 007e7b60
pub fn trait_select_menu_create(e: &mut Engine) -> u32 {
    const SLOT: u32 = 0;
    const MENU_FILE_NAME: u32 = 0x0107_7b04;
    const TRAIT_SELECT_MENU_ME: u32 = 0x011d_b00c;
    const SLOT_2: u32 = 0x34;
    const CREATION_FAILED_TEXT: u32 = 0x0107_1d58;
    const FIELD_70: u32 = 0x70;
    const FIELD_74: u32 = 0x74;
    const FIELD_84: u32 = 0x84;
    const FRAME_BYTES: u32 = 0xc;
    const POPUP_SOUND: u32 = 0x0102_5cc4;
    const ARGUMENT: u32 = 0xfa7;
    const DEPTH_TRAIT_6006: u32 = 0x0107_04f0;
    const DEPTH_TRAIT_102: u32 = 0x0107_04e8;
    const ARGUMENT_2: u32 = 0xfad;
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007e_7d90,
        crate::interface::fields::traitselectmenu_return_constant(e)
    );
    let open = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(class))
    );
    if open != 0 {
        e.vcall(open, SLOT, &args![1u32]);
    }
    let file = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(manager))
    )
    .addr();
    let tile = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(file),
            crate::word_as(MENU_FILE_NAME)
        )
    )
    .addr();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
    )
    .addr();
    e.mem.set_u32(TRAIT_SELECT_MENU_ME, menu);
    if component_me(e) != 0 {
        let class = e.vcall(component_me(e), SLOT_2, &args![]).u32();
        if class
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_7d90,
                crate::interface::fields::traitselectmenu_return_constant(e)
            )
        {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_dc70,
                crate::dispatch::menu_archive::set_tile(
                    e,
                    crate::word_as(component_me(e)),
                    crate::word_as(tile),
                    crate::word_as(0u32)
                );
                words component_me(e), tile, 0u32
            );
            if !{
                let active_menu = component_me(e);
                e.inline_helper()
                    .call(0x007e_7da0, &args![Ptr::<()>::new(active_menu)])
            }
            .bool()
            {
                e.call(0x005b_5e40, &args![CREATION_FAILED_TEXT]);
                return 0;
            }
            let zero = crate::native::to_float(0.0f64).to_bits();
            e.mem.set_u32(component_me(e) + FIELD_70, zero);
            e.mem.set_u32(component_me(e) + FIELD_74, zero);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_8470,
                crate::interface::traitselectmenu::trait_select_menu_set_button_as_highlighted(
                    e,
                    crate::word_as(Ptr::<()>::new(component_me(e))),
                    crate::word_as(0i32),
                    crate::word_as(0u8)
                )
            );
            let now = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_7fe0,
                crate::game_update::readers::ticks(e)
            );
            e.mem.set_u32(component_me(e) + FIELD_84, now);
            e.with_stack(FRAME_BYTES, |e, handle| {
                component_play_sound_3(e, handle.addr(), POPUP_SOUND)
            });
            let depth = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(ARGUMENT)); registers tile, ARGUMENT).f64();
            let deep = (depth == e.mem.f64(DEPTH_TRAIT_6006))
                || ({
                    let depth = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(ARGUMENT)); registers tile, ARGUMENT).f64();
                    depth == e.mem.f64(DEPTH_TRAIT_102)
                });
            if deep {
                let maximum = f64::from(engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1530,
                    crate::dispatch::tile_graph::get_maximum_depth(e)
                ));
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(tile), crate::word_as(ARGUMENT_2), crate::word_as(crate::native::to_float(maximum).to_bits()), 1u8); words tile, ARGUMENT_2, crate::native::to_float(maximum).to_bits(), 1u32);
            }
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_dc20,
                crate::dispatch::menu_archive::prepare_visibility(
                    e,
                    crate::word_as(component_me(e)),
                    crate::word_as(0u32)
                );
                words component_me(e), 0u32
            );
            return tile;
        }
    }
    if ((component_me(e) != 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, component_me(e))
        )) != 0))
        && (component_me(e) != 0)
    {
        e.vcall(component_me(e), SLOT, &args![1u32]);
    }
    0
}

// Typed from 007e7e30
pub fn trait_select_menu_do_click(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const LIMIT: i32 = 0x12;
    const LIMIT_2: i32 = 0xc;
    const LIMIT_3: i32 = 0xe;
    let mut _tile = tile;
    if (_tile == 0) && ((0..LIMIT).contains(&id)) {
        _tile = component_tile_at(e, this, u32::from_ne_bytes(id.to_ne_bytes()));
    }
    if (0..=LIMIT_2).contains(&id) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007e_8860,
            crate::interface::operations::traitselectmenu_invoke_uncheck(
                e,
                crate::word_as(this),
                crate::word_as(id)
            )
        );
    } else {
        if id == LIMIT_3 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(1u32)
                )
            );
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_7de0,
                crate::interface::methods::trait_select_menu_close(e)
            );
        }
    }
}

// Typed from 007e81b0
pub fn trait_select_menu_do_gamepad(
    e: &mut Engine,
    this: Ptr,
    button: u32,
    _unused_2: u32,
) -> bool {
    const CASE: u32 = 8;
    const SELECTED: u32 = 0x78;
    const LIMIT: i32 = 0xc;
    const LIMIT_2: i32 = 0xe;
    const FIELD_60: u32 = 0x60;
    const SLOT: u32 = 0xc;
    const ARGUMENT: u32 = 0xe;
    const CASE_2: u32 = 9;
    let base = this.addr();
    match button.wrapping_sub(1) {
        0 => {
            e.inline_helper().call(0x007e_85c0, &args![this, 1u8]);
            true
        }
        1 => {
            e.inline_helper().call(0x007e_85c0, &args![this, 0u8]);
            true
        }
        CASE => {
            let selected = e.mem.i32(base + SELECTED);
            if (0..=LIMIT).contains(&selected) {
                engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007e_8860,
                    crate::interface::operations::traitselectmenu_invoke_uncheck(
                        e,
                        crate::word_as(this),
                        crate::word_as(selected)
                    )
                );
            } else {
                if selected == LIMIT_2 {
                    let tile = e.mem.u32(base + FIELD_60);
                    e.vcall(base, SLOT, &args![ARGUMENT, tile]);
                }
            }
            true
        }
        CASE_2 => true,
        _ => false,
    }
}

// Typed from 007e8280
pub fn traitselectmenu_set_limit(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    const LIMIT: i32 = 0x12;
    let mut _tile = tile;
    if (_tile == 0) && ((0..LIMIT).contains(&id)) {
        _tile = component_tile_at(e, this, u32::from_ne_bytes(id.to_ne_bytes()));
    }
}

// Typed from 007e8310
pub fn trait_select_menu_scroll_form(e: &mut Engine, this: Ptr, step: f32) {
    const FIELD_70: u32 = 0x70;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const TRAIT_SELECT_MENU_CLASS: u32 = 0x434;
    const ARGUMENT: u32 = 0x1004;
    const ARGUMENT_2: u32 = 0x1005;
    const ARGUMENT_3: u32 = 0x1006;
    const ARGUMENT_4: u32 = 0x1007;
    const ARGUMENT_5: u32 = 0x1008;
    const FIELD_64: u32 = 0x64;
    const ARGUMENT_6: u32 = 0xfa2;
    const ARGUMENT_7: u32 = 4;
    const FIELD_5C: u32 = 0x5c;
    const CURRENT_VALUE_NAME: u32 = 0x0107_02d8;
    const TEN_DOUBLE: u32 = 0x0102_0758;
    const SET_IN_CODE_NAME: u32 = 0x0107_0250;
    let base = this.addr();
    let scroll = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_70)),
        ))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(step.to_bits())))
        .wide(),
    )
    .to_bits();
    e.mem.set_u32(base + FIELD_70, scroll);
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + FIELD_70),
    ))) > e.mem.f64(ONE_DOUBLE)
    {
        e.mem
            .set_u32(base + FIELD_70, crate::native::to_float(1.0f64).to_bits());
    }
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + FIELD_70),
    ))) < e.mem.f64(ZERO_DOUBLE)
    {
        e.mem
            .set_u32(base + FIELD_70, crate::native::to_float(0.0f64).to_bits());
    }
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(TRAIT_SELECT_MENU_CLASS))
    );
    if menu == 0 {
        return;
    }
    let top = component_tile_float(e, menu, ARGUMENT);
    let _unused_1005 = component_tile_float(e, menu, ARGUMENT_2);
    let _unused_1006 = component_tile_float(e, menu, ARGUMENT_3);
    let _unused_1007 = component_tile_float(e, menu, ARGUMENT_4);
    let spacing = component_tile_float(e, menu, ARGUMENT_5);
    let list = e.mem.u32(base + FIELD_64);
    if list != 0 {
        let offset = (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_70)),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(spacing)))
        .wide();
        let place = crate::native::to_float(
            (crate::native::Main24::narrow(engine_core::x87::x87_m32(top))
                - crate::native::Main24::narrow(offset))
            .wide(),
        )
        .to_bits();
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(list), crate::word_as(ARGUMENT_6), crate::word_as(engine_core::x87::x87_quiet_bits(place)), 1u8); words list, ARGUMENT_6, engine_core::x87::x87_quiet_bits(place), 1u32);
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_6f30,
        crate::interface::interface_cpp_p2::interface_play_menu_sound(
            e,
            crate::word_as(ARGUMENT_7)
        )
    );
    if e.mem.u32(base + FIELD_5C) != 0 {
        let current = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(CURRENT_VALUE_NAME))
            )
            .to_ne_bytes(),
        );
        let value = crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_70)),
            ))) * crate::native::Main24::narrow(e.mem.f64(TEN_DOUBLE)))
            .wide(),
        )
        .to_bits();
        let bar = e.mem.u32(base + FIELD_5C);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_12d0, crate::dispatch::tile::set_float(e, crate::word_as(bar), crate::word_as(current), crate::word_as(engine_core::x87::x87_quiet_bits(value)), 0u8); words bar, current, engine_core::x87::x87_quiet_bits(value), 0u32);
        let set_in_code = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(SET_IN_CODE_NAME))
            )
            .to_ne_bytes(),
        );
        let bar = e.mem.u32(base + FIELD_5C);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1290,
            crate::dispatch::tile::poke(
                e,
                crate::word_as(bar),
                crate::word_as(set_in_code),
                crate::word_as(crate::native::to_float(1.0f64).to_bits())
            )
        );
    }
}

// Typed from 007ef8b0
pub fn vats_menu_do_still_down(e: &mut Engine, this: Ptr, id: u32, _unused_2: u32) {
    const CASE: u32 = 2;
    const VALUE: u32 = 0x10f;
    const CASE_2: u32 = 3;
    const VALUE_2: u32 = 0x110;
    const TIMER: u32 = 0x011f_6394;
    const FIELD_114: u32 = 0x114;
    let m = this.addr();
    let flag = match id {
        CASE => VALUE,
        CASE_2 => VALUE_2,
        _ => {
            return;
        }
    };
    if e.mem.u8(m + flag) == 0 {
        let time = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
        );
        e.mem.set_u32(m + FIELD_114, time);
        e.mem.set_u8(m + flag, 1);
    }
}

// Typed from 007f3c90
pub fn vats_menu_get_vats_target(e: &mut Engine, _this: Ptr, reference: u32) -> u32 {
    const LIST: u32 = 0x011d_b150;
    if reference == 0 {
        return 0;
    }
    let mut node = LIST;
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        if component_node_reference(e, node) == reference {
            return node;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    0
}

// Typed from 007f4bb0
pub fn vatsmenu_read_global(e: &mut Engine) -> bool {
    const ARGUMENT: u32 = 0x10f;
    component_select_held_long(e, ARGUMENT)
}

// Typed from 007f4c00
pub fn vatsmenu_read_global_2(e: &mut Engine) -> bool {
    const ARGUMENT: u32 = 0x110;
    component_select_held_long(e, ARGUMENT)
}

// Typed from 007f4f30
pub fn vatsmenu_update_point_subtract(e: &mut Engine, reference: u32) -> u8 {
    const FRAME_BYTES: u32 = 0xc;
    const SLOT: u32 = 0x1f4;
    const PLAYER: u32 = 0x011d_ea3c;
    const SETTING_VATS_MELEE_MAX_DISTANCE: u32 = 0x011c_f678;
    const SLOT_2: u32 = 0x224;
    const LIMIT: u32 = 0xb;
    const LIMIT_2: u32 = 0xc;
    const FRAME_BYTES_2: u32 = 4;
    const LIST: u32 = 0x011d_b124;
    let distance = e.with_stack(FRAME_BYTES, |e, local| {
let target_position = e.vcall(reference, SLOT, &args![]).u32();
let player = e.mem.u32(PLAYER);
let player_position = e.vcall(player, SLOT, &args![]).u32();
let difference = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(player_position), crate::word_as(local.addr()), crate::word_as(target_position))).addr();
crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(difference)); registers difference).f64())
});
    let player = e.mem.u32(PLAYER);
    if ((engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008a_1710,
        crate::ai::actor_update::current_weapon(e, crate::word_as(player))
    ) != 0)
        && ({
            let player = e.mem.u32(PLAYER);
            let weapon = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_1710,
                crate::ai::actor_update::current_weapon(e, crate::word_as(player))
            );
            engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0064_50c0,
                crate::game_update::readers::is_melee(e, crate::word_as(weapon))
            )
        }))
        && ((f64::from(component_setting_float(e, SETTING_VATS_MELEE_MAX_DISTANCE)))
            < f64::from(distance))
    {
        return 0;
    }
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_2370,
        crate::cell_refs::fields::tes_test_bit_24_at_8(e, crate::word_as(reference))
    ) {
        return 0;
    }
    if !e.vcall(reference, SLOT_2, &args![]).bool() {
        return 0;
    }
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_6c90,
        crate::scene::frame::word_at_f8(e, crate::word_as(reference))
    ) != 0
    {
        let object = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_6c90,
            crate::scene::frame::word_at_f8(e, crate::word_as(reference))
        );
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(object))
        ))
        .u32()
            == LIMIT
        {
            return 0;
        }
        let object = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_6c90,
            crate::scene::frame::word_at_f8(e, crate::word_as(reference))
        );
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(object))
        ))
        .u32()
            == LIMIT_2
        {
            return 0;
        }
    }
    if engine_core::typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(reference))
    ) != e.mem.u32(PLAYER)
    {
        e.with_stack(FRAME_BYTES_2, |e, argument| {
            e.mem.set_u32(argument.addr(), reference);
            crate::forms::unplaced_a_005::prepend(e, LIST, argument.addr());
        });
    }
    0
}

// Typed from 007f7fb0
pub fn fopipboymanager_initialize_tint_color(e: &mut Engine, this: Ptr, color: u32) {
    const TINT_COLOR: u32 = 0xc0;
    component_copy_color(e, this, TINT_COLOR, color);
}

// Typed from 007f7fe0
pub fn fopipboymanager_initialize_background_color(e: &mut Engine, this: Ptr, color: u32) {
    const BACKGROUND_COLOR: u32 = 0xa8;
    component_copy_color(e, this, BACKGROUND_COLOR, color);
}

// Typed from 007f8170
pub fn fo_pipboy_manager_on_menu_close(e: &mut Engine, this: Ptr) {
    const PLAYER: u32 = 0x011d_ea3c;
    const MASK: u32 = 0xff;
    const ARGUMENT: u32 = 7;
    const MASK_2: u32 = 0xffff;
    const SLOT: u32 = 0x214;
    const SOUND_HANDLE_SIZE: u32 = 0xc;
    const SOUND_ACCESS_DOWN: u32 = 0x0107_8110;
    const ARGUMENT_2: u32 = 0x121;
    const HUM_SOUND: u32 = 0x154;
    const PIPBOY_OPEN: u32 = 0x011d_b378;
    let player = e.mem.u32(PLAYER);
    let refractive = engine_core::typed_call!(crate::ai::FAMILY, 0x008c_51c0, crate::ai::actor_magic::is_refractive(e, crate::word_as(player)); registers player).u32() & MASK;
    engine_core::typed_call!(crate::interface::FAMILY, 0x007f_a8d0, crate::interface::operations::fo_rendered_menu_invoke_set_app_culled(e, crate::word_as(this), crate::word_as(refractive)); words this, refractive);
    let player = e.mem.u32(PLAYER);
    let animation = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 1u8); words player, 1u32);
    if animation != 0 {
        if (engine_core::typed_call!(crate::animation::FAMILY, 0x0049_85f0, crate::animation::special::special_idle_done_playing(e, crate::word_as(animation)); registers animation).u32() & MASK) == 0 {
engine_core::typed_call!(crate::animation::FAMILY, 0x0049_6080, crate::animation::anim_object::clear_group(e, crate::word_as(animation), crate::word_as(ARGUMENT), crate::word_as(0.0f32.to_bits())));
}
        let player = e.mem.u32(PLAYER);
        let group = engine_core::typed_call!(crate::ai::FAMILY, 0x0089_7910, crate::ai::actor_p3::actor_get_anim_group(e, crate::word_as(player), 0u32, 0u32, 0u8, engine_core::Ptr::new(0)); registers player, 0u32, 0u32, 0u32, 0u32).u32() & MASK_2;
        engine_core::typed_call!(crate::animation::FAMILY, 0x0049_4740, crate::animation::anim_object::play_group(e, crate::word_as(animation), crate::word_as(group), crate::word_as(1u32), crate::word_as(u32::MAX), crate::word_as(u32::MAX)); words animation, group, 1u32, u32::MAX, u32::MAX);
        let player = e.mem.u32(PLAYER);
        let group = engine_core::typed_call!(crate::ai::FAMILY, 0x0089_7910, crate::ai::actor_p3::actor_get_anim_group(e, crate::word_as(player), 0u32, 0u32, 0u8, engine_core::Ptr::new(0)); registers player, 0u32, 0u32, 0u32, 0u32).u32() & MASK_2;
        let player = e.mem.u32(PLAYER);
        let third = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), 0u8); words player, 0u32);
        engine_core::typed_call!(crate::animation::FAMILY, 0x0049_4740, crate::animation::anim_object::play_group(e, crate::word_as(third), crate::word_as(group), crate::word_as(1u32), crate::word_as(u32::MAX), crate::word_as(u32::MAX)); words third, group, 1u32, u32::MAX, u32::MAX);
        let player = e.mem.u32(PLAYER);
        if e.vcall(player, SLOT, &args![]).u32() != 0 {
            engine_core::typed_call!(crate::animation::FAMILY, 0x0049_4740, crate::animation::anim_object::play_group(e, crate::word_as(animation), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(u32::MAX), crate::word_as(0u32)); words animation, 0u32, 1u32, u32::MAX, 0u32);
        }
    }
    if (engine_core::typed_call!(crate::ai::FAMILY, 0x0097_4d90, crate::ai::movement::byte_at_28(e, crate::word_as(this)); registers this).u32() & MASK) == 0 {
return;
}
    e.with_stack(SOUND_HANDLE_SIZE, |e, temporary| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let found = engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_7550,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                e,
                crate::word_as(audio),
                crate::word_as(temporary),
                crate::word_as(SOUND_ACCESS_DOWN),
                crate::word_as(ARGUMENT_2)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(found), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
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
    e.inline_helper().call(0x007f_a010, &args![this, 0u32]);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2dd0,
        crate::interface::interface_cpp::interface_restore_menu_elements(e)
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_b0b0,
        crate::interface::operations::forenderedmenu_clear(e, crate::word_as(this))
    );
    e.mem.set_u8(PIPBOY_OPEN, 0u8);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_8160,
        crate::interface::methods::fopipboymanager_set_open_state(e, 1u32)
    );
}

// Typed from 007f8a80
pub fn fopipboymanager_invoke_value(e: &mut Engine, _this: Ptr) {
    const SETTING: u32 = 0x011d_b4b4;
    const SETTING_2: u32 = 0x011d_b3fc;
    const SETTING_3: u32 = 0x011d_b4ec;
    const SETTING_4: u32 = 0x011d_b4e0;
    const SETTING_5: u32 = 0x011d_b3b0;
    const SETTING_6: u32 = 0x011d_b3bc;
    const SETTING_7: u32 = 0x011d_b414;
    const BURST_FLOAT: u32 = 0x0101_6248;
    const SETTING_8: u32 = 0x011d_b43c;
    const SETTING_9: u32 = 0x011d_b480;
    let value = crate::native::to_float(engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_5420, crate::scripts::lifecycle::tesscriptfunctions_query_random_object(e); registers ).f64()).to_bits();
    let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(value)));
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING))
    );
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(address),
    ))) > value
    {
        let second = component_setting_float_bits(e, SETTING_2);
        let first = component_setting_float_bits(e, SETTING_3);
        let menu = component_rendered_menu(e);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007f_b250,
            crate::interface::control::forenderedmenu_update_b_vert_hold_active(
                e,
                crate::word_as(menu),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    }
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING))
    );
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(address),
    ))) <= value
    {
        let start = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING))
        );
        let length = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_4))
        );
        let end =
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(e.mem.u32(start)),
            ))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(length))))
            .wide();
        if value < end {
            let third = component_setting_float_bits(e, SETTING_5);
            let second = component_setting_float_bits(e, SETTING_6);
            let first = component_setting_float_bits(e, SETTING_7);
            let menu = component_rendered_menu(e);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007f_b2b0,
                crate::interface::control::forenderedmenu_update_b_shudder_active(
                    e,
                    crate::word_as(menu),
                    crate::word_as(first),
                    crate::word_as(second),
                    crate::word_as(third)
                )
            );
        }
    }
    let last = engine_core::x87::x87_quiet_bits(e.mem.u32(BURST_FLOAT));
    let second = component_setting_float_bits(e, SETTING_8);
    let first = component_setting_float_bits(e, SETTING_9);
    let menu = component_rendered_menu(e);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_b150,
        crate::interface::streams::fo_rendered_menu_trigger_burst(
            e,
            crate::word_as(menu),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(last)
        )
    );
}

// Typed from 007fb3a0
pub fn forenderedmenu_update_float_function(e: &mut Engine, this: Ptr, time: f32) {
    const FIELD_78: u32 = 0x78;
    const FIELD_7C: u32 = 0x7c;
    const B_SHUDDER_ACTIVE: u32 = 0x74;
    const FIELD_84: u32 = 0x84;
    const FIELD_80: u32 = 0x80;
    const FIELD_88: u32 = 0x88;
    let base = this.addr();
    let elapsed = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(time.to_bits()),
        ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(
            e.mem.u32(base + FIELD_78),
        )))
        .wide(),
    )
    .to_bits();
    let duration = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + FIELD_7C),
    )));
    if duration < f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(elapsed))) {
        e.mem.set_u8(this.byte_add(B_SHUDDER_ACTIVE).addr(), 0);
        return;
    }
    let left = crate::native::to_float(
        (crate::native::Main24::narrow(1.0f64)
            - crate::native::Main24::narrow(
                (crate::native::Main24::narrow(f64::from(f32::from_bits(
                    engine_core::x87::x87_quiet_bits(elapsed),
                ))) / crate::native::Main24::narrow(engine_core::x87::x87_m32(
                    e.mem.u32(base + FIELD_7C),
                )))
                .wide(),
            ))
        .wide(),
    )
    .to_bits();
    let phase = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(elapsed),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(
            e.mem.u32(base + FIELD_84),
        )))
        .wide(),
    )
    .to_bits();
    let wave = e
        .call(0x004e_44d0, &args![engine_core::x87::x87_quiet_bits(phase)])
        .f64();
    let value = (crate::native::Main24::narrow(wave)
        * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(base + FIELD_80))))
    .wide();
    e.mem.set_u32(
        base + FIELD_88,
        crate::native::to_float(
            (crate::native::Main24::narrow(value)
                * crate::native::Main24::narrow(engine_core::x87::x87_m32(left)))
            .wide(),
        )
        .to_bits(),
    );
}

// Typed from 007fb420
pub fn forenderedmenu_initialize_offset(e: &mut Engine, this: Ptr, time: f32) {
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const B_BURST_ACTIVE: u32 = 0x4d;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_58: u32 = 0x58;
    let base = this.addr();
    let elapsed = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(time.to_bits()),
        ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(
            e.mem.u32(base + FIELD_50),
        )))
        .wide(),
    )
    .to_bits();
    let duration = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + FIELD_54),
    )));
    if duration < f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(elapsed))) {
        e.mem.set_u8(this.byte_add(B_BURST_ACTIVE).addr(), 0);
        return;
    }
    let left = crate::native::to_float(
        (crate::native::Main24::narrow(1.0f64)
            - crate::native::Main24::narrow(
                (crate::native::Main24::narrow(f64::from(f32::from_bits(
                    engine_core::x87::x87_quiet_bits(elapsed),
                ))) / crate::native::Main24::narrow(engine_core::x87::x87_m32(
                    e.mem.u32(base + FIELD_54),
                )))
                .wide(),
            ))
        .wide(),
    )
    .to_bits();
    e.mem.set_u32(
        base + FIELD_5C,
        crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_58)),
            ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(left)))
            .wide(),
        )
        .to_bits(),
    );
}

// Typed from 007fb480
pub fn forenderedmenu_update_wrap(e: &mut Engine, this: Ptr, time: f32) {
    const FIELD_64: u32 = 0x64;
    const FIELD_68: u32 = 0x68;
    const B_VERT_HOLD_ACTIVE: u32 = 0x60;
    const SHUDDER_DURATION: u32 = 0x0101_b2d0;
    const SHUDDER_VALUE: u32 = 0x0101_81bc;
    const FIELD_70: u32 = 0x70;
    const FIELD_6C: u32 = 0x6c;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    let base = this.addr();
    let elapsed = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(time.to_bits()),
        ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(
            e.mem.u32(base + FIELD_64),
        )))
        .wide(),
    )
    .to_bits();
    let duration = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + FIELD_68),
    )));
    if duration < f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(elapsed))) {
        e.mem.set_u8(this.byte_add(B_VERT_HOLD_ACTIVE).addr(), 0);
        let length = f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(SHUDDER_DURATION),
        ));
        let value = f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(SHUDDER_VALUE)));
        e.inline_helper()
            .call(0x007f_b2b0, &args![this, length, value, value]);
        return;
    }
    e.mem.set_u32(
        base + FIELD_70,
        crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(elapsed),
            ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(
                e.mem.u32(base + FIELD_6C),
            )))
            .wide(),
        )
        .to_bits(),
    );
    let position = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + FIELD_70),
    )));
    let wraps = (position >= e.mem.f64(ONE_DOUBLE)) || (position < e.mem.f64(ZERO_DOUBLE));
    if wraps {
        let whole = e
            .call(
                0x0040_4040,
                &args![engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_70))],
            )
            .f64();
        e.mem.set_u32(
            base + FIELD_70,
            crate::native::to_float(
                (crate::native::Main24::narrow(engine_core::x87::x87_m32(
                    e.mem.u32(base + FIELD_70),
                )) - crate::native::Main24::narrow(whole))
                .wide(),
            )
            .to_bits(),
        );
    }
}

// Typed from 007fb790
pub fn forenderedmenu_test_set_app_culled(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    u: u32,
    v: u32,
) -> bool {
    const FIELD_14: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 0x90;
    const ARGUMENT: u32 = 0x58;
    const ARGUMENT_2: u32 = 0x64;
    const ARGUMENT_3: u32 = 0x4c;
    const ARGUMENT_4: u32 = 8;
    const ARGUMENT_5: u32 = 0x40c;
    const PICK_U_SCALE: u32 = 0x0107_84e0;
    const PICK_U_OFFSET: u32 = 0x0107_84d8;
    const PICK_V_SCALE: u32 = 0x0107_4b98;
    const PICK_V_OFFSET: u32 = 0x0107_84d0;
    const SLOT: u32 = 0xd4;
    const ASPECT: u32 = 0x0107_8128;
    let base = this.addr();
    let root = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_14)
    );
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(root), 0u8); words root, 0u32);
    let interface = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_4)
    )) == 0
    {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
let origin = component_local(frame, ARGUMENT);
let direction = component_local(frame, ARGUMENT_2);
let pick = component_local(frame, ARGUMENT_3);
let mut found = false;
engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0068_15c0, engine_core::typed::leaf::same_word(e, origin));
engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0068_15c0, engine_core::typed::leaf::same_word(e, direction));
engine_core::typed_call!(
    crate::collision::FAMILY,
    0x00e9_8f20,
    crate::collision::pick_results::pick_construct(e, crate::word_as(pick), 0u32, ARGUMENT_4)
);
let camera = if engine_core::typed_call!(crate::ai::FAMILY, 0x008b_6200, crate::ai::actor_limbs::part_path(e, crate::word_as(this))) != 0 { engine_core::typed_call!(crate::ai::FAMILY, 0x008b_6200, crate::ai::actor_limbs::part_path(e, crate::word_as(this))) } else { let object = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_c670, crate::game_update::readers::world_root(e)); engine_core::typed_call!(crate::multibound::FAMILY, 0x0066_29f0, crate::multibound::getters::multibound_of(e, crate::word_as(object))) };
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8b30, crate::cell_refs::tes_p2::fn_00458b30(e, crate::word_as(pick), 1u8); words pick, 1u32);
let geometry = engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, base + FIELD_4));
engine_core::typed_call!(crate::interface::FAMILY, 0x0070_5fc0, crate::interface::interface_ranges::fn_00705fc0(e, crate::word_as(pick), crate::word_as(geometry)));
engine_core::typed_call!(crate::ai::FAMILY, 0x006e_cd40, crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, crate::word_as(pick), 0u32));
engine_core::typed_call!(crate::interface::FAMILY, 0x0079_2780, crate::interface::fields::lovetestermenu_write_u8_at_30(e, crate::word_as(pick), 1u8); words pick, 1u32);
let first = engine_core::typed_call!(crate::interface::FAMILY, 0x0079_2760, crate::interface::control::lovetestermenu_run(e, crate::word_as(interface)));
let first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, first))).u32();
let second = engine_core::typed_call!(crate::ai::FAMILY, 0x009a_9350, crate::ai::combat_utilities::sectors::float_at_38(e, crate::word_as(interface)); registers interface).f64();
let second = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, second))).u32();
{ let arg0 = camera; let arg1 = second; let arg2 = first; let arg3 = origin; let arg4 = direction; let arg5 = 0u32; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_1080, crate::nimain::camera::window_point_to_ray(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3), crate::word_as(arg4), crate::word_as(arg5)); registers arg0, arg1, arg2, arg3, arg4, arg5) };
if engine_core::typed_call!(
    crate::collision::FAMILY,
    0x00e9_8e20,
    crate::collision::pick_results::pick_objects(
        e,
        crate::word_as(pick),
        crate::word_as(origin),
        crate::word_as(direction),
        false,
    );
    words pick, origin, direction, 0u32
) {
let results = engine_core::typed_call!(crate::scripts::FAMILY, 0x0050_0940, crate::scripts::run::plus_18(e, crate::word_as(pick)));
let record = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0096_8670, crate::dispatch::refs::array_item(e, crate::word_as(results), 0u32));
if record != 0 {
let object = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8b50, crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(record)));
let geometry = engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, base + FIELD_4));
if object == geometry {
let coordinates = engine_core::typed_call!(crate::scene::FAMILY, 0x0089_1170, crate::scene::frame::member_at_20(e, crate::word_as(record)));
let mut texture_u = e.mem.u32(coordinates);
let mut texture_v = e.mem.u32(coordinates + FIELD_4);
if (engine_core::typed_call!(crate::interface::FAMILY, 0x0070_2680, crate::interface::interface_cpp::interface_is_menu_id_visible(e, crate::word_as(ARGUMENT_5), 0u32)) != 0) {
let value = (crate::native::Main24::narrow(f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(texture_u)))) * crate::native::Main24::narrow(e.mem.f64(PICK_U_SCALE))).wide();
texture_u = crate::native::to_float(value).to_bits();
let value = (crate::native::Main24::narrow(f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(texture_u)))) + crate::native::Main24::narrow(e.mem.f64(PICK_U_OFFSET))).wide();
texture_u = crate::native::to_float(value).to_bits();
let value = (crate::native::Main24::narrow(f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(texture_v)))) * crate::native::Main24::narrow(e.mem.f64(PICK_V_SCALE))).wide();
texture_v = crate::native::to_float(value).to_bits();
let value = (crate::native::Main24::narrow(f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(texture_v)))) + crate::native::Main24::narrow(e.mem.f64(PICK_V_OFFSET))).wide();
texture_v = crate::native::to_float(value).to_bits();
}
let renderer = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c4b0, crate::cell_refs::fields::model_loader_renderer(e));
let target = e.vcall(renderer, SLOT, &args![]).u32();
let size = engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0084_e3a0, engine_core::typed::leaf::word_at_c(e, target));
let height = crate::native::to_float(f64::from(size)).to_bits();
let width = crate::native::to_float((crate::native::Main24::narrow(f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(height)))) * crate::native::Main24::narrow(e.mem.f64(ASPECT))).wide()).to_bits();
e.mem.set_u32(u, crate::native::to_float((crate::native::Main24::narrow(f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(texture_u)))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(width))).wide()).to_bits());
e.mem.set_u32(v, crate::native::to_float((crate::native::Main24::narrow(f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(texture_v)))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(height))).wide()).to_bits());
found = true;
}
}
}
engine_core::typed_call!(
    crate::collision::FAMILY,
    0x00e9_8fa0,
    crate::collision::pick_results::pick_destruct(e, crate::word_as(pick))
);
found
})
}

// Typed from 007fdf40
pub fn forenderedmenuracesex_update_set_culled(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0x44;
    const GLOBAL: u32 = 0x011a_d884;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_100: u32 = 0x100;
    const FIELD_108: u32 = 0x108;
    const SLOT: u32 = 0xe8;
    const FIELD_FC: u32 = 0xfc;
    const ARGUMENT: u32 = 3;
    const FIELD_10C: u32 = 0x10c;
    const SLOT_2: u32 = 0xdc;
    const FIELD_28: u32 = 0x28;
    const BIP01_NAME: u32 = 0x0101_e460;
    const SLOT_3: u32 = 0x9c;
    const FIELD_140: u32 = 0x140;
    const FIELD_11C: u32 = 0x11c;
    const FIELD_110: u32 = 0x110;
    const FIELD_14C: u32 = 0x14c;
    const FIELD_104: u32 = 0x104;
    const FIELD_F8: u32 = 0xf8;
    let me = this.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
e.mem.set_u8(GLOBAL, 1);
if !(engine_core::typed_call!(crate::ai::FAMILY, 0x0097_4d90, crate::ai::movement::byte_at_28(e, crate::word_as(me))) != 0) {
return;
}
if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0068_38b0, crate::dispatch::scene::collision_word(e, crate::word_as(me))) != 0 {
let object = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0068_38b0, crate::dispatch::scene::collision_word(e, crate::word_as(me)));
engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(object), 1u8); words object, 1u32);
let point = component_zero_point(e, frame.addr() + FIELD_2C);
let object = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0068_38b0, crate::dispatch::scene::collision_word(e, crate::word_as(me)));
engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(object), crate::word_as(point)));
}
let parent = { let slot = me + FIELD_100; engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, slot)) };
let lights = { let slot = me + FIELD_108; engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, slot)) };
e.vcall(parent, SLOT, &args![lights]);
let parent = { let slot = me + FIELD_100; engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, slot)) };
let player = { let slot = me + FIELD_FC; engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, slot)) };
e.vcall(parent, SLOT, &args![player]);
let graph = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, crate::word_as(ARGUMENT)));
let parent = { let slot = me + FIELD_100; engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, slot)) };
e.vcall(graph, SLOT, &args![parent]);
component_assign_pointer(e, me + FIELD_100, 0);
let graph = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 1u32));
let cell_node = engine_core::typed_call!(crate::scene::FAMILY, 0x0055_85e0, crate::scene::frame::held_at_8(e, crate::word_as(me)));
e.vcall(graph, SLOT, &args![cell_node]);
let original_parent = { let slot = me + FIELD_10C; engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, slot)) };
let player = { let slot = me + FIELD_FC; engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, slot)) };
e.vcall(original_parent, SLOT_2, &args![player, 1u32]);
let player = { let slot = me + FIELD_FC; engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, slot)) };
let fixed = frame.addr() + FIELD_28;
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_8170, crate::cell_refs::methods::fixed_string_construct(e, crate::word_as(fixed), crate::word_as(BIP01_NAME)));
let bone = e.vcall(player, SLOT_3, &args![fixed]).u32();
engine_core::typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(bone), crate::word_as(me + FIELD_140)));
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed)));
let player = { let slot = me + FIELD_FC; engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, slot)) };
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(player), crate::word_as(me + FIELD_11C)));
let player = { let slot = me + FIELD_FC; engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, slot)) };
engine_core::typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(player), crate::word_as(me + FIELD_110)));
let culled = e.mem.u8(me + FIELD_14C);
let player = { let slot = me + FIELD_FC; engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, slot)) };
engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(player), crate::word_as(u32::from(culled))); words player, u32::from(culled));
component_assign_pointer(e, me + FIELD_FC, 0);
component_assign_pointer(e, me + FIELD_104, 0);
component_assign_pointer(e, me + FIELD_F8, 0);
let graph = engine_core::typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 1u32));
engine_core::typed_call!(crate::scene_node::FAMILY, 0x00b5_d180, crate::scene_node::lists::queue_all_removals(e, crate::word_as(graph)));
engine_core::typed_call!(crate::interface::FAMILY, 0x007f_b0b0, crate::interface::operations::forenderedmenu_clear(e, crate::word_as(me)));
e.inline_helper().call(0x007f_e950, &args![this, u32::MAX]);
component_assign_pointer(e, me + FIELD_108, 0);
});
}

// Typed from 007fed10
pub fn fo_rendered_menu_race_sex_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0107_59ec;
    const COUNT: u32 = 4;
    const FIELD_D8: u32 = 0xd8;
    const VALUE: u32 = 4;
    const FIELD_E8: u32 = 0xe8;
    const FIELD_F8: u32 = 0xf8;
    const FIELD_FC: u32 = 0xfc;
    const FIELD_100: u32 = 0x100;
    const FIELD_104: u32 = 0x104;
    const FIELD_108: u32 = 0x108;
    const FIELD_10C: u32 = 0x10c;
    const ARGUMENT: u32 = 4;
    const POINTER_DESTRUCTOR: u32 = 0x0045_cec0;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    for i in 0..COUNT {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as((base + FIELD_D8) + VALUE * i),
                engine_core::Ptr::new(0)
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as((base + FIELD_E8) + VALUE * i),
                engine_core::Ptr::new(0)
            )
        );
    }
    for offset in [
        FIELD_F8, FIELD_FC, FIELD_100, FIELD_104, FIELD_108, FIELD_10C,
    ] {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + offset),
                engine_core::Ptr::new(0)
            )
        );
    }
    for offset in [
        FIELD_10C, FIELD_108, FIELD_104, FIELD_100, FIELD_FC, FIELD_F8,
    ] {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(base + offset))
        );
    }
    for offset in [FIELD_E8, FIELD_D8] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(base + offset),
                crate::word_as(ARGUMENT),
                crate::word_as(ARGUMENT),
                crate::word_as(POINTER_DESTRUCTOR)
            )
        );
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_ad10,
        crate::interface::framed::fo_rendered_menu_destruct(e, crate::word_as(this))
    );
}

// Typed from 007ff650
pub fn fo_rendered_terminal_on_menu_open(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0xdc;
    const B_FADING_OUT: u32 = 0xec;
    const FIELD_E8: u32 = 0xe8;
    const OPEN_FADE_RANGE: u32 = 0x0101_7130;
    let root = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0055_85e0,
        crate::scene::frame::held_at_8(e, crate::word_as(this))
    );
    let scene = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    let again = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0055_85e0,
        crate::scene::frame::held_at_8(e, crate::word_as(this))
    );
    e.vcall(scene, SLOT, &args![again, 1u32]);
    component_update_object(e, root);
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0068_38b0,
        crate::dispatch::scene::collision_word(e, crate::word_as(this))
    ) != 0
    {
        let node = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0068_38b0,
            crate::dispatch::scene::collision_word(e, crate::word_as(this))
        );
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), 0u8); words node, 0u32);
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_b040,
        crate::interface::methods::fo_rendered_menu_on_menu_open(e, crate::word_as(this))
    );
    e.mem.set_u8(this.byte_add(B_FADING_OUT).addr(), 0);
    e.mem.set_u32(
        this.addr() + FIELD_E8,
        crate::native::to_float(0.0f64).to_bits(),
    );
    if component_terminal_geometry(e) != 0 {
        let range = engine_core::x87::x87_quiet_bits(e.mem.u32(OPEN_FADE_RANGE));
        let geometry = component_terminal_geometry(e);
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00b4_dfd0,
            crate::culling::fade::set_range(
                e,
                crate::word_as(geometry),
                f32::from_bits(range),
                f32::from_bits(range)
            )
        );
        let geometry = component_terminal_geometry(e);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_b800,
            crate::cell_refs::lifecycle::tesobjectcell_clear(e, crate::word_as(geometry))
        );
        let geometry = component_terminal_geometry(e);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6ae0, crate::forms::operations::bgsdestructibleobjectform_invoke(e, crate::word_as(geometry), 0u8); words geometry, 0u32);
    }
}

// Typed from 007ff7c0
pub fn forenderedterminal_invoke_menu_root(
    e: &mut Engine,
    this: Ptr,
    texture: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
    const FIELD_D8: u32 = 0xd8;
    let root = engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_d040,
        crate::sky::state::word_at_14(e, crate::word_as(this))
    );
    if root != 0 {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(root),
                crate::word_as(this.addr() + FIELD_D8)
            )
        );
        component_update_object(e, root);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x007f_ba00,
        super::menu_draw::draw_menu(e, crate::word_as(this), crate::word_as(texture), 1u32, 0u32)
    );
}

// Typed from 007ff900
pub fn forenderedterminal_invoke_menu_root_2(e: &mut Engine, this: Ptr) {
    const ROOT_OFFSET: u32 = 0x0107_8bb0;
    let root = engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_d040,
        crate::sky::state::word_at_14(e, crate::word_as(this))
    );
    if root == 0 {
        return;
    }
    let offset = engine_core::x87::x87_quiet_bits(e.mem.u32(ROOT_OFFSET));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(root),
            crate::word_as(offset),
            crate::word_as(crate::native::to_float(0.0f64).to_bits()),
            crate::word_as(crate::native::to_float(0.0f64).to_bits())
        )
    );
    component_update_object(e, root);
}

// Typed from 007ffdb0
pub fn forenderedterminal_invoke_menu_root_3(e: &mut Engine, this: Ptr) {
    const FIELD_D8: u32 = 0xd8;
    let root = engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_d040,
        crate::sky::state::word_at_14(e, crate::word_as(this))
    );
    if root == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(
            e,
            crate::word_as(root),
            crate::word_as(this.addr() + FIELD_D8)
        )
    );
    component_update_object(e, root);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_b8f0, interface_manager_pre_idle_stuff(Ptr)),
        entry!(0x0070_f690, interfacemanager_update(Ptr, u32)),
        entry!(0x0071_3e20, interfacemanager_invoke_tile_image_node(Ptr)),
        entry!(0x0071_85e0, interfacemanager_clear_tutorial_message_count(Ptr, i32) -> bool),
        entry!(0x0071_8630, tutorial_manager_show_message(Ptr, i32, u32, u32) -> bool),
        entry!(0x0071_8840, interfacemanager_get_tutorial_message_count(Ptr, i32) -> bool),
        entry!(0x0075_3350, char_gen_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(0x0075_39a0, char_gen_menu_init_attribute_list(Ptr)),
        entry!(0x0075_4690, list_box_actor_value_add_item(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x0075_a110, computersmenu_update_tile_get_menu(Ptr, u32, u32, u32, u32) -> u32),
        entry!(
            0x0075_abd0,
            list_box_terminal_menu_item_update_highlight_box_pos(Ptr)
        ),
        entry!(
            0x0075_aef0,
            list_box_terminal_menu_item_set_total_list_height(Ptr)
        ),
        entry!(0x0075_b210, container_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(
            0x0075_baf0,
            container_menu_play_container_sound(Ptr, u32, u8)
        ),
        entry!(0x0075_bc80, container_menu_init_container_mode(Ptr)),
        entry!(0x0075_fb30, credits_menu_do_gamepad(Ptr, i32, u32) -> bool),
        entry!(0x0076_0b40, creditsmenu_initialize_limit(Ptr)),
        entry!(0x0076_0bd0, creditsmenu_get_string(Ptr, u32)),
        entry!(0x0076_54f0, hacking_menu_hacking_menu(Ptr) -> Ptr),
        entry!(0x0076_5880, hacking_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(0x0076_a670, hacking_menu_get_garbage_string(Ptr, u32, u32)),
        entry!(0x0076_ae30, hackingmenu_grid_row(Ptr, i32, Ptr) -> u8),
        entry!(
            0x0076_b960,
            hudmainmenu_update_in_order(Ptr, Ptr, i32, u32, i32, i32, Ptr)
        ),
        entry!(0x0076_bdd0, hud_main_menu_attach_tile_by_id(Ptr, i32, Ptr)),
        entry!(0x0077_1540, hud_main_menu_update_actor_value(Ptr, u32)),
        entry!(0x0077_35d0, hud_main_menu_is_quest_name_showing(Ptr) -> bool),
        entry!(0x0077_3650, hud_main_menu_are_objectives_showing(Ptr) -> bool),
        entry!(0x0077_38c0, hud_main_menu_set_radiation_level(f32, f32)),
        entry!(0x0077_f420, hudmainmenu_update_in_order_2(u8)),
        entry!(0x0077_f490, hudmainmenu_update_in_order_3(u8)),
        entry!(0x0077_ffd0, inventory_menu_save_page_state()),
        entry!(0x0078_00c0, inventory_menu_load_page_state()),
        entry!(0x0078_4b90, level_up_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(0x0078_5280, level_up_menu_do_enter(Ptr, u32, u32)),
        entry!(0x0078_8740, loading_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(
            0x0078_8ab0,
            loadingmenu_update_suspend_background_thread(Ptr, u32)
        ),
        entry!(0x0078_8cc0, loading_menu_create(u32, u8, u8) -> u32),
        entry!(
            0x0078_afc0,
            loadingmenu_invoke_load_screen_type_folded(Ptr, u32, f32, i32)
        ),
        entry!(
            0x0078_bb60,
            loadingmenu_update_load_screen_type_folded(Ptr, u32)
        ),
        entry!(0x0079_27a0, love_tester_menu_do_key(Ptr, u32) -> u8),
        entry!(0x0079_4e70, love_tester_button_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(
            0x0079_5700,
            lovetestermenu_invoke_get_total_points_used(u32)
        ),
        entry!(0x0079_57c0, lovetestermenu_invoke_menu_instance(u32)),
        entry!(0x0079_58e0, lovetestermenu_invoke_menu_instance_2(u32)),
        entry!(
            0x0079_5a00,
            lovetestermenu_invoke_get_total_points_used_2(u32)
        ),
        entry!(0x0079_5b30, lovetestermenu_read_global()),
        entry!(0x0079_5ce0, love_tester_menu_close_callback(u32)),
        entry!(
            0x007a_8ab0,
            sleep_wait_menu_attach_tile_by_id(Ptr, i32, u32)
        ),
        entry!(0x007a_a110, message_menu_do_key(Ptr, u32) -> bool),
        entry!(0x007a_c1f0, race_sex_menu_race_sex_menu(Ptr) -> Ptr),
        entry!(0x007a_c500, race_sex_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(0x007a_c560, race_sex_menu_destructor(Ptr)),
        entry!(0x007b_1ca0, racesexmenu_invoke_base_value_603_b50(Ptr)),
        entry!(0x007c_0000, sleep_wait_menu_set_time_text(Ptr)),
        entry!(0x007c_03a0, sleep_wait_menu_do_idle(Ptr)),
        entry!(
            0x007c_0810,
            slot_machine_menu_attach_tile_by_id(Ptr, i32, u32)
        ),
        entry!(0x007c_a030, specialbookmenu_query_interface_test(Ptr) -> i32),
        entry!(0x007c_a8e0, specialbookmenu_invoke(u32)),
        entry!(0x007c_a960, special_book_menu_decrease_actor_value(u32)),
        entry!(0x007c_aa80, special_book_menu_increase_actor_value(u32)),
        entry!(0x007c_ac30, specialbookmenu_invoke_special_book_menu(u32)),
        entry!(0x007c_b4e0, start_menu_attach_tile_by_id(Ptr, i32, Ptr)),
        entry!(0x007c_e6b0, startmenu_destruct()),
        entry!(0x007c_fdc0, start_menu_reset_to_defaults(u32, Ptr)),
        entry!(0x007d_1840, startmenu_update_in_order(Ptr)),
        entry!(0x007d_1900, startmenu_update_argument(Ptr)),
        entry!(
            0x007d_49a0,
            startmenu_invoke_option_list_set_enabled(Ptr, u32, u32, u32, u32, bool)
        ),
        entry!(0x007d_6550, startmenu_update_system_utility_instance(Ptr)),
        entry!(0x007d_69f0, startmenu_read_global()),
        entry!(0x007e_5c80, surgery_menu_set_animation(Ptr, u32)),
        entry!(0x007e_6320, test_tile_get_menu_by_class(u32, u32, u32) -> bool),
        entry!(0x007e_6700, invoke_editor_display_text(Ptr)),
        entry!(0x007e_68b0, trait_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(
            0x007e_7670,
            traitmenu_invoke_perk_requirements_met(u32, u32)
        ),
        entry!(
            0x007e_7ad0,
            trait_select_menu_attach_tile_by_id(Ptr, i32, u32)
        ),
        entry!(0x007e_7b60, trait_select_menu_create() -> u32),
        entry!(0x007e_7e30, trait_select_menu_do_click(Ptr, i32, u32)),
        entry!(0x007e_81b0, trait_select_menu_do_gamepad(Ptr, u32, u32) -> bool),
        entry!(0x007e_8280, traitselectmenu_set_limit(Ptr, i32, u32)),
        entry!(0x007e_8310, trait_select_menu_scroll_form(Ptr, f32)),
        entry!(0x007e_f8b0, vats_menu_do_still_down(Ptr, u32, u32)),
        entry!(0x007f_3c90, vats_menu_get_vats_target(Ptr, u32) -> u32),
        entry!(0x007f_4bb0, vatsmenu_read_global() -> bool),
        entry!(0x007f_4c00, vatsmenu_read_global_2() -> bool),
        entry!(0x007f_4f30, vatsmenu_update_point_subtract(u32) -> u8),
        entry!(0x007f_7fb0, fopipboymanager_initialize_tint_color(Ptr, u32)),
        entry!(
            0x007f_7fe0,
            fopipboymanager_initialize_background_color(Ptr, u32)
        ),
        entry!(0x007f_8170, fo_pipboy_manager_on_menu_close(Ptr)),
        entry!(0x007f_8a80, fopipboymanager_invoke_value(Ptr)),
        entry!(0x007f_b3a0, forenderedmenu_update_float_function(Ptr, f32)),
        entry!(0x007f_b420, forenderedmenu_initialize_offset(Ptr, f32)),
        entry!(0x007f_b480, forenderedmenu_update_wrap(Ptr, f32)),
        entry!(0x007f_b790, forenderedmenu_test_set_app_culled(Ptr, u32, u32, u32) -> bool),
        entry!(0x007f_df40, forenderedmenuracesex_update_set_culled(Ptr)),
        entry!(0x007f_ed10, fo_rendered_menu_race_sex_destruct(Ptr)),
        entry!(0x007f_f650, fo_rendered_terminal_on_menu_open(Ptr)),
        entry!(
            0x007f_f7c0,
            forenderedterminal_invoke_menu_root(Ptr, u32, u32, u32)
        ),
        entry!(0x007f_f900, forenderedterminal_invoke_menu_root_2(Ptr)),
        entry!(0x007f_fdb0, forenderedterminal_invoke_menu_root_3(Ptr)),
    ]
}
