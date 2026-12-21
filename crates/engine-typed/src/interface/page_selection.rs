//! Page selections retained by the interface manager while a menu is closed.
use super::FAMILY;
use engine_core::prelude::*;

fn menu_for_class(e: &mut Engine, class: i32) -> Ptr {
    let tile = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, class)
    );
    if tile == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, Ptr::new(tile))
    )
}

// Typed from 0070b790
pub fn select_stats(e: &mut Engine, manager: Ptr, page: u8) {
    e.mem.set_u8(manager.addr() + 0x12, page);
    let menu = menu_for_class(e, 0x3eb);
    if !menu.is_null() {
        typed_call!(FAMILY,0x0070_b7f0,apply_stats(e,menu,page); inline);
    }
}

// Typed from 0070b7f0
pub fn apply_stats(e: &mut Engine, menu: Ptr, page: u8) {
    let index = i32::from(page as i8);
    typed_call!(
        FAMILY,
        0x007d_ff40,
        super::stats_menu::stats_menu_set_current_page(e, menu, index)
    );
}

// Typed from 0070b810
pub fn select_inventory(e: &mut Engine, manager: Ptr, page: u8) {
    e.mem.set_u8(manager.addr() + 0x13, page);
    if !menu_for_class(e, 0x3ea).is_null() {
        let value = i32::from(page as i8) as u32;
        typed_call!(
            FAMILY,
            0x0070_6a40,
            super::interface_cpp_p2::fn_00706a40(e, value)
        );
    }
}

// Typed from 0070b870
pub fn select_map(e: &mut Engine, manager: Ptr, page: u8) {
    e.mem.set_u8(manager.addr() + 0x15, page);
    let menu = menu_for_class(e, 0x3ff);
    if !menu.is_null() {
        let value = i32::from(page as i8) as u32;
        typed_call!(
            FAMILY,
            0x0070_69f0,
            super::interface_cpp_p2::fn_007069f0(e, menu.addr(), value)
        );
    }
}

// The original stores only to its own argument slot. No state escapes.
// Typed from 0070b8d0
pub fn discard_menu_id(_e: &mut Engine, _manager: Ptr, _menu_id: u32) {}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_b790, select_stats(Ptr, u8)),
        entry!(0x0070_b7f0, apply_stats(Ptr, u8)),
        entry!(0x0070_b810, select_inventory(Ptr, u8)),
        entry!(0x0070_b870, select_map(Ptr, u8)),
        entry!(0x0070_b8d0, discard_menu_id(Ptr, u32)),
    ]
}
