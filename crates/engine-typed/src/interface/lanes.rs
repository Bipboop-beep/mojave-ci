//! Vector arithmetic and memory transfers.

use super::components::component_delete_virtual;
use super::components::component_item_type;
use super::components::component_set_int as component_tile_set_int;
use super::components::component_setting_string;
use super::components::component_word_at_four;
use super::control::component_ftol;
use super::control::component_hud_set_float;
use super::control::component_set_string;
use super::framed::component_flag;
use super::framed::component_hud_set_text;
use super::framed::component_now;
use super::framed::component_setting_int;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

pub(super) fn component_is_actor(e: &mut Engine, reference: u32) -> bool {
    const SLOT: u32 = 0x100;
    e.vcall(reference, SLOT, &args![]).bool()
}

fn component_node_item(e: &mut Engine, node: u32) -> u32 {
    let node = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    e.mem.u32(node)
}

pub(super) fn component_node_item_2(e: &mut Engine, node: u32) -> u32 {
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    e.mem.u32(slot)
}

fn component_node_item_3(e: &mut Engine, node: u32) -> Ptr {
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    ))
}

fn component_target_parts(e: &mut Engine, menu: Ptr, reference: u32) -> u32 {
    const STEP: u32 = 8;
    let target = e
        .inline_helper()
        .call(0x007f_3c90, &args![menu, reference])
        .u32();
    let node = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, target)
    );
    e.mem.u32(node).wrapping_add(STEP)
}

fn component_part_value(e: &mut Engine, this: Ptr, part: u32) -> u32 {
    const FIELD_20: u32 = 0x20;
    let limb = e.mem.u32(part + FIELD_20);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007f_3bf0,
        crate::interface::methods::vats_menu_get_actor_value_from_body_part(
            e,
            crate::word_as(this),
            crate::word_as(limb)
        )
    )
}

// Typed from 00715ec0
pub fn interface_manager_toggle_safe_zone(e: &mut Engine, this: Ptr, mode: i32) {
    const P_SAFE_ZONE: u32 = 0xb8;
    const LIMIT: i32 = 2;
    const ARGUMENT: u32 = 0xfa3;
    const LIMIT_2: i32 = 3;
    const SAFE_ZONE_PATH: u32 = 0x0106_f334;
    let zone = e.mem.u32(this.byte_add(P_SAFE_ZONE).addr());
    if (zone != 0) && (mode == LIMIT) {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(zone), crate::word_as(ARGUMENT))
        );
    }
    if mode == LIMIT_2 {
        let zone = e.mem.u32(this.byte_add(P_SAFE_ZONE).addr());
        if zone != 0 {
            component_delete_virtual(e, zone);
        }
        e.mem.set_u32(this.byte_add(P_SAFE_ZONE).addr(), 0);
    }
    if e.mem.u32(this.byte_add(P_SAFE_ZONE).addr()) == 0 {
        let root = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(this))
        )
        .addr();
        let zone = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1b00,
            crate::dispatch::tile_graph::read_file(
                e,
                crate::word_as(root),
                crate::word_as(SAFE_ZONE_PATH)
            )
        )
        .addr();
        e.mem.set_u32(this.byte_add(P_SAFE_ZONE).addr(), zone);
        component_tile_set_int(e, zone, ARGUMENT, 1);
        let zone = e.mem.u32(this.byte_add(P_SAFE_ZONE).addr());
        let node = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(zone))
        );
        e.inline_helper()
            .call(0x0071_2450, &args![this, node, 1.0f32, 0.0f32]);
    } else {
        let zone = e.mem.u32(this.byte_add(P_SAFE_ZONE).addr());
        component_delete_virtual(e, zone);
        e.mem.set_u32(this.byte_add(P_SAFE_ZONE).addr(), 0);
    }
}

// Typed from 00716450
pub fn interfacemanager_clear(e: &mut Engine, this: Ptr) {
    const P_TIMERS: u32 = 0x164;
    const FIELD_10: u32 = 0x10;
    let head = e.mem.u32(this.byte_add(P_TIMERS).addr());
    let mut timer = e.mem.u32(head + FIELD_10);
    while timer != 0 {
        let next = e.mem.u32(timer + FIELD_10);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(timer))
        );
        timer = next;
    }
    let head = e.mem.u32(this.byte_add(P_TIMERS).addr());
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(head))
    );
    e.mem.set_u32(this.byte_add(P_TIMERS).addr(), 0);
}

// Typed from 007165d0
pub fn interface_manager_clear_timer(e: &mut Engine, index: u32) {
    const FIELD_164: u32 = 0x164;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    let list = e.mem.u32(manager + FIELD_164);
    let mut timer = e.mem.u32(list + FIELD_10);
    while timer != 0 {
        if e.mem.u32(timer) == index {
            let next = e.mem.u32(timer + FIELD_10);
            let previous = e.mem.u32(timer + FIELD_C);
            e.mem.set_u32(previous + FIELD_10, next);
            if next != 0 {
                e.mem.set_u32(next + FIELD_C, previous);
            }
            if e.mem.u32(timer + FIELD_10) == 0 {
                let manager = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_7210,
                    crate::game_update::readers::interface_manager_singleton(e)
                );
                let list = e.mem.u32(manager + FIELD_164);
                e.mem.set_u32(list + FIELD_C, previous);
            }
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(timer))
            );
            return;
        }
        timer = e.mem.u32(timer + FIELD_10);
    }
}

// Typed from 00716660
pub fn interfacemanager_query_get_manager(e: &mut Engine, index: u32) -> f32 {
    const FIELD_164: u32 = 0x164;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const FIELD_4: u32 = 4;
    const CURSOR_DIRECTION_Y: u32 = 0x0101_2054;
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    let list = e.mem.u32(manager + FIELD_164);
    let mut timer = e.mem.u32(list + FIELD_10);
    while timer != 0 {
        if index == e.mem.u32(timer) {
            let end = e.mem.f32(timer + FIELD_8);
            if f64::from(end) > e.mem.f64(ZERO_DOUBLE) {
                let ratio =
                    crate::native::to_float(f64::from(e.mem.f32(timer + FIELD_4)) / f64::from(end));
                let least = engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_ebd0,
                    crate::draw_f::helpers::float_min(e, 1.0f32, crate::word_as(ratio))
                );
                return engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_4010,
                    crate::draw_f::helpers::float_max(e, 0.0f32, crate::word_as(least))
                );
            }
            return e.mem.f32(CURSOR_DIRECTION_Y);
        }
        timer = e.mem.u32(timer + FIELD_10);
    }
    1.0f32
}

// Typed from 00758fe0
pub fn computersmenu_query_setting_string(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0xa6;
    const LIMIT: u32 = 0xa;
    const STRIDE: u32 = 4;
    const SETTING_TABLE: u32 = 0x0118_9e94;
    let index = u32::from(e.mem.u8(this.addr().wrapping_add(STEP)));
    if index < LIMIT {
        let setting = e
            .mem
            .u32(index.wrapping_mul(STRIDE).wrapping_add(SETTING_TABLE));
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        )
    } else {
        0
    }
}

// Typed from 0075d510
pub fn containermenu_test_player_test(
    e: &mut Engine,
    this: Ptr,
    item: u32,
    to: u32,
    from: u32,
) -> bool {
    const E_CONTAINER_MODE: u32 = 0x80;
    const LIMIT: i32 = 2;
    const PLB_CURR_LISTBOX: u32 = 0xf8;
    const ITEMS: u32 = 0x98;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x22c;
    const SLOT_2: u32 = 0x1a0;
    const LIMIT_2: u8 = 0x28;
    const ACTIVE_MINE_LIST: u32 = 0x78;
    const SLOT_3: u32 = 0x388;
    const LIMIT_3: u32 = 0x0002_0000;
    if ((e.mem.i32(this.byte_add(E_CONTAINER_MODE).addr()) != LIMIT)
        || (e.mem.u32(this.byte_add(PLB_CURR_LISTBOX).addr()) != (this.addr() + ITEMS)))
        || (to != e.mem.u32(PLAYER))
    {
        return false;
    }
    let player = e.mem.u32(PLAYER);
    if (((((!engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0049_97b0,
        crate::game_update::readers::is_walking(e, crate::word_as(player))
    )) || (!component_is_actor(e, from)))
        || e.vcall(from, SLOT, &args![0u32]).bool())
        || e.vcall(from, SLOT_2, &args![0u32]).bool())
        || (component_item_type(e, item) != LIMIT_2))
        || (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, this.addr() + ACTIVE_MINE_LIST)
        )))
    {
        return false;
    }
    let mut actor = 0u32;
    if component_is_actor(e, from) {
        actor = from;
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0087_f3d0,
            crate::ai::actor_core_values::get_essential(e, crate::word_as(actor))
        ) {
            return false;
        }
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, actor)
        )) != 0
        {
            let process = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, actor)
            );
            if e.vcall(process, SLOT_3, &args![]).bool() {
                return false;
            }
        }
    }
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, item)
    );
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_0bf0,
        crate::forms::operations::inventorychanges_test_in_order(e, crate::word_as(object))
    ) {
        return false;
    }
    if e.call(0x0052_5a90, &args![object, actor]).u32() == 0 {
        return false;
    }
    let ammo = e.call(0x0052_5a90, &args![object, actor]).u32();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d4f0,
        crate::forms::fields::read_u32_at_60_1(e, crate::word_as(ammo))
    ) == LIMIT_3
}

// Typed from 0076ab40
pub fn hacking_menu_update_cursor_pos(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 5;
    const TILES: u32 = 0x10c;
    const VALUE: u32 = 4;
    const TRAIT_VISIBLE: u32 = 0xfa3;
    const TRAIT_STRING: u32 = 0xfc4;
    const ARGUMENT_2: u32 = 4;
    const TRAIT_X: u32 = 0xfa1;
    const STRIDE: i32 = 0x11;
    let base = this.addr();
    let mut length = 0i32;
    let mut x = 0i32;
    let entry = e.mem.u32(base.wrapping_add(TILES + VALUE * ARGUMENT));
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(entry), crate::word_as(TRAIT_VISIBLE))
    ) {
        let entry = e.mem.u32(base.wrapping_add(TILES + VALUE * ARGUMENT));
        let text = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11f0,
            crate::dispatch::tile::get_string(
                e,
                crate::word_as(entry),
                crate::word_as(TRAIT_STRING)
            )
        )
        .addr();
        if text != 0 {
            length = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(text))
            ))
            .i32();
        }
    }
    let mut tile = e.mem.u32(base.wrapping_add(TILES + VALUE * ARGUMENT));
    while tile != 0 {
        let cursor = e.mem.u32(base.wrapping_add(TILES + VALUE * ARGUMENT_2));
        if tile
            == (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0045_cd60,
                engine_core::typed::leaf::word_at_28(e, cursor)
            ))
        {
            break;
        }
        let value = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(TRAIT_X)); registers tile, TRAIT_X).f64();
        x = component_ftol(e, value).wrapping_add(x);
        tile = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0045_cd60,
            engine_core::typed::leaf::word_at_28(e, tile)
        );
    }
    let cursor = e.mem.u32(base.wrapping_add(TILES + VALUE * ARGUMENT_2));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(cursor),
            crate::word_as(TRAIT_X),
            crate::word_as(length.wrapping_mul(STRIDE).wrapping_add(x))
        )
    );
}

// Typed from 007736d0
pub fn hud_main_menu_display_quest_reminder(e: &mut Engine, quest: Ptr) {
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_258: u32 = 0x258;
    const ARGUMENT: u32 = 2;
    let menu = e.mem.u32(GLOBAL);
    if (menu == 0) || quest.is_null() {
        return;
    }
    if e.inline_helper()
        .call(0x0077_3650, &args![Ptr::<()>::new(menu)])
        .bool()
        || (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, menu + FIELD_258)
        )))
    {
        return;
    }
    let mut node = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(quest))
    );
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let element = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let objective = e.mem.u32(element);
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0077_37a0,
            crate::interface::methods::hudmainmenu_get_offset_2(
                e,
                crate::word_as(Ptr::<()>::new(objective)),
                1u32
            )
        ) {
            let element = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            let objective = e.mem.u32(element);
            if !engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0077_37a0,
                crate::interface::methods::hudmainmenu_get_offset_2(
                    e,
                    crate::word_as(Ptr::<()>::new(objective)),
                    crate::word_as(ARGUMENT)
                )
            ) {
                let element = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0068_15c0,
                    engine_core::typed::leaf::same_word(e, node)
                );
                let objective = e.mem.u32(element);
                let data = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005e_c330,
                    crate::forms::methods::bgsquestobjective_get_c_display_text(
                        e,
                        crate::word_as(objective)
                    )
                );
                e.call(0x0077_a5b0, &args![data, 0u32, 1u32]);
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00775920
pub fn hudmainmenu_invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_18C: u32 = 0x18c;
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_94: u32 = 0x94;
    const ARGUMENT: u32 = 0xfa9;
    const FIELD_90: u32 = 0x90;
    const RECORD: u32 = 0x0102_0770;
    const FIELD_8C: u32 = 0x8c;
    let list = this.addr().wrapping_add(FIELD_18C);
    let mut node = list;
    while node != 0 {
        if engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        ) {
            break;
        }
        let node_value = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let record = e.mem.u32(node_value);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(record))
        );
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    let hud = e.mem.u32(GLOBAL);
    let tile = e.mem.u32(hud + FIELD_94);
    component_hud_set_float(e, tile, ARGUMENT, 0.0f32);
    let hud = e.mem.u32(GLOBAL);
    let tile = e.mem.u32(hud + FIELD_90);
    component_hud_set_text(e, tile, RECORD);
    let hud = e.mem.u32(GLOBAL);
    let tile = e.mem.u32(hud + FIELD_90);
    component_hud_set_float(e, tile, ARGUMENT, 0.0f32);
    let hud = e.mem.u32(GLOBAL);
    let tile = e.mem.u32(hud + FIELD_8C);
    component_hud_set_float(e, tile, ARGUMENT, 0.0f32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0077_5670,
        crate::interface::components::hud_main_menu_hide_subtitle(e, crate::word_as(this))
    );
}

// Typed from 00787850
pub fn levelupmenu_invoke_offset(e: &mut Engine, this: Ptr, unfiltered: u8) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let mut node = if this.is_null() {
        0
    } else {
        this.addr().wrapping_add(FIELD_4)
    };
    while (node != 0) && (component_node_item(e, node) != 0) {
        let skip = (unfiltered != 0)
            && ({
                let item = component_node_item(e, node);
                e.mem.u8(item + FIELD_8) != 0
            });
        if !skip {
            let item = component_node_item(e, node);
            let tile = e.mem.u32(item);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0078_7c20,
                crate::interface::operations::levelupmenu_test(
                    e,
                    crate::word_as(this),
                    crate::word_as(tile)
                )
            );
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 007878d0
pub fn levelupmenu_query_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    let mut count = 0u32;
    let mut node = if this.is_null() {
        0
    } else {
        this.addr().wrapping_add(FIELD_4)
    };
    while (node != 0) && (component_node_item(e, node) != 0) {
        let item = component_node_item(e, node);
        let tile = e.mem.u32(item);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x0078_77a0, crate::interface::menu_selection::is_perk_selected(e, crate::word_as(this), crate::word_as(tile)); inline)).bool()
        {
            count = count.wrapping_add(1);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    count
}

// Typed from 0078a260
pub fn loadingmenu_query_setting_table(e: &mut Engine, index: u32) -> u32 {
    const SETTING_TABLE: u32 = 0x011c_6d50;
    const STEP: u32 = 4;
    let entry = e.mem.u32(SETTING_TABLE + (index * STEP));
    let setting = e.mem.u32(entry);
    component_setting_string(e, setting)
}

// Typed from 0078aa90
pub fn loadingmenu_clear(e: &mut Engine, this: Ptr) -> bool {
    const SLOT_MODEL: u32 = 0x28;
    const INITIAL_LOAD: u32 = 0x011a_0294;
    const P_NEXT_LOAD_SCREEN: u32 = 0x1d8;
    const UI_NEXT_BACKGROUND_SWAP: u32 = 0x1e0;
    let model_tile = e.mem.u32(this.addr() + SLOT_MODEL);
    if ((e.mem.u8(INITIAL_LOAD) != 0) && (!component_flag(e, this, 0)))
        && (!engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_a1f0,
            crate::interface::methods::loadingmenu_test_sequence_state(
                e,
                crate::word_as(model_tile)
            )
        ))
    {
        loop {
            let next = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_NEXT_LOAD_SCREEN).addr()))).addr();
            if (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, next)
            )) == 0
            {
                break;
            }
            let following = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, next)
            );
            e.mem.set_u32(
                this.byte_add(P_NEXT_LOAD_SCREEN).addr(),
                (Ptr::<()>::new(following)).addr(),
            );
        }
        e.inline_helper().call(0x0078_a3e0, &args![this, 0u32]);
        let time = component_now(e);
        e.mem
            .set_u32(this.byte_add(UI_NEXT_BACKGROUND_SWAP).addr(), time);
        return true;
    }
    false
}

// Typed from 0078ab20
pub fn loadingmenu_test_form_type(e: &mut Engine, this: Ptr, screen: u32) -> bool {
    const LIMIT: u32 = 0x4b;
    const LOAD_SCREENS: u32 = 0x1d0;
    const FIELD_18: u32 = 0x18;
    let mut result = (screen != 0) && (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(screen)); registers screen).u32() == LIMIT);
    let mut node = this.byte_add(LOAD_SCREENS).addr();
    while result && (node != 0) {
        let item = component_node_item_2(e, node);
        if item == 0 {
            break;
        }
        let listed = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(item + FIELD_18))
        );
        let wanted = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(screen + FIELD_18)
            )
        );
        result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(
                e,
                crate::word_as(wanted),
                crate::word_as(listed)
            )
        ))
        .u32()
            != 0;
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    result
}

// Typed from 0078d5a0
pub fn loading_menu_get_player_level_progress(e: &mut Engine) -> f32 {
    const PLAYER_OWNER: u32 = 0x011d_ea3c;
    const MASK: u32 = 0xffff;
    const SETTING_LEVEL_CAP: u32 = 0x011d_0c60;
    const FIELD_1: u32 = 1;
    const FIELD_A4: u32 = 0xa4;
    const SLOT: u32 = 0xc;
    const ARGUMENT: u32 = 0x18;
    const ARGUMENT_2: u32 = 0x12;
    const LEVEL_PROGRESS_WARNING: u32 = 0x0107_40b8;
    let owner = e.mem.u32(PLAYER_OWNER);
    let level = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0087_f9f0,
        crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(owner))
    ) & MASK;
    let cap = component_setting_int(e, SETTING_LEVEL_CAP);
    if (i32::from_ne_bytes(level.to_ne_bytes())) >= i32::from_ne_bytes(cap.to_ne_bytes()) {
        return 0.0f32;
    }
    let owner = e.mem.u32(PLAYER_OWNER);
    let level = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0087_f9f0,
        crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(owner))
    ) & MASK;
    let low = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8b50,
        crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
            e,
            crate::word_as(level)
        )
    ))
    .u32();
    let high = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8b50,
        crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
            e,
            crate::word_as(level + FIELD_1)
        )
    ))
    .u32();
    let owner = e.mem.u32(PLAYER_OWNER);
    let current = e.vcall(owner + FIELD_A4, SLOT, &args![ARGUMENT]).f32();
    if (f64::from(current)) < f64::from(i32::from_ne_bytes(low.to_ne_bytes())) {
        e.call(
            0x005b_5e40,
            &args![
                ARGUMENT_2,
                LEVEL_PROGRESS_WARNING,
                low,
                high,
                f64::from(current)
            ],
        );
    }
    let span = i32::from_ne_bytes(high.wrapping_sub(low).to_ne_bytes());
    ((x87_step(f64::from(current)) - f64::from(i32::from_ne_bytes(low.to_ne_bytes())))
        / f64::from(span))
    .single()
}

// Typed from 007a22d0
pub fn list_box_get_tile_for(e: &mut Engine, this: Ptr, key: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    let mut node = if this.is_null() {
        0u32
    } else {
        this.addr().wrapping_add(FIELD_4)
    };
    while node != 0 {
        let slot = component_node_item_3(e, node);
        let item = e.mem.u32(slot.addr());
        if item == 0 {
            break;
        }
        if e.mem.u32(item + FIELD_4) == e.mem.u32(key.addr()) {
            let slot = component_node_item_3(e, node);
            let item = e.mem.u32(slot.addr());
            return Ptr::<()>::new(e.mem.u32(item));
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    Ptr::<()>::NULL
}

// Typed from 007af300
pub fn racesexmenu_invoke_option_list_clear(e: &mut Engine, this: Ptr) {
    const FIELD_3C: u32 = 0x3c;
    const MARKER_OWNER: u32 = 0x011c_3f2c;
    const FIELD_D8: u32 = 0xd8;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT: u32 = 0x1b;
    const ARGUMENT_2: i32 = 2;
    let base = this.addr();
    let list = e.mem.u32(base + FIELD_3C);
    engine_core::typed_call!(
        super::FAMILY,
        0x007b_45b0,
        super::option_list::clear_options(e, list)
    );
    let mut selected = 0u32;
    let owner = e.mem.u32(MARKER_OWNER);
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_3790,
        crate::forms::fields::tesrace_member_address_at_50(e, crate::word_as(owner))
    )
    .addr();
    while node != 0 {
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
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            let item = e.mem.u32(slot);
            if engine_core::typed_call!(crate::forms::FAMILY, 0x005f_dfa0, crate::forms::entry_conditions::tes_actor_base_test_actor(e, crate::word_as(item), crate::word_as(player_base))) {
                let slot = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0068_15c0,
                    engine_core::typed::leaf::same_word(e, node)
                );
                let item = e.mem.u32(slot);
                let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(item + FIELD_18)));
                let list = e.mem.u32(base + FIELD_3C);
                let option = engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3b80, crate::interface::operations::racesexmenu_query_list_item_template(e, crate::word_as(list), crate::word_as(name), crate::word_as(ARGUMENT))).addr();
                let slot = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0068_15c0,
                    engine_core::typed::leaf::same_word(e, node)
                );
                let item = e.mem.u32(slot);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_3550, crate::cell_refs::extra_list::set_next(e, crate::word_as(option), crate::word_as(item)));
                if (selected == 0) && engine_core::typed_call!(crate::interface::FAMILY,0x007a_d860,selected_hair(e,option)) {
                    selected = option;
                }
            }
        }
        node = component_word_at_four(e, node);
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_f6b0, crate::interface::character_menus::race_sex_menu_update_scroll_arrows(e, crate::word_as(this)); inline);
    loop {
        if selected == 0 {
            break;
        }
        let list = e.mem.u32(base + FIELD_3C);
        if selected
            == (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x007a_f430,
                engine_core::typed::leaf::word_at_20(e, list)
            ))
        {
            break;
        }
        let list = e.mem.u32(base + FIELD_3C);
        if !engine_core::typed_call!(
            super::FAMILY,
            0x007b_4260,
            super::option_list::navigate(e, list, ARGUMENT_2)
        ) {
            break;
        }
    }
    let list = e.mem.u32(base + FIELD_3C);
    engine_core::typed_call!(
        super::FAMILY,
        0x007b_40d0,
        super::option_list::refresh_selection(e, list)
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 0u32, false); words this, 0u32, false);
}

// Typed from 007af450
pub fn racesexmenu_invoke_option_list_clear_2(e: &mut Engine, this: Ptr) {
    const FIELD_48: u32 = 0x48;
    const MARKER_OWNER: u32 = 0x011c_3f2c;
    const FIELD_D8: u32 = 0xd8;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT: u32 = 0x21;
    let base = this.addr();
    let list = e.mem.u32(base + FIELD_48);
    engine_core::typed_call!(
        super::FAMILY,
        0x007b_45b0,
        super::option_list::clear_options(e, list)
    );
    let owner = e.mem.u32(MARKER_OWNER);
    let mut node = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c490,
        crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(owner))
    )
    .addr();
    while node != 0 {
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
        if engine_core::typed_call!(crate::forms::FAMILY, 0x005f_c4d0, crate::forms::methods::tes_eyes_get_offset(e, crate::word_as(item)); registers item).u8() != 0 {
            let player_base = e.mem.u32(base + FIELD_D8);
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            let item = e.mem.u32(slot);
            if engine_core::typed_call!(crate::forms::FAMILY, 0x005f_c5f0, crate::forms::entry_conditions::tes_actor_base_test_frame_bytes(e, crate::word_as(item), crate::word_as(player_base))) {
                let slot = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0068_15c0,
                    engine_core::typed::leaf::same_word(e, node)
                );
                let item = e.mem.u32(slot);
                let slot = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0068_15c0,
                    engine_core::typed::leaf::same_word(e, node)
                );
                let named = e.mem.u32(slot);
                let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(named + FIELD_18)));
                let list = e.mem.u32(base + FIELD_48);
                let option = engine_core::typed_call!(crate::interface::FAMILY, 0x007b_3b80, crate::interface::operations::racesexmenu_query_list_item_template(e, crate::word_as(list), crate::word_as(name), crate::word_as(ARGUMENT))).addr();
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_3550, crate::cell_refs::extra_list::set_next(e, crate::word_as(option), crate::word_as(item)));
            }
        }
        node = component_word_at_four(e, node);
    }
    let list = e.mem.u32(base + FIELD_48);
    engine_core::typed_call!(
        super::FAMILY,
        0x007b_40d0,
        super::option_list::refresh_selection(e, list)
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_dc60, crate::interface::methods::race_sex_menu_set_flag(e, crate::word_as(this), 1u32, false); words this, 1u32, false);
}

// Typed from 007b25a0
pub fn racesexmenu_clear(e: &mut Engine, this: Ptr) {
    const PLAYER: u32 = 0x011d_ea3c;
    const FACE_REBUILD_FLAG: u32 = 0x011c_5cb4;
    const SLOT: u32 = 0x58;
    const SLOT_2: u32 = 0x468;
    const ARGUMENT: u32 = 3;
    const SLOT_3: u32 = 0x464;
    const SLOT_4: u32 = 0x1b0;
    const SLOT_5: u32 = 0x1ac;
    const FRAME_BYTES: u32 = 0xbc;
    const FIELD_48: u32 = 0x48;
    const FIELD_D8: u32 = 0xd8;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_24: u32 = 0x24;
    const ROTATION_MATRIX: u32 = 0x011a_9448;
    const WORD_COUNT: u32 = 9;
    const IO_MANAGER: u32 = 0x0120_2d98;
    const SLOT_6: u32 = 0x28;
    const SLOT_7: u32 = 0x24;
    let base = this.addr();
    let player = e.mem.u32(PLAYER);
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, player)
    );
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_70e0,
        crate::facegen::model_files::clear_body_textures(e, crate::word_as(form))
    );
    e.mem.set_u8(FACE_REBUILD_FLAG, 1);
    let saved = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, player)
    );
    e.vcall(saved, SLOT, &args![]);
    let saved = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, player)
    );
    e.vcall(saved, SLOT_2, &args![ARGUMENT]);
    let saved = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, player)
    );
    e.vcall(saved, SLOT_3, &args![player]);
    if (e.vcall(player, SLOT_4, &args![0u32]).u32() == 0)
        && (e.vcall(player, SLOT_5, &args![0u32]).u32() == 0)
    {
        e.with_stack(FRAME_BYTES, |e, frame| {
            let queued = frame.addr() + FIELD_48;
            let player_base = e.mem.u32(base + FIELD_D8);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_eaf0, crate::cell_refs::methods::queued_file_construct(e, crate::word_as(queued), crate::word_as(player_base), 0u32));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_ecb0, crate::cell_refs::reference_lifecycle::queued_head_run(e, crate::word_as(queued)));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_c610, crate::dispatch::forward::modelloader_call_slot_28(e, crate::word_as(queued)));
            let biped = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), 0u8); words player, 0u32);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_ed90, crate::cell_refs::reference_lifecycle::modelloader_update_memory_context_enter(e, crate::word_as(queued), crate::word_as(player), crate::word_as(biped)));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_ebb0, crate::cell_refs::methods::queued_file_destruct(e, crate::word_as(queued)));
        });
    }
    e.mem.set_u8(FACE_REBUILD_FLAG, 0);
    let root = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8); words player, 1u32);
    let child = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(root), 0u32)
    )
    .addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let identity = frame.addr() + FIELD_8C;
        let rotated = frame.addr() + FIELD_24;
        crate::forms::fallout_shared::copy_words(e, identity, ROTATION_MATRIX, WORD_COUNT);
        let matrix = engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_fac0,
            crate::refr_3d::collision::tes_object_refr_multiple_matrix_by_race(
                e,
                crate::word_as(player),
                crate::word_as(rotated),
                crate::word_as(identity)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(child),
                crate::word_as(matrix)
            )
        );
    });
    let loader = e.mem.u32(IO_MANAGER);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x0045_6520,
        crate::io_tasks::io_manager_load_queued_priority(e, crate::word_as(loader))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007b_1ae0,
        crate::interface::framed::racesexmenu_invoke_player_node_getter(e, crate::word_as(this)); inline);
    let pipboy = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5990,
        crate::interface::interface_cpp::interface_get_pipboy(e)
    );
    e.vcall(pipboy, SLOT_6, &args![]);
    let pipboy = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5990,
        crate::interface::interface_cpp::interface_get_pipboy(e)
    );
    e.vcall(pipboy, SLOT_7, &args![]);
}

// Typed from 007b4410
pub fn racesexmenu_update_gamepad_in_use(e: &mut Engine, this: Ptr) {
    const P_HIGHLIGHTED: u32 = 0x20;
    const FRAME_BYTES: u32 = 8;
    const ARGUMENT: u32 = 0xfe8;
    if engine_core::typed_call!(crate::game_update::FAMILY, 0x004b_71d0, crate::game_update::readers::platform_swap(e); registers ).u8() == 0 {
        return;
    }
    if (e.mem.u32(this.byte_add(P_HIGHLIGHTED).addr()) == 0)
        && (engine_core::typed_call!(crate::scene::FAMILY, 0x0076_b610, crate::scene::helpers::word_8_is_zero(e, crate::word_as(this)); registers this).u8() == 0)
    {
        let slot = engine_core::typed_call!(crate::interface::FAMILY, 0x0073_ac90, crate::interface::interface_ranges::fn_0073ac90(e, crate::word_as(this)));
        let option = e.mem.u32(slot);
        e.mem.set_u32(this.byte_add(P_HIGHLIGHTED).addr(), option);
    }
    if e.mem.u32(this.byte_add(P_HIGHLIGHTED).addr()) == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, text| {
        let text = text.addr();
        let highlighted = e.mem.u32(this.byte_add(P_HIGHLIGHTED).addr());
        let tile = e.mem.u32(highlighted);
        let previous = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_11f0, crate::dispatch::tile::get_string(e, crate::word_as(tile), crate::word_as(ARGUMENT))).addr();
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_c0e0, crate::magic::lifecycle::construct(e, crate::word_as(text), crate::word_as(previous)));
        let highlighted = e.mem.u32(this.byte_add(P_HIGHLIGHTED).addr());
        let tile = e.mem.u32(highlighted);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_0320, crate::dispatch::tile::set_int(e, crate::word_as(tile), crate::word_as(ARGUMENT), crate::word_as(u32::MAX)));
        let highlighted = e.mem.u32(this.byte_add(P_HIGHLIGHTED).addr());
        let tile = e.mem.u32(highlighted);
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_6ff0, crate::interface::interface_cpp_p2::interface_set_current_focus_target(e, crate::word_as(tile)));
        let name = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, text)
        );
        let highlighted = e.mem.u32(this.byte_add(P_HIGHLIGHTED).addr());
        let tile = e.mem.u32(highlighted);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_1350, crate::dispatch::tile::set_string(e, crate::word_as(tile), crate::word_as(ARGUMENT), crate::word_as(name), 1u8); words tile, ARGUMENT, name, 1u32);
        loop {
            let highlighted = e.mem.u32(this.byte_add(P_HIGHLIGHTED).addr());
            let position = e.inline_helper().call(0x007b_39b0, &args![Ptr::<()>::new(highlighted)])
                .i32();
            if position == 0 {
                break;
            }
            engine_core::typed_call!(super::FAMILY,0x007b_4530,super::option_list::scroll_options(e,this.addr(),position.wrapping_neg()));
        }
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(text)));
    });
}

// Typed from 007c5fc0
pub fn special_book_menu_create_ov2(e: &mut Engine, points: u32) {
    const MENU_FILE_TEXT: u32 = 0x0107_6874;
    const SLOT: u32 = 0x34;
    const SLOT_2: u32 = 0;
    const SPECIAL_BOOK_MENU: u32 = 0x011d_aa38;
    const FRAME_BYTES: u32 = 4;
    const CREATION_FAILED_TEXT: u32 = 0x0107_4698;
    const AVAILABLE_POINTS: u32 = 0x58;
    const POINTER: u32 = 0x011d_aa9c;
    let manager = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    let root = engine_core::typed_call!(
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
            crate::word_as(root),
            crate::word_as(MENU_FILE_TEXT)
        )
    )
    .addr();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
    )
    .addr();
    let made = (menu != 0)
        && (e.vcall(menu, SLOT, &args![]).u32()
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007c_6110,
                crate::interface::fields::specialbookmenu_return_constant(e)
            ));
    if !made {
        if ((menu != 0)
            && ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, menu)
            )) != 0))
            && (menu != 0)
        {
            e.vcall(menu, SLOT_2, &args![1u32]);
        }
        return;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(menu),
            crate::word_as(tile),
            crate::word_as(0u32)
        );
        words menu, tile, 0u32
    );
    e.mem.set_u32(SPECIAL_BOOK_MENU, menu);
    let complete = e.with_stack(FRAME_BYTES, |e, missing| {
        let book = e.mem.u32(SPECIAL_BOOK_MENU);
        let complete = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0079_1750,
            crate::interface::lovetestermenu::fn_00791750(
                e,
                crate::word_as(book),
                crate::word_as(missing)
            )
        );
        if !complete {
            let index = e.mem.u32(missing.addr());
            e.call(0x005b_5e40, &args![CREATION_FAILED_TEXT, index]);
        }
        complete
    });
    if !complete {
        if tile != 0 {
            e.vcall(tile, SLOT_2, &args![1u32]);
        }
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_37e0,
            crate::interface::interface_cpp::interface_emergency_close_all_menus_and_break_stuff(e)
        );
        return;
    }
    e.mem
        .set_u32(e.mem.u32(SPECIAL_BOOK_MENU) + AVAILABLE_POINTS, points);
    let book_menu = Ptr::<()>::new(e.mem.u32(SPECIAL_BOOK_MENU));
    engine_core::typed_call!(crate::interface::FAMILY, 0x007c_6ce0, crate::interface::character_menus::special_book_menu_init_book(e, crate::word_as(book_menu)); inline);
    let book_menu = Ptr::<()>::new(e.mem.u32(SPECIAL_BOOK_MENU));
    let camera = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::interface::FAMILY, 0x007c_99c0, crate::interface::character_menus::special_book_menu_init_camera(e, crate::word_as(book_menu)); inline)).u32();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(POINTER), crate::word_as(camera))
    );
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_fcb0, crate::scripts::methods::hud_main_menu_set_hud_main_menu(e, 1u8); words 1u32);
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
}

// Typed from 007d0550
pub fn startmenu_read_global(e: &mut Engine) {
    const START_MENU: u32 = 0x011d_aac0;
    const DOWNLOAD_MODS_OBJECT: u32 = 0x011c_3f2c;
    const FIELD_144: u32 = 0x144;
    const SLOT: u32 = 0x1c;
    const SETTING_DOWNLOADS: u32 = 0x011d_3ad4;
    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
    const ARGUMENT: u32 = 0xe;
    const RECORD: u32 = 0x8000_0000;
    const ARGUMENT_2: u32 = 5;
    let menu = Ptr::<()>::new(e.mem.u32(START_MENU));
    if menu.is_null() {
        return;
    }
    let handler = e.mem.u32(DOWNLOAD_MODS_OBJECT);
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0045_dfc0,
        crate::forms::lifecycle::tesdatahandler_address_of_list_files(e, crate::word_as(handler))
    )
    .addr();
    let downloads = menu.byte_add(FIELD_144);
    e.vcall(downloads.addr(), SLOT, &args![]);
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_DOWNLOADS))
    );
    engine_core::typed_call!(crate::interface::FAMILY, 0x0076_4430, crate::interface::inventory_dialog::list_box_int_add_item(e, crate::word_as(downloads), crate::word_as(u32::MAX), crate::word_as(text), crate::word_as(0u32), crate::word_as(0u32)); registers downloads, u32::MAX, text, 0u32, 0u32);
    while node != 0 {
        let slot = component_node_item_3(e, node);
        let module = e.mem.u32(slot.addr());
        if (module != 0)
            && (engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_4db0,
                crate::forms::fields::tesdatahandler_read_u8_at_428(e, crate::word_as(module))
            ) != 0)
        {
            let name_slot = e
                .call(0x007d_0660, &args![Ptr::<()>::new(module)])
                .ptr::<()>();
            let name = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, name_slot)
            );
            engine_core::typed_call!(crate::interface::FAMILY, 0x0076_4430, crate::interface::inventory_dialog::list_box_int_add_item(e, crate::word_as(downloads), crate::word_as(0u32), crate::word_as(name), crate::word_as(0u32), crate::word_as(0u32)); registers downloads, 0u32, name, 0u32, 0u32);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_7bd0, crate::interface::menu_lists::int_set_enabled(e, downloads, 1u8); words downloads, 1u32);
    let minus_one = e.mem.f32(FLOAT_MINUS_ONE);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(menu), crate::word_as(ARGUMENT), true, crate::word_as(RECORD), crate::word_as(minus_one)); words menu, ARGUMENT, 1u32, RECORD, minus_one);
    let minus_one = e.mem.f32(FLOAT_MINUS_ONE);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_61e0, crate::interface::control::start_menu_fade(e, crate::word_as(menu), crate::word_as(ARGUMENT_2), true, crate::word_as(RECORD), crate::word_as(minus_one)); words menu, ARGUMENT_2, 1u32, RECORD, minus_one);
}

// Typed from 007d1d00
pub fn startmenu_get_float_table(e: &mut Engine, index: i32) -> f32 {
    const FLOAT_TABLE: u32 = 0x011a_d7b8;
    const STRIDE: u32 = 4;
    e.mem.f32(
        FLOAT_TABLE.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
    )
}

// Typed from 007d4b40
pub fn start_menu_populate_save_load_list_box(e: &mut Engine, this: Ptr) {
    const LOADING_MENU: u32 = 0x011d_a0c0;
    const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;
    const LIST_SAVE_LOAD: u32 = 0x174;
    if e.mem.u32(LOADING_MENU) != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0078_d020,
            crate::interface::operations::loading_menu_resume_background_thread(e)
        );
    }
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0085_1330,
        crate::save::manager_ops::fn_00851330(e, crate::word_as(manager))
    );
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    let mut node = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, manager)
    );
    while node != 0 {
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
        let entry = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_7da0,
            crate::interface::menu_lists::file_entry_add_item(
                e,
                crate::word_as(this.byte_add(LIST_SAVE_LOAD)),
                crate::word_as(entry),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 007d51a0
pub fn start_menu_set_save_game_screenshot(e: &mut Engine, this: Ptr, entry: u32) -> bool {
    const LIST_SAVE_LOAD: u32 = 0x174;
    const TILE_SCREENSHOT: u32 = 0xb;
    const TILES: u32 = 0x28;
    const VALUE: u32 = 4;
    const SLOT: u32 = 0x98;
    const TRAIT_0FB0: u32 = 0xfb0;
    const SLOT_2: u32 = 0x94;
    const TRAIT_0FB1: u32 = 0xfb1;
    const FIELD_1B8: u32 = 0x1b8;
    let mut entry = entry;
    if entry == 0 {
        entry = e
            .call(0x007a_1910, &args![this.byte_add(LIST_SAVE_LOAD)])
            .u32();
    }
    let screenshot = if entry != 0 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_6820,
            crate::save::save_file::get_screenshot(e, crate::word_as(entry))
        )
    } else {
        0u32
    };
    if screenshot == 0 {
        return false;
    }
    let tile = Ptr::<()>::new(e.mem.u32((this.addr() + TILES) + VALUE * TILE_SCREENSHOT));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_0610,
        crate::dispatch::tile_image::set_source_texture(
            e,
            crate::word_as(tile),
            crate::word_as(screenshot)
        )
    );
    let width = e.vcall(screenshot, SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_0FB0),
            crate::word_as(width)
        )
    );
    let height = e.vcall(screenshot, SLOT_2, &args![]).u32();
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5c60,
        crate::interface::interface_manager::fn_00715c60(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_0FB1),
            crate::word_as(height)
        )
    );
    let image_slot = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_5280,
        crate::interface::methods::startmenu_address_of_offset_2(e, crate::word_as(tile))
    );
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_8660,
        crate::ai::methods::vats_get_step_2(e, crate::word_as(image_slot))
    ) == 0
    {
        let alpha_map = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_1B8))
        );
        let image_slot = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007d_5280,
            crate::interface::methods::startmenu_address_of_offset_2(e, crate::word_as(tile))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0077_00b0,
            crate::dispatch::forward::ni_pointer_forward_to_member(
                e,
                crate::word_as(image_slot),
                crate::word_as(alpha_map)
            )
        );
    }
    true
}

// Typed from 007e8ed0
pub fn tutorial_menu_set_page(e: &mut Engine, this: Ptr, mut page: u32) {
    const I_NUM_PAGES: u32 = 0x4c;
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_8: u32 = 8;
    const I_CURRENT_PAGE: u32 = 0x48;
    const PAGE_FORMAT: u32 = 0x0107_3b14;
    const ARGUMENT: u32 = 0x3c;
    const TRAIT_STRING: i32 = 0xfc4;
    const P_HELP_MANUAL: u32 = 0x50;
    const ARGUMENT_2: u32 = 0x12;
    const END_OF_MANUAL: u32 = 0x0107_7bc8;
    const TYPE_FORM: u32 = 0x0118_3028;
    const TYPE_MESSAGE: u32 = 0x0118_6130;
    let page_count = e.mem.u32(this.byte_add(I_NUM_PAGES).addr());
    if page >= page_count {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let text = frame.addr() + FIELD_8;
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
        );
        e.mem.set_u32(this.byte_add(I_CURRENT_PAGE).addr(), page);
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, PAGE_FORMAT, page.wrapping_add(1), page_count]); words text, PAGE_FORMAT, page.wrapping_add(1), page_count);
        let c_str = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, text)
        );
        let tile = e.mem.u32(this.addr() + ARGUMENT);
        component_set_string(e, tile, TRAIT_STRING, c_str);
        let mut node = e.mem.u32(this.byte_add(P_HELP_MANUAL).addr());
        while node != 0 {
            let steps_left = page;
            page = page.wrapping_sub(1);
            if steps_left == 0 {
                break;
            }
            node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, node)
            );
        }
        if node == 0 {
            e.call(0x005b_5e40, &args![ARGUMENT_2, END_OF_MANUAL, page]);
        } else {
            let item = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            let form = e.mem.u32(item);
            let message = e
                .call(
                    0x00ec_43fb,
                    &args![form, 0i32, TYPE_FORM, TYPE_MESSAGE, 0i32],
                )
                .u32();
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_9060,
                crate::interface::streams::tutorial_menu_set_title_and_text(
                    e,
                    crate::word_as(this),
                    crate::word_as(message)
                ); inline);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007e_9010,
                crate::interface::components::tutorial_menu_update_prev_next(
                    e,
                    crate::word_as(this)
                )
            );
        }
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

// Typed from 007f0360
pub fn vatsmenu_query_setting_string(e: &mut Engine, index: u32) -> u32 {
    const SETTING_TABLE: u32 = 0x0118_3aa0;
    const STRIDE: u32 = 4;
    let setting = e
        .mem
        .u32(SETTING_TABLE.wrapping_add(index.wrapping_mul(STRIDE)));
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
}

// Typed from 007f3b40
pub fn vatsmenu_update_vats_menu(e: &mut Engine, limb: u32) {
    const VATS_MENU: u32 = 0x011d_b0d4;
    const TARGET_REFERENCE: u32 = 0x011f_21cc;
    const FIELD_20: u32 = 0x20;
    const FIELD_100: u32 = 0x100;
    let menu = e.mem.u32(VATS_MENU);
    if menu == 0 {
        return;
    }
    let reference = e.mem.u32(TARGET_REFERENCE);
    let mut node = component_target_parts(e, Ptr::<()>::new(menu), reference);
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        if (component_node_item(e, node) != 0)
            && ({
                let part = component_node_item(e, node);
                e.mem.u32(part + FIELD_20) == limb
            })
        {
            let part = component_node_item(e, node);
            let menu = e.mem.u32(VATS_MENU);
            e.mem.set_u32(menu + FIELD_100, part);
            return;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 007f3cf0
pub fn vats_menu_get_target_part(e: &mut Engine, this: Ptr) -> u32 {
    const TARGET_REFERENCE: u32 = 0x011f_21cc;
    const FIELD_100: u32 = 0x100;
    let reference = e.mem.u32(TARGET_REFERENCE);
    let mut node = component_target_parts(e, this, reference);
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        if component_node_item(e, node) == (e.mem.u32(this.addr() + FIELD_100)) {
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

// Typed from 007f3d60
pub fn vats_menu_find_target_part(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const TARGET_REFERENCE: u32 = 0x011f_21cc;
    const SLOT: u32 = 0x100;
    const STEP: u32 = 8;
    let reference = e.mem.u32(TARGET_REFERENCE);
    if !e.vcall(reference, SLOT, &args![]).bool() {
        return 0;
    }
    let reference = e.mem.u32(TARGET_REFERENCE);
    let target = e
        .inline_helper()
        .call(0x007f_3c90, &args![this, reference])
        .u32();
    let node = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, target)
    );
    let item = e.mem.u32(node);
    if item == 0 {
        return 0;
    }
    let mut node = item.wrapping_add(STEP);
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let part = component_node_item(e, node);
        if component_part_value(e, this, part) == value {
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

// Typed from 0083e110
pub fn dialogmenu_get_step(e: &mut Engine, this: Ptr) -> bool {
    const STEP: u32 = 0x20;
    let cursor = this.addr().wrapping_add(STEP);
    if e.mem.u32(cursor) != 0 {
        let next = {
            let node = e.mem.u32(cursor);
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, node)
            )
        };
        e.mem.set_u32(cursor, next);
    }
    let node = e.mem.u32(cursor);
    (node != 0) && (component_node_item(e, node) != 0)
}

fn selected_object(
    e: &mut Engine,
    option: u32,
    read_selection: fn(&mut Engine, Ptr) -> u32,
) -> bool {
    use engine_core::typed::leaf;
    if option == 0
        || engine_core::typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, option)) == 0
    {
        return false;
    }
    let menu = e.mem.u32(0x011d_a634);
    if menu == 0 {
        return false;
    }
    let npc = e.mem.u32(menu + 0xd8);
    if npc == 0 {
        return false;
    }
    let selected = read_selection(e, Ptr::new(npc));
    selected == engine_core::typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, option))
}

// Typed from 007ad7f0
pub fn selected_race(e: &mut Engine, option: u32) -> bool {
    selected_object(e, option, |e, npc| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(e, npc)
        )
    })
}

// Typed from 007ad860
pub fn selected_hair(e: &mut Engine, option: u32) -> bool {
    selected_object(e, option, |e, npc| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_3b50,
            crate::forms::components::tesnpc_query_get_sex(e, npc)
        )
        .addr()
    })
}

// Typed from 007ad8d0
pub fn selected_eyes(e: &mut Engine, option: u32) -> bool {
    selected_object(e, option, |e, npc| {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0060_2150,
            crate::ai::actor_frame::process_animation(e, npc)
        )
    })
}
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007a_d7f0,selected_race(u32)->bool),
        entry!(0x007a_d860,selected_hair(u32)->bool),
        entry!(0x007a_d8d0,selected_eyes(u32)->bool),
        entry!(0x0071_5ec0, interface_manager_toggle_safe_zone(Ptr, i32)),
        entry!(0x0071_6450, interfacemanager_clear(Ptr)),
        entry!(0x0071_65d0, interface_manager_clear_timer(u32)),
        entry!(0x0071_6660, interfacemanager_query_get_manager(u32) -> f32),
        entry!(0x0075_8fe0, computersmenu_query_setting_string(Ptr) -> u32),
        entry!(0x0075_d510, containermenu_test_player_test(Ptr, u32, u32, u32) -> bool),
        entry!(0x0076_ab40, hacking_menu_update_cursor_pos(Ptr)),
        entry!(0x0077_36d0, hud_main_menu_display_quest_reminder(Ptr)),
        entry!(0x0077_5920, hudmainmenu_invoke_offset(Ptr)),
        entry!(0x0078_7850, levelupmenu_invoke_offset(Ptr, u8)),
        entry!(0x0078_78d0, levelupmenu_query_offset(Ptr) -> u32),
        entry!(0x0078_a260, loadingmenu_query_setting_table(u32) -> u32),
        entry!(0x0078_aa90, loadingmenu_clear(Ptr) -> bool),
        entry!(0x0078_ab20, loadingmenu_test_form_type(Ptr, u32) -> bool),
        entry!(0x0078_d5a0, loading_menu_get_player_level_progress() -> f32),
        entry!(0x007a_22d0, list_box_get_tile_for(Ptr, Ptr) -> Ptr),
        entry!(0x007a_f300, racesexmenu_invoke_option_list_clear(Ptr)),
        entry!(0x007a_f450, racesexmenu_invoke_option_list_clear_2(Ptr)),
        entry!(0x007b_25a0, racesexmenu_clear(Ptr)),
        entry!(0x007b_4410, racesexmenu_update_gamepad_in_use(Ptr)),
        entry!(0x007c_5fc0, special_book_menu_create_ov2(u32)),
        entry!(0x007d_0550, startmenu_read_global()),
        entry!(0x007d_1d00, startmenu_get_float_table(i32) -> f32),
        entry!(0x007d_4b40, start_menu_populate_save_load_list_box(Ptr)),
        entry!(0x007d_51a0, start_menu_set_save_game_screenshot(Ptr, u32) -> bool),
        entry!(0x007e_8ed0, tutorial_menu_set_page(Ptr, u32)),
        entry!(0x007f_0360, vatsmenu_query_setting_string(u32) -> u32),
        entry!(0x007f_3b40, vatsmenu_update_vats_menu(u32)),
        entry!(0x007f_3cf0, vats_menu_get_target_part(Ptr) -> u32),
        entry!(0x007f_3d60, vats_menu_find_target_part(Ptr, u32) -> u32),
        entry!(0x0083_e110, dialogmenu_get_step(Ptr) -> bool),
    ]
}
