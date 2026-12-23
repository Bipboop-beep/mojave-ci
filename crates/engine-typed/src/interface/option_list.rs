//! Navigation and layout of character creation options.
use super::FAMILY;
use crate::crt::low_word;
use crate::native::to_float;
use crate::{dispatch, scene};
use engine_core::x87::x87_step;
use engine_core::{args, entry, typed::leaf, typed_call, AbiFn, Engine, Ptr};

fn visit_options(e: &mut Engine, list: u32, mut visit: impl FnMut(&mut Engine, u32)) {
    e.with_stack(4, |e, cursor| {
        let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
        e.mem.set_u32(cursor.addr(), first);
        while e.mem.u32(cursor.addr()) != 0 {
            let slot = typed_call!(
                scene::FAMILY,
                0x0057_cbe0,
                scene::frame::list_step(e, Ptr::new(list), cursor)
            );
            let item = e.mem.u32(slot);
            visit(e, item);
        }
    });
}

use super::map_menu_p3::get_float as trait_value;

fn template_id(e: &mut Engine, list: u32) -> u32 {
    let tile = e.mem.u32(list + 0x14);
    let id = f64::from(trait_value(e, tile, 0x1004));
    // FISTP writes the integer indefinite on overflow. Its low word is zero.
    let integer = engine_core::x87::fistp_chop64(id);
    super::bits(super::low_dword_signed(integer))
}

// Typed from 007b4050
pub fn connect_lists(e: &mut Engine, parent: u32, child: u32) {
    let forward = template_id(e, child);
    e.mem.set_u32(parent + 16, forward);
    let back = template_id(e, parent);
    e.mem.set_u32(child + 12, back);
}

// Typed from 007b40d0
pub fn refresh_selection(e: &mut Engine, list: u32) {
    if e.mem.u32(list + 28) != 0 {
        visit_options(e, list, |e, item| {
            let predicate = e.mem.u32(list + 28);
            if e.call(predicate, &args![item]).u8() == 0 {
                typed_call!(
                    FAMILY,
                    0x007b_4180,
                    super::components::racesexmenu_invoke_in_order(e, Ptr::new(item))
                );
            } else {
                typed_call!(
                    FAMILY,
                    0x007b_4140,
                    super::streams::racesexmenu_invoke_highlight_value(e, Ptr::new(item))
                );
            }
        });
    }
}

// Typed from 007b4530
pub fn scroll_options(e: &mut Engine, list: u32, lines: i32) {
    let stride = list + 24;
    if f64::from(e.mem.f32(stride)) <= e.mem.f64(0x0101_2060) {
        return;
    }
    visit_options(e, list, |e, item| {
        let tile = e.mem.u32(item);
        let y = trait_value(e, tile, 0xfa2);
        let offset = (x87_step(f64::from(lines)) * f64::from(e.mem.f32(stride))).value();
        let position = (x87_step(offset) + f64::from(y)).single();
        typed_call!(
            dispatch::FAMILY,
            0x00a0_12d0,
            dispatch::tile::set_float(e, Ptr::new(tile), 0xfa2, position, 1)
        );
    });
}

fn delete_option(e: &mut Engine, item: u32) {
    let widget = e.mem.u32(item);
    if widget != 0 {
        e.vcall(widget, 0, &args![1u32]);
    }
    if item != 0 {
        typed_call!(
            FAMILY,
            0x007b_3fa0,
            super::methods::trivial_deleting_destructor(e, item, 1)
        );
    }
}

// Typed from 007b45b0
pub fn clear_options(e: &mut Engine, list: u32) {
    visit_options(e, list, delete_option);
    typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(list)
        )
    );
    e.mem.set_u32(list + 32, 0);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007b_4650,add_option(Ptr,u32,u32,u32,u32)->Ptr),
        entry!(0x007b_3bb0,add_submenu(Ptr,u32,Ptr)->Ptr),
        entry!(0x007b_3dd0, remove_option(u32, u32)),
        entry!(0x007b_4260,navigate(u32,i32)->bool),
        entry!(0x007b_4050, connect_lists(u32, u32)),
        entry!(0x007b_40d0, refresh_selection(u32)),
        entry!(0x007b_4530, scroll_options(u32, i32)),
        entry!(0x007b_45b0, clear_options(u32)),
    ]
}

fn adjacent(e: &mut Engine, list: u32, up: bool) -> Option<u32> {
    use crate::multibound;
    let owner = Ptr::new(list);
    let at = typed_call!(
        dispatch::FAMILY,
        0x0049_c680,
        dispatch::refs::list_find(e, owner, Ptr::new(list + 32), 0)
    );
    let node = match (at, up) {
        (0, true) => typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list)),
        (0, false) => typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list)),
        (_, true) => engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007b_5300,
            crate::dispatch::unplaced_a_011::list_node_item(
                e,
                crate::word_as(list),
                crate::word_as(at)
            )
        ),
        (_, false) => typed_call!(
            multibound::FAMILY,
            0x007b_52d0,
            multibound::getters::next_position(e, owner, Ptr::new(at))
        ),
    };
    (node != 0).then(|| {
        typed_call!(
            multibound::FAMILY,
            0x0063_17a0,
            multibound::getters::item_address(e, owner, Ptr::new(node))
        )
    })
}

// Typed from 007b4260
pub fn navigate(e: &mut Engine, list: u32, button: i32) -> bool {
    let slot = match button {
        1 | 2 => adjacent(e, list, button == 1),
        15 => Some(typed_call!(
            FAMILY,
            0x0073_ac90,
            super::interface_ranges::fn_0073ac90(e, Ptr::new(list))
        )),
        16 => Some(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007b_5370,
            crate::dispatch::unplaced_a_011::list_tail_item_ptr(e, crate::word_as(list))
        )),
        _ => return false,
    };
    let focus = list + 32;
    if let Some(address) = slot {
        let item = e.mem.u32(address);
        e.mem.set_u32(focus, item);
    }
    let item = e.mem.u32(focus);
    if item != 0 && e.mem.u32(item) != 0 {
        // Scrolling can replace the highlighted option on every step.
        let direction = if matches!(button, 1 | 15) { 2u32 } else { 3u32 };
        for _ in 0..100 {
            let tile = e.mem.u32(e.mem.u32(focus));
            if engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_40a0, crate::dispatch::tile_graph::is_visible(e, crate::word_as(tile)); registers tile).u8() != 0 {
                break;
            }
            let menu = e.mem.u32(0x011d_a634);
            e.vcall(menu, 12, &args![direction, 0u32]);
        }
        let tile = e.mem.u32(e.mem.u32(focus));
        typed_call!(
            FAMILY,
            0x0070_6ff0,
            super::interface_cpp_p2::interface_set_current_focus_target(e, tile)
        );
    }
    slot.is_some()
}

fn next_item(e: &mut Engine, list: u32, cursor: u32) -> u32 {
    let slot = typed_call!(
        scene::FAMILY,
        0x0057_cbe0,
        scene::frame::list_step(e, Ptr::new(list), Ptr::new(cursor))
    );
    e.mem.u32(slot)
}

fn node_item(e: &mut Engine, list: u32, node: u32) -> u32 {
    let slot = typed_call!(
        crate::multibound::FAMILY,
        0x0063_17a0,
        crate::multibound::getters::item_address(e, Ptr::new(list), Ptr::new(node))
    );
    e.mem.u32(slot)
}

fn position_remaining(e: &mut Engine, list: u32, cursor: u32) {
    while e.mem.u32(cursor) != 0 {
        let at = e.mem.u32(cursor);
        let prior = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007b_5300,
            crate::dispatch::unplaced_a_011::list_node_item(
                e,
                crate::word_as(list),
                crate::word_as(at)
            )
        );
        let above = if prior == 0 {
            0
        } else {
            node_item(e, list, prior)
        };
        let item = next_item(e, list, cursor);
        let y = if above == 0 {
            let top = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_0940, crate::dispatch::tile_graph::add_user_trait(e, crate::word_as(0x0107_5b84u32), crate::word_as(u32::MAX)); registers 0x0107_5b84u32, u32::MAX).i32();
            let tile = e.mem.u32(item);
            let parent = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
            trait_value(e, parent, top)
        } else {
            let tile = e.mem.u32(above);
            let start = trait_value(e, tile, 0xfa2);
            let tile = e.mem.u32(above);
            let height = trait_value(e, tile, 0xfb0);
            to_float(f64::from(height) + f64::from(start))
        };
        let widget = e.mem.u32(item);
        typed_call!(
            dispatch::FAMILY,
            0x00a0_12d0,
            dispatch::tile::set_float(e, Ptr::new(widget), 0xfa2, y, 1)
        );
        let updated = e.mem.u32(item);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_4640, crate::dispatch::tile_graph::update_tile(e, crate::word_as(updated), crate::word_as(0u32)); words updated, 0u32);
    }
}

// Typed from 007b3dd0
pub fn remove_option(e: &mut Engine, list: u32, id: u32) {
    e.with_stack(8, |e, frame| {
        let cursor = frame.addr();
        let saved = cursor + 4;
        let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
        e.mem.set_u32(cursor, head);
        while e.mem.u32(cursor) != 0 {
            let item = next_item(e, list, cursor);
            e.mem.set_u32(saved, item);
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item)) != id {
                continue;
            }
            let item = e.mem.u32(saved);
            if e.mem.u32(list + 32) == item {
                let following = e.mem.u32(cursor);
                let replacement = if following == 0 {
                    let tail = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x007b_5370,
                        crate::dispatch::unplaced_a_011::list_tail_item_ptr(
                            e,
                            crate::word_as(list)
                        )
                    );
                    e.mem.u32(tail)
                } else {
                    node_item(e, list, following)
                };
                e.mem.set_u32(list + 32, replacement);
                let tile = e.mem.u32(e.mem.u32(list + 32));
                typed_call!(
                    FAMILY,
                    0x0070_6ff0,
                    super::interface_cpp_p2::interface_set_current_focus_target(e, tile)
                );
            }
            delete_option(e, item);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_c730,
                crate::cell_refs::reference_lifecycle::tesobjectrefr_update_frame_bytes_3(
                    e,
                    Ptr::new(list),
                    saved
                )
            );
            break;
        }
        position_remaining(e, list, cursor);
    });
}

fn insert_and_place(e: &mut Engine, list: Ptr, item: u32, before: u32) -> u32 {
    e.with_stack(8, |e, frame| {
        let cursor = frame.addr() + 4;
        e.mem.set_u32(frame.addr(), item);
        if before == 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004e_d8c0,
                crate::scene::unplaced_a_004::list_push_item(
                    e,
                    crate::word_as(list),
                    crate::word_as(frame)
                )
            );
        } else {
            typed_call!(
                crate::main_unit::FAMILY,
                0x007b_5330,
                crate::main_unit::methods::ni_t_pointer_list_base_insert_before(
                    e, list, before, frame
                )
            );
        }
        let at = typed_call!(
            dispatch::FAMILY,
            0x0049_c680,
            dispatch::refs::list_find(e, list, Ptr::new(frame.addr()), 0)
        );
        e.mem.set_u32(cursor, at);
        position_remaining(e, list.addr(), cursor);
        e.mem.u32(frame.addr())
    })
}

fn label(e: &mut Engine, item: u32, id: i32, text: u32) {
    let widget = Ptr::new(e.mem.u32(item));
    typed_call!(
        dispatch::FAMILY,
        0x00a0_1350,
        dispatch::tile::set_string(e, widget, id, Ptr::new(text), 1)
    );
}

// Typed from 007b4650
pub fn add_option(
    e: &mut Engine,
    list: Ptr,
    caption: u32,
    template: u32,
    id: u32,
    before: u32,
) -> Ptr {
    let menu = e.mem.u32(0x011d_a634);
    let base = list.addr();
    if caption == 0 || menu == 0 || e.mem.u32(menu + 120) == 0 || e.mem.u32(base + 20) == 0 {
        return Ptr::NULL;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 12)
    );
    let item = if block.is_null() {
        0
    } else {
        typed_call!(
            FAMILY,
            0x007b_4900,
            super::lifecycle::menu_option_construct(e, block.addr())
        )
    };
    let tile = e.mem.u32(base + 20);
    let number = f64::from(trait_value(e, tile, 0x1004));
    let index = low_word(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, number)
    )) as i32;
    e.mem.set_u32(item + 4, id);
    let menu = e.mem.u32(0x011d_a634);
    let root = e.mem.u32(menu + 120);
    let widget = e
        .call(0x00a1_ddb0, &args![menu, root, template, 0u32])
        .u32();
    e.mem.set_u32(item, widget);
    label(e, item, 0xfc4, caption);
    for (key, value) in [(0x1004, index), (0xfaf, 1)] {
        let tile = Ptr::new(e.mem.u32(item));
        typed_call!(
            dispatch::FAMILY,
            0x0070_0320,
            dispatch::tile::set_int(e, tile, key, value)
        );
    }
    let item = insert_and_place(e, list, item, before);
    let tile = e.mem.u32(item);
    let height = trait_value(e, tile, 0xfb0);
    let stride = engine_core::x87::x87_quiet(e.mem.f32(base + 24));
    let step = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, stride, height)
    );
    e.mem.set_f32(base + 24, step);
    if index < 4 && e.mem.u32(item + 4) < 4 {
        label(e, item, 0xfcb, 0x0107_5b00);
    }
    if e.mem.u32(base + 32) == 0 {
        e.mem.set_u32(base + 32, item);
        let value = engine_core::x87::x87_quiet(e.mem.f32(0x0101_62c0));
        let tile = Ptr::new(e.mem.u32(item));
        typed_call!(
            dispatch::FAMILY,
            0x00a0_12d0,
            dispatch::tile::set_float(e, tile, 0xfd6, value, 1)
        );
    }
    Ptr::new(item)
}

// Typed from 007b3bb0
pub fn add_submenu(e: &mut Engine, list: Ptr, caption: u32, child: Ptr) -> Ptr {
    e.with_stack(8, |e, text| {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, text)
        );
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, 0x0107_5b28u32, caption, 62u32]); words text, 0x0107_5b28u32, caption, 62u32);
        let back = template_id(e, list.addr());
        e.mem.set_u32(child.addr() + 12, back);
        let id = template_id(e, child.addr());
        let title = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
        let result = typed_call!(
            FAMILY,
            0x007b_4650,
            add_option(e, list, title, 0x0107_5b10, id, 0)
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, text)
        );
        result
    })
}
