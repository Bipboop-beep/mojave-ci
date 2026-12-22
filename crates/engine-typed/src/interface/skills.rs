//! Skill tagging and selection during character creation.
use super::{control, map_menu_p3::is_true, menu_manager_p2 as list, FAMILY};
use crate::{ai, dispatch, scripts};
use engine_core::prelude::*;

const MENU: u32 = 0x011d_920c;
const TAGGED: u32 = 0x011d_9220;
const BONUS: u32 = 0x011d_9224;
const SELECTED: u32 = 0x011d_92ac;
const CURRENT_POINTS: u32 = 0x48;
const ONLY_ADD: u32 = 0x54;

fn class_skill(e: &mut Engine, skill: u32) -> bool {
    let player = e.global::<u32>(0x011d_ea3c);
    let class = typed_call!(
        ai::FAMILY,
        0x0088_4350,
        ai::actor_core_packages::class(e, Ptr::new(player))
    );
    typed_call!(
        scripts::FAMILY,
        0x005a_5f40,
        scripts::conditions_p2b::fn_005a5f40(e, Ptr::new(class), skill)
    )
}

// Typed from 007543c0
pub fn reset_skill(e: &mut Engine, tile: u32, skill: u32) {
    let tagged = e.global::<i32>(TAGGED);
    if is_true(e, tile, tagged) {
        let menu = e.global::<u32>(MENU);
        if e.mem.u8(menu + ONLY_ADD) != 0 && class_skill(e, skill) {
            // The class lookup may change the active menu or its mode.
            let menu = e.global::<u32>(MENU);
            if e.mem.u8(menu + ONLY_ADD) == 0 {
                let spent = e.mem.u32(menu + CURRENT_POINTS);
                e.mem.set_u32(menu + CURRENT_POINTS, spent.wrapping_add(1));
            }
        } else {
            let tag = e.global::<i32>(TAGGED);
            list::tile_set_int(e, tile, tag, 0);
            let bonus = e.global::<i32>(BONUS);
            list::tile_set_float(e, tile, bonus, 0.0);
        }
    }
    let menu = Ptr::new(e.global::<u32>(MENU));
    typed_call!(
        FAMILY,
        0x0075_45a0,
        control::char_gen_menu_set_display_string(e, menu, tile); inline
    );
}

// Typed from 00754a00
pub fn select_skill(e: &mut Engine, items: Ptr, tile: u32, mode: i32) -> bool {
    if !typed_call!(
        FAMILY,
        0x0072_4430,
        list::list_box_actor_value_is_enabled(e, items)
    ) || tile == 0
        || !typed_call!(FAMILY, 0x0072_42f0, list::fn_007242f0(e, items, tile))
    {
        return false;
    }
    let id = list::static_trait(e, 0x011d_92b0, 1, SELECTED, 0x0107_1b64);
    let selected = is_true(e, tile, id);
    let desired = match mode {
        0 => true,
        1 => false,
        2 => !selected,
        _ => return false,
    };
    if desired == selected {
        return false;
    }
    let id = e.global::<i32>(SELECTED);
    list::tile_set_int(e, tile, id, i32::from(desired));
    true
}

const ITEM_KIND: u32 = 0x28;
const ITEM_LIST: u32 = 0x58;

fn point_format(e: &Engine, menu: Ptr, table: u32) -> u32 {
    let kind = e.mem.u32(menu.addr() + ITEM_KIND);
    e.mem.u32(table.wrapping_add(kind.wrapping_mul(4)))
}

// Typed from 00753d20
pub fn update_points(e: &mut Engine, menu: Ptr) {
    use crate::crt::{self, game_wrappers};
    e.with_stack(0xa0, |e, frame| {
        // Both pairs are indexed relative to the original local frame, including out-of-range kinds.
        let base = frame.addr();
        for (offset, setting) in [
            (16, 0x011d_390c),
            (20, 0x011d_4138),
            (4, 0x011d_4de0),
            (8, 0x011d_3888),
        ] {
            let text = super::components::component_setting_string(e, setting);
            e.mem.set_u32(base + offset, text);
        }
        let current = e.mem.i32(menu.addr() + CURRENT_POINTS);
        let maximum = e.mem.i32(menu.addr() + 0x4c);
        let remaining = maximum.wrapping_sub(current);
        let buffer = base + 24;
        let format = point_format(e, menu, base + 16);
        typed_call!(
            crt::FAMILY,
            0x0040_6d00,
            game_wrappers::sprintf_s(e, &args![buffer, 128u32, format, current, maximum]); words
            buffer,
            128u32,
            format,
            current,
            maximum
);
        let counter = e.mem.u32(menu.addr() + 0x2c);
        control::component_set_string(e, counter, 0xfc4, buffer);
        if remaining != 0 {
            let format = point_format(e, menu, base + 4);
            typed_call!(
                crt::FAMILY,
                0x0040_6d00,
                game_wrappers::sprintf_s(e, &args![buffer, 128u32, format, remaining]); words
                buffer,
                128u32,
                format,
                remaining
);
            if remaining != 1 {
                typed_call!(
                    crt::FAMILY,
                    0x0040_6d50,
                    game_wrappers::strcat_s(e, Ptr::new(buffer), 128u32, Ptr::new(0x0101_2018))
);
            }
            let tile = e.mem.u32(menu.addr() + 0x3c);
            control::component_set_string(e, tile, 0xfc4, buffer);
        }
        let tile = e.mem.u32(menu.addr() + 0x3c);
        list::tile_set_int(e, tile, 0xfa3, i32::from(remaining != 0));
    });
}

fn highlight(e: &mut Engine, menu: Ptr) -> u32 {
    e.vcall(menu.addr() + ITEM_LIST, 4, &[]).u32()
}

// Typed from 00754150
pub fn gamepad(e: &mut Engine, menu: Ptr, button: i32, _amount: u32) -> bool {
    use dispatch::tile_graph;
    let kind = menu.addr() + ITEM_KIND;
    match button {
        3 | 4 => {
            if e.mem.u32(kind) != 0 || highlight(e, menu) == 0 {
                return false;
            }
            let id = if button == 4 { 10i32 } else { 11 };
            let item = Ptr::new(highlight(e, menu));
            let child = typed_call!(
                dispatch::FAMILY,
                0x00a0_3eb0,
                tile_graph::get_child_by_id(e, item, id)
            );
            if !child.is_null() && is_true(e, child.addr(), 0xfa3) {
                typed_call!(
                    dispatch::FAMILY,
                    0x00a0_b110,
                    tile_graph::play_tile_sound(e, child, 0xfcbi32)
                );
                e.vcall(menu.addr(), 12, &args![id, child]);
            }
            true
        }
        9 if e.mem.u32(kind) == 1 && highlight(e, menu) != 0 => {
            let item = highlight(e, menu);
            e.vcall(menu.addr(), 12, &args![9u32, item]);
            true
        }
        9 | 10 if e.mem.u32(kind) == 0 => e
            .vcall(menu.addr(), 0x38, &args![button - 6, 1.0f32])
            .bool(),
        _ => false,
    }
}

fn display_points(e: &mut Engine, menu: Ptr) {
    use engine_core::typed::leaf;
    let points = e.mem.i32(menu.addr() + CURRENT_POINTS);
    let id = e.global::<i32>(0x011d_9218);
    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
    list::tile_set_int(e, tile, id, points);
}

fn change_points(e: &mut Engine, menu: Ptr, step: i32) {
    let field = menu.addr() + CURRENT_POINTS;
    e.mem.set_i32(field, e.mem.i32(field).wrapping_add(step));
    display_points(e, menu);
}

fn selection(e: &mut Engine, items: Ptr, tile: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0075_4950,
        super::components::list_box_actor_value_is_selected(e, items, tile)
    )
}

fn parent(e: &mut Engine, tile: u32) -> u32 {
    use engine_core::typed::leaf;
    typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile))
}

fn choose_skill(e: &mut Engine, menu: Ptr, items: Ptr, tile: u32) -> bool {
    let skill = typed_call!(
        FAMILY,
        0x007e_1110,
        super::stats_menu::fn_007e1110(e, items, tile)
    );
    let selected = selection(e, items, tile);
    if selected {
        if e.mem.u8(menu.addr() + ONLY_ADD) != 0 && class_skill(e, skill) {
            return false;
        }
    } else if e.mem.i32(menu.addr() + CURRENT_POINTS) >= e.mem.i32(menu.addr() + 0x4c) {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0075_4930,
        super::operations::chargenmenu_invoke_argument_3(e, items, tile)
    );
    let bonus = if selection(e, items, tile) {
        x87_quiet_bits(control::component_setting_float(e, 0x011c_cf5c).to_bits())
    } else {
        0
    };
    let id = e.global::<u32>(BONUS);
    control::component_set_float_bits(e, tile, id, bonus);
    typed_call!(
        FAMILY,
        0x0070_6f30,
        super::interface_cpp_p2::interface_play_menu_sound(e, 3u32)
    );
    change_points(e, menu, if selected { -1 } else { 1 });
    true
}

fn adjust_attribute(e: &mut Engine, menu: Ptr, items: Ptr, tile: u32, step: i32) -> u32 {
    let item = parent(e, tile);
    typed_call!(
        FAMILY,
        0x007e_1110,
        super::stats_menu::fn_007e1110(e, items, item)
    );
    change_points(e, menu, step);
    let id = e.global::<i32>(BONUS);
    let item = parent(e, tile);
    let amount = typed_call!(
        dispatch::FAMILY,
        0x00a0_11b0,
        dispatch::tile::get_float(e, Ptr::new(item), id); registers
        item,
        id
    )
    .f64();
    let bits = x87_store32(x87_add(amount, f64::from(step)));
    let id = e.global::<u32>(BONUS);
    let item = parent(e, tile);
    control::component_set_float_bits(e, item, id, x87_quiet_bits(bits));
    parent(e, tile)
}

fn reset_points(e: &mut Engine, menu: Ptr, items: Ptr) {
    let field = menu.addr() + CURRENT_POINTS;
    let before = e.mem.i32(field);
    e.mem.set_u32(field, 0);
    // A callback can change the category before the next test.
    for (category, callback) in [(0, 0x0075_4330u32), (1, 0x0075_43c0u32)] {
        if e.mem.u32(menu.addr() + ITEM_KIND) == category {
            typed_call!(
                FAMILY,
                0x0073_14c0,
                super::barter_menu::fn_007314c0(e, items.cast(), callback, 0i32, i32::MAX)
            );
        }
    }
    display_points(e, menu);
    typed_call!(FAMILY, 0x0075_3d20, update_points(e, menu); inline);
    if before != e.mem.i32(field) {
        typed_call!(
            FAMILY,
            0x0070_6f30,
            super::interface_cpp_p2::interface_play_menu_sound(e, 1u32)
        );
    }
}

// Typed from 00753ea0
pub fn click(e: &mut Engine, menu: Ptr, id: i32, tile: u32) {
    let items = menu.byte_add(ITEM_LIST);
    let item = match id {
        5 => return reset_points(e, menu, items),
        6 => {
            return typed_call!(
                FAMILY,
                0x0075_37b0,
                control::char_gen_menu_close(e); inline
            )
        }
        9 if choose_skill(e, menu, items, tile) => tile,
        10 | 11 => adjust_attribute(e, menu, items, tile, if id == 10 { -1 } else { 1 }),
        _ => return,
    };
    typed_call!(
        FAMILY,
        0x0075_45a0,
        control::char_gen_menu_set_display_string(e, menu, item); inline
    );
    typed_call!(FAMILY, 0x0075_3d20, update_points(e, menu); inline);
}
fn skill_name(e: &mut Engine, skill: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0066_e950,
        crate::forms::actorvalue::actor_value_get_actor_value_name(e, skill)
    )
}

fn base_value(e: &mut Engine, tile: u32, bits: u32) {
    let id = e.global::<u32>(0x011d_9210);
    control::component_set_float_bits(e, tile, id, x87_quiet_bits(bits));
}

fn show_tag(e: &mut Engine, menu: Ptr, tile: u32, base: u32) {
    let bonus = control::component_setting_float(e, 0x011c_cf5c);
    let lowered = x87_store32(x87_sub(x87_m32(base), x87_m32(bonus.to_bits())));
    base_value(e, tile, lowered);
    if e.mem.u8(menu.addr() + 0x55) == 0 {
        return;
    }
    let id = e.global::<i32>(TAGGED);
    list::tile_set_int(e, tile, id, 1);
    let bonus = control::component_setting_float(e, 0x011c_cf5c);
    let added = e.global::<u32>(BONUS);
    control::component_set_float_bits(e, tile, added, x87_quiet_bits(bonus.to_bits()));
    if e.mem.u8(menu.addr() + ONLY_ADD) == 0 {
        let field = menu.addr() + CURRENT_POINTS;
        e.mem.set_u32(field, e.mem.u32(field).wrapping_add(1));
    }
}

fn add_skill(e: &mut Engine, menu: Ptr, skill: u32) {
    let name = skill_name(e, skill);
    let items = menu.byte_add(ITEM_LIST);
    let tile = typed_call!(
        FAMILY,
        0x0075_4690,
        super::menu_navigation::list_box_actor_value_add_item(e, items, skill, name, 0u32, 0u32); inline
    );
    let player = e.global::<u32>(0x011d_ea3c);
    let points = e
        .vcall(player.wrapping_add(0xa4), 0x1c, &args![skill])
        .i32();
    let base = x87_store32(f64::from(points));
    let name = skill_name(e, skill);
    typed_call!(
        FAMILY,
        0x0070_7e10,
        super::interface_cpp_p2::fn_00707e10(e, tile, name)
    );
    list::tile_set_int(e, tile, 0xfaa, 9);
    base_value(e, tile, base);
    if class_skill(e, skill) {
        show_tag(e, menu, tile, base);
    }
    typed_call!(
        FAMILY,
        0x0075_45a0,
        control::char_gen_menu_set_display_string(e, menu, tile); inline
    );
}

// Typed from 00753b10
pub fn init_skills(e: &mut Engine, menu: Ptr) {
    use crate::{forms, magic};
    let items = menu.byte_add(ITEM_LIST);
    let container = e.mem.u32(menu.addr() + 0x30);
    typed_call!(
        FAMILY,
        0x0075_a0d0,
        super::methods::list_box_unsigned_int_initialize(e, items, container, 0x0107_1ca0u32)
    );
    let height = x87_quiet_bits(e.global::<u32>(0x0102_243c));
    let container = e.mem.u32(menu.addr() + 0x30);
    control::component_set_float_bits(e, container, 0xfa2, height);
    let class = e.vcall(menu.addr(), 0x34, &[]).u32();
    let tutorial = Ptr::new(super::interface_cpp::current_manager(e).wrapping_add(0x4d4));
    typed_call!(
        FAMILY,
        0x0071_8630,
        super::menu_navigation::tutorial_manager_show_message(e, tutorial, 14i32, class, 500u32)
    );
    let mut index = 0u32;
    while index
        < typed_call!(
            forms::FAMILY,
            0x0066_ecf0,
            forms::actorvalue::actor_value_get_section_count(e, 2u32)
        )
    {
        let at = index & 0xff;
        let skill = typed_call!(
            forms::FAMILY,
            0x0066_ec10,
            forms::actorvalue::actor_value_to_actor_value(e, 2u32, crate::word_as(at)); words
            2u32,
            at
        );
        if !typed_call!(
            magic::FAMILY,
            0x0040_6d70,
            magic::effect_item_list::value_has_flag(e, skill, 0x2000u32)
        ) {
            add_skill(e, menu, crate::crt::unsigned(skill));
        }
        index = index.wrapping_add(1);
    }
    e.vcall(items.addr(), 0x20, &args![0x007d_a270u32]);
}
fn active_menu(e: &Engine) -> Ptr {
    Ptr::new(e.global::<u32>(MENU))
}

fn menu_tile(e: &mut Engine) -> u32 {
    use engine_core::typed::leaf;
    let menu = active_menu(e);
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu))
}

fn show_help(e: &mut Engine) {
    use crate::forms::{self, actorvalue};
    let items = active_menu(e).addr().wrapping_add(ITEM_LIST);
    let highlighted = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x007d_6e90,
        crate::dispatch::unplaced_a_011::vcall_slot_14_zero_zero(e, crate::word_as(items))
    );
    let items = Ptr::new(active_menu(e).addr().wrapping_add(ITEM_LIST));
    let value = typed_call!(
        FAMILY,
        0x007e_1110,
        super::stats_menu::fn_007e1110(e, items, highlighted)
    );
    let icon = typed_call!(
        forms::FAMILY,
        0x0066_e9f0,
        actorvalue::actor_value_get_actor_value_icon(e, value)
    );
    let tile = e.mem.u32(active_menu(e).addr() + 0x34);
    control::component_set_string(e, tile, 0xfcc, icon);
    let desc = typed_call!(
        forms::FAMILY,
        0x0066_e9b0,
        actorvalue::actor_value_get_actor_value_desc(e, value)
    );
    let tile = e.mem.u32(active_menu(e).addr() + 0x38);
    control::component_set_string(e, tile, 0xfc4, desc);
    for offset in [0x34, 0x38] {
        let tile = e.mem.u32(active_menu(e).addr() + offset);
        list::tile_set_int(e, tile, 0xfa3, 1);
    }
}

fn configure(e: &mut Engine, kind: i32, maximum: i32, only: u8, show: u8) {
    let menu = active_menu(e).addr();
    e.mem.set_i32(menu + 0x4c, maximum);
    e.mem.set_i32(menu + ITEM_KIND, kind);
    e.mem.set_u8(menu + 0x55, show);
    e.mem.set_u8(menu + ONLY_ADD, only);
    let id = list::trait_by_name(e, 0x0107_1bfc);
    let tile = menu_tile(e);
    list::tile_set_int(e, tile, id, i32::from(only));
    for (setting, offset) in [(0x011d_33d8, 0x40), (0x011d_35c4, 0x44)] {
        let title = super::components::component_setting_string(e, setting);
        let tile = e.mem.u32(active_menu(e).addr() + offset);
        control::component_set_string(e, tile, 0xfc4, title);
    }
    let menu = active_menu(e);
    if kind == 0 {
        typed_call!(
            FAMILY,
            0x0075_39a0,
            super::menu_navigation::char_gen_menu_init_attribute_list(e, menu)
        );
    } else {
        typed_call!(FAMILY, 0x0075_3b10, init_skills(e, menu); inline);
    }
    let menu = active_menu(e);
    display_points(e, menu);
    let maximum = e.mem.i32(active_menu(e).addr() + 0x4c);
    let id = e.global::<i32>(0x011d_921c);
    let tile = menu_tile(e);
    list::tile_set_int(e, tile, id, maximum);
    let menu = active_menu(e);
    typed_call!(FAMILY, 0x0075_3d20, update_points(e, menu); inline);
    show_help(e);
}

// Typed from 00753420
pub fn create(e: &mut Engine, kind: i32, maximum: i32, only: u8, show: u8) -> u32 {
    use dispatch::{menu_archive, tile_graph};
    let old = typed_call!(
        dispatch::FAMILY,
        0x00a0_9030,
        tile_graph::get_menu_by_class(e, 0x418i32)
    );
    let interface = super::interface_cpp::current_manager(e);
    if maximum <= 0 || !(0..=1).contains(&kind) {
        return 0;
    }
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let (root, menu) = super::book::read_menu(e, interface, 0x0107_1c5c);
    e.set_global(MENU, menu.addr());
    if menu.is_null() {
        return 0;
    }
    let class = e.vcall(menu.addr(), 0x34, &[]).u32();
    if class
        != typed_call!(
            FAMILY,
            0x0075_3760,
            super::fields::chargenmenu_return_constant(e)
        )
    {
        if !active_menu(e).is_null() && menu_tile(e) != 0 {
            let menu = active_menu(e);
            e.vcall(menu.addr(), 0, &args![1u32]);
        }
        return 0;
    }
    let menu = active_menu(e);
    typed_call!(
        dispatch::FAMILY,
        0x00a1_dc70,
        menu_archive::set_tile(e, menu.cast(), root.cast(), false)
    );
    let menu = active_menu(e);
    if !typed_call!(
        FAMILY,
        0x0075_3770,
        super::character_menus::character_tiles_ready(e, menu); inline
    ) {
        e.call(0x005b_5e40, &args![0x0107_1c08u32]);
        return 0;
    }
    if super::book::uses_depth(e, root) {
        let depth = typed_call!(
            dispatch::FAMILY,
            0x00a0_1530,
            tile_graph::get_maximum_depth(e); registers
        )
        .f64();
        control::component_set_float_bits(e, root.addr(), 0xfad, x87_store32(depth));
    }
    configure(e, kind, maximum, only, show);
    let menu = active_menu(e);
    if menu.is_null() {
        return 0;
    }
    typed_call!(
        dispatch::FAMILY,
        0x00a1_dc20,
        menu_archive::prepare_visibility(e, menu.cast(), false)
    );
    root.addr()
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0075_3420,create(i32,i32,u8,u8)->u32),
        entry!(0x0075_3b10, init_skills(Ptr)),
        entry!(0x0075_3ea0, click(Ptr, i32, u32)),
        entry!(0x0075_3d20, update_points(Ptr)),
        entry!(0x0075_4150,gamepad(Ptr,i32,u32)->bool),
        entry!(0x0075_43c0, reset_skill(u32, u32)),
        entry!(0x0075_4a00,select_skill(Ptr,u32,i32)->bool),
    ]
}
