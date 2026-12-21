//! Leaving the credits and offering to load a matching save.
use super::{components::component_setting_string as setting, FAMILY};
use crate::{cell_refs, dispatch, forms, save};
use engine_core::prelude::*;

const START: u32 = 0x011d_aac0;
const SAVES: u32 = 0x011d_e134;
const OFFERED: u32 = 0x011d_9474;
const END_GAME: u32 = 0x4000_0000;

fn word(e: &mut Engine, at: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at))
}

fn save_name(e: &mut Engine) -> u32 {
    let manager = e.global::<u32>(SAVES);
    word(e, manager.wrapping_add(0x30))
}

fn matches_save(e: &mut Engine, entry: u32) -> bool {
    e.set_global(OFFERED, entry);
    if typed_call!(
        save::FAMILY,
        0x0084_6b10,
        save::save_file::fn_00846b10(e, Ptr::new(entry))
    ) == 0
    {
        return false;
    }
    let file = Ptr::new(e.global::<u32>(OFFERED));
    if typed_call!(
        FAMILY,
        0x0075_f8c0,
        super::lifecycle::creditsmenu_query_entry_load_data(e, file)
    ) == 0
    {
        return false;
    }
    let file = e.global::<u32>(OFFERED);
    let part = word(e, file);
    let name = save_name(e);
    typed_call!(
        forms::FAMILY,
        0x004b_75a0,
        forms::component_queries::bs_stristr(e, Ptr::new(name), Ptr::new(part))
    ) != 0
}

fn find_save(e: &mut Engine) -> bool {
    let name = save_name(e);
    if typed_call!(
        forms::FAMILY,
        0x0044_a670,
        forms::debug_string::text_length(e, name)
    ) == 0
    {
        return false;
    }
    let manager = Ptr::new(e.global::<u32>(SAVES));
    typed_call!(
        save::FAMILY,
        0x0085_1330,
        save::manager_ops::fn_00851330(e, manager)
    );
    let manager = e.global::<u32>(SAVES);
    if manager == 0 || word(e, manager) == 0 {
        return false;
    }
    let manager = e.global::<u32>(SAVES);
    let mut node = word(e, manager);
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(item);
        if matches_save(e, entry) {
            return true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

// Typed from 0075f750
pub fn close(e: &mut Engine) {
    let audio = Ptr::new(e.global::<u32>(0x011c_3f3c));
    typed_call!(
        forms::FAMILY,
        0x0046_dce0,
        forms::fields::tesdatahandler_write_f32_at_24(e, audio, 0.0)
    );
    let start = Ptr::new(e.global::<u32>(START));
    if typed_call!(
        cell_refs::FAMILY,
        0x004a_4080,
        cell_refs::methods::get_offset_2(e, start, END_GAME)
    ) && find_save(e)
    {
        let no = setting(e, 0x011d_3684);
        let yes = setting(e, 0x011d_34f8);
        let prompt = typed_call!(
            dispatch::FAMILY,
            0x004c_69f0,
            dispatch::forward::inventorychanges_forward_string_object_to_chars(
                e,
                Ptr::new(0x011d_39b4)
            )
        );
        typed_call!(
            FAMILY,
            0x0070_3e80,
            super::interface_cpp::fn_00703e80(
                e,
                &args![
                    prompt,
                    0u32,
                    0u32,
                    0x0076_1410u32,
                    0u32,
                    0x12u32,
                    0u32,
                    0u32,
                    yes,
                    no,
                    0u32
                ]
        ); words
                    prompt,
                    0u32,
                    0u32,
                    0x0076_1410u32,
                    0u32,
                    0x12u32,
                    0u32,
                    0u32,
                    yes,
                    no,
                    0u32
        );
        return;
    }
    let start = Ptr::new(e.global::<u32>(START));
    typed_call!(
        FAMILY,
        0x0075_f6f0,
        super::methods::creditsmenu_set_step(e, start, END_GAME, 0)
    );
    typed_call!(
        FAMILY,
        0x0075_f600,
        super::operations::creditsmenu_read_global(e)
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0075_f2a0,create()->bool),
        entry!(0x0075_f910, idle(Ptr)),
        entry!(0x0075_f750, close()),
    ]
}

use crate::game_update;
const FRAME: u32 = 0x011f_6394;

fn float_at_c(e: &mut Engine, object: u32) -> f64 {
    typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, Ptr::new(object)); registers
        object
    )
    .f64()
}

fn advance_background(e: &mut Engine, menu: Ptr) {
    let list = menu.byte_add(0x60);
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) == 0 {
        return;
    }
    let elapsed = float_at_c(e, FRAME);
    let timer = menu.byte_add(0x78).addr();
    let remaining = x87_store32(x87_sub(x87_m32(e.mem.u32(timer)), elapsed));
    e.mem.set_u32(timer, remaining);
    let counter = menu.byte_add(0x7c).addr();
    if x87_m32(remaining) < e.global::<f64>(0x0101_2060)
        && e.mem.u32(counter) < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list))
    {
        show_background(e, menu);
        let interval = x87_quiet_bits(e.mem.u32(menu.byte_add(0x74).addr()));
        e.mem.set_u32(timer, interval);
    }
}

fn scroll(e: &mut Engine, root_slot: u32) {
    let root = word(e, root_slot);
    let mut position = translation(e, root);
    let speed = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, 0x011d_94e4)
    );
    let rise = x87_mul(float_at_c(e, FRAME), x87_m32(e.mem.u32(speed)));
    position[2] = x87_store32(x87_add(rise, x87_m32(position[2])));
    move_node(e, position, |e| word(e, root_slot));
    let root = word(e, root_slot);
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, root));
    let radius = float_at_c(e, bound);
    let reach = x87_store32(x87_add(radius, radius));
    if x87_m32(reach) < x87_m32(position[2]) {
        typed_call!(FAMILY, 0x0075_f750, close(e); inline);
    }
}

// Typed from 0075f910
pub fn idle(e: &mut Engine, menu: Ptr) {
    const PAUSED: u32 = 0x011d_94fc;
    let holder = e.global::<u32>(0x011d_ea0c);
    let input = typed_call!(
        game_update::FAMILY,
        0x0087_7720,
        game_update::readers::controls(e, holder)
    );
    if typed_call!(
        FAMILY,
        0x0070_2680,
        super::interface_cpp::interface_is_menu_id_visible(e, 0x3e9, 0)
    ) != 0
    {
        for id in [0xfad, 0xfa3] {
            let click = e.mem.u32(menu.byte_add(0x28).addr());
            super::components::component_set_int(e, click, id, 0);
        }
        e.set_global(PAUSED, 1u8);
        return;
    }
    if e.global::<u8>(PAUSED) != 0 {
        e.set_global(PAUSED, 0u8);
        typed_call!(FAMILY, 0x0075_f750, close(e); inline);
    }
    if typed_call!(
        game_update::FAMILY,
        0x00a2_3a50,
        game_update::controls::mouse_state(e, input, 0, 1); registers
        input,
        0u32,
        1u32
    )
    .u32()
        != 0
        || typed_call!(
            game_update::FAMILY,
            0x00a2_4660,
            game_update::controls::control_state(e, input, 0x1c, 1)
        ) != 0
        || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7a40,
            crate::interface::interface_manager_p2::interface_manager_check_menu_button(
                e,
                crate::word_as(9u32),
                crate::word_as(1u32)
            )
        ))
        .u32()
            == 2
    {
        typed_call!(FAMILY, 0x0075_f750, close(e); inline);
    }
    let slot = menu.byte_add(0x30).addr();
    if word(e, slot) != 0 {
        advance_background(e, menu);
        scroll(e, slot);
    }
}
fn show_background(e: &mut Engine, menu: Ptr) {
    let list = menu.byte_add(0x60);
    let counter = menu.byte_add(0x7c).addr();
    let index = e.mem.u32(counter);
    e.mem.set_u32(counter, index.wrapping_add(1));
    let element = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, list, index)
    );
    let name = typed_call!(
        dispatch::FAMILY,
        0x0043_b1b0,
        dispatch::forward::modelloader_forward(e, Ptr::new(element))
    );
    let tile = Ptr::new(e.mem.u32(menu.byte_add(0x2c).addr()));
    typed_call!(
        dispatch::FAMILY,
        0x00a0_1350,
        dispatch::tile::set_string(e, tile, 0xfcc, Ptr::new(name), 1)
    );
}
fn translation(e: &mut Engine, node: u32) -> [u32; 3] {
    let root = Ptr::new(node);
    let point = typed_call!(
        cell_refs::FAMILY,
        0x0043_c490,
        cell_refs::fields::modelloader_member_address_at_58(e, root)
    );
    [0, 4, 8].map(|offset| e.mem.u32(point.byte_add(offset).addr()))
}
fn move_node(e: &mut Engine, position: [u32; 3], root: impl Fn(&mut Engine) -> u32) {
    e.with_stack(12, |e, temp| {
        for (offset, bits) in [0, 4, 8].into_iter().zip(position) {
            e.mem.set_u32(temp.byte_add(offset).addr(), bits);
        }
        let root = Ptr::new(root(e));
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(e, root, temp.cast())
        );
    });
    update_node(e, root);
}

pub(super) fn update_node(e: &mut Engine, root: impl FnOnce(&mut Engine) -> u32) {
    e.with_stack(12, |e, data| {
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, data.addr(), 0.0, 0, 0)
        );
        let root = Ptr::new(root(e));
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, root, data.addr())
        );
    });
}

fn start_backgrounds(e: &mut Engine, menu: Ptr) {
    let list = menu.byte_add(0x60);
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) != 0 {
        let total = f64::from(e.mem.u32(menu.byte_add(0x70).addr()));
        let root = Ptr::new(word(e, menu.byte_add(0x30).addr()));
        let point = typed_call!(
            cell_refs::FAMILY,
            0x0043_c490,
            cell_refs::fields::modelloader_member_address_at_58(e, root)
        );
        let distance = x87_sub(total, x87_m32(e.mem.u32(point.byte_add(8).addr())));
        let speed = typed_call!(
            game_update::FAMILY,
            0x0040_3e20,
            game_update::readers::setting_float(e, 0x011d_94e4)
        );
        let time = x87_div(distance, x87_m32(e.mem.u32(speed)));
        let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list));
        let interval = x87_store32(x87_div(time, f64::from(count)));
        e.mem.set_u32(menu.byte_add(0x74).addr(), interval);
        e.mem
            .set_u32(menu.byte_add(0x78).addr(), x87_quiet_bits(interval));
        show_background(e, menu);
    } else if e.global::<u8>(0x011d_947c) != 0
        || typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) == 0
    {
        let tile = e.mem.u32(menu.byte_add(0x2c).addr());
        if tile != 0 {
            super::components::component_set_int(e, tile, 0xfa9, 0);
        }
    }
}

fn shift_wide_screen(e: &mut Engine, menu: Ptr) {
    let width = typed_call!(
        cell_refs::FAMILY,
        0x004d_c200,
        cell_refs::fields::renderer_read_render_height(e)
    );
    let height = typed_call!(
        cell_refs::FAMILY,
        0x004d_c1f0,
        cell_refs::fields::renderer_read_render_width(e)
    );
    if x87_div(f64::from(width), f64::from(height)) == e.global::<f64>(0x0101_de30) {
        return;
    }
    let click = Ptr::new(e.mem.u32(menu.byte_add(0x28).addr()));
    let node = typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, click)
    );
    let mut position = translation(e, node);
    position[0] = x87_store32(x87_add(x87_m32(position[0]), e.global::<f64>(0x0107_23a8)));
    move_node(e, position, |_| node);
}

// Typed from 0075f2a0
pub fn create(e: &mut Engine) -> bool {
    use super::{book, interface_cpp};
    use dispatch::{menu_archive, tile_graph};
    let old = typed_call!(
        dispatch::FAMILY,
        0x00a0_9030,
        tile_graph::get_menu_by_class(e, 0x417)
    );
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let manager = interface_cpp::current_manager(e);
    let depth = x87_store32(
        typed_call!(
            dispatch::FAMILY,
            0x00a0_1530,
            tile_graph::get_maximum_depth(e); registers
        )
        .f64(),
    );
    let (tile, menu) = book::read_menu(e, manager, 0x0107_23fc);
    if menu.is_null() {
        return false;
    }
    if e.vcall(menu.addr(), 0x34, &[]).u32()
        != typed_call!(
            FAMILY,
            0x0075_f5f0,
            super::fields::creditsmenu_return_constant(e)
        )
    {
        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu)) != 0 {
            e.vcall(menu.addr(), 0, &args![1u32]);
        }
        return false;
    }
    let root = Ptr::new(book::cast(e, tile.addr(), 0x0119_f4cc, 0x0119_f49c));
    typed_call!(
        dispatch::FAMILY,
        0x00a1_dc70,
        menu_archive::set_tile(e, menu.cast(), root, false)
    );
    let credits = Ptr::new(book::cast(e, menu.addr(), 0x0119_f34c, 0x011a_0034));
    if !typed_call!(
        FAMILY,
        0x0073_af60,
        super::methods::bookmenu_address_of_p_text_tile(e, credits)
    ) {
        e.call(0x005b_5e40, &args![0x0107_23b0u32]);
        return false;
    }
    if book::uses_depth(e, tile) {
        typed_call!(
            dispatch::FAMILY,
            0x00a0_12d0,
            dispatch::tile::set_float(e, tile, 0xfad, f32::from_bits(depth), 1)
        );
    }
    let flag = typed_call!(
        FAMILY,
        0x0070_23a0,
        interface_cpp::fn_007023a0(e, manager); registers
        manager
    )
    .u8();
    super::components::component_set_int(e, tile.addr(), 0x1004, u32::from(flag));
    typed_call!(
        FAMILY,
        0x0075_fb90,
        super::credits_root::initialize(e, credits.cast()); inline
    );
    start_backgrounds(e, credits);
    shift_wide_screen(e, credits);
    true
}
