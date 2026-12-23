//! Mouse interaction with the book menu's scroll and page modes.
use super::{
    interface_cpp::current_manager as manager,
    menu_manager_p2::{ftol2 as truncate, tile_set_int as set},
    FAMILY,
};
use crate::{
    crt,
    dispatch::{self, tile},
};
use engine_core::{prelude::*, typed::leaf};

layout! {
    pub struct BookMenu: 0x3c {
        0x28 text: Ptr,
        0x2c scroll: Ptr,
        0x38 grab: u32,
    }
}

fn position(e: &mut Engine, tile: Ptr) -> f64 {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_1440,
        tile::absolute_y(e, tile); registers
        tile
    )
    .f64()
}

fn value(e: &mut Engine, tile: Ptr, id: i32) -> f64 {
    typed_call!(
        dispatch::FAMILY,
        0x00a0_11b0,
        tile::get_float(e, tile, id); registers
        tile,
        id
    )
    .f64()
}

// Typed from 0073b020
pub fn cursor_y(e: &mut Engine, interface: Ptr) -> u64 {
    let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5da0,
        crate::interface::interface_manager::fn_00715da0(e)
    ))
    .f64();
    let second = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5da0,
        crate::interface::interface_manager::fn_00715da0(e)
    ))
    .f64();
    let center = x87_div(second, e.global::<f64>(0x0101_1590));
    let y = x87_m32(e.mem.u32(interface.addr() + 0x34));
    let cursor = x87_sub(height, x87_add(center, y));
    typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, cursor))
}

fn offset(e: &mut Engine, interface: u32) -> i32 {
    typed_call!(
        FAMILY,
        0x0073_b020,
        cursor_y(e, Ptr::new(interface)); inline
    )
    .into_ret()
    .i32()
}

// Typed from 0073afd0
pub fn grab_scroll(e: &mut Engine, book: Ptr<BookMenu>, id: i32, _tile: u32) {
    if id == 12 {
        let interface = manager(e);
        let scroll = e.get(book, BookMenu::scroll);
        let y = position(e, scroll);
        let cursor = offset(e, interface);
        e.set(
            book,
            BookMenu::grab,
            x87_store32(x87_sub(y, f64::from(cursor))),
        );
    }
}

// Typed from 0073b050
pub fn drag_scroll(e: &mut Engine, book: Ptr<BookMenu>, id: i32, _tile: u32) {
    if id != 12 {
        return;
    }
    let interface = manager(e);
    let cursor = offset(e, interface);
    let top = x87_add(f64::from(cursor), x87_m32(e.get(book, BookMenu::grab)));
    let text = e.get(book, BookMenu::text);
    let delta = x87_sub(top, position(e, text));
    let scroll = e.get(book, BookMenu::scroll);
    let lines = x87_store32(x87_div(delta, value(e, scroll, 0x100c)));
    let text = e.get(book, BookMenu::text);
    set(e, text.addr(), 0x1009, -999_999_999);
    let count = truncate(e, x87_load32(lines));
    for n in [count, 0] {
        let text = e.get(book, BookMenu::text);
        set(e, text.addr(), 0x1009, n);
    }
}

fn root(e: &mut Engine, book: Ptr<BookMenu>) -> Ptr {
    Ptr::new(typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, book)
    ))
}

fn turn_page(e: &mut Engine, book: Ptr<BookMenu>, interface: u32) {
    let tile = root(e, book);
    let page = value(e, tile, 0x100d);
    let before = truncate(e, page);
    let wheel = engine_core::typed_call!(
        super::FAMILY,
        0x0070_ec70,
        super::unplaced_a_012::truncated_float_at_44(e, crate::word_as(interface))
    );
    let step = if wheel > 0 { -2 } else { 2 };
    for delta in [step, 0] {
        let tile = root(e, book);
        set(e, tile.addr(), 0x100a, delta);
    }
    let tile = root(e, book);
    if f64::from(before) != value(e, tile, 0x100d) {
        let tile = root(e, book);
        let sound = value(e, tile, 0x100c);
        let sound = truncate(e, sound);
        if sound != 0 {
            manager(e);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_7280,
                crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
                    e,
                    crate::word_as(sound)
                )
            );
        }
    }
}

// Typed from 0073b150
pub fn wheel(e: &mut Engine, book: Ptr<BookMenu>, first: u32, second: u32) {
    let interface = manager(e);
    let tile = root(e, book);
    if typed_call!(
        dispatch::FAMILY,
        0x00a0_1230,
        tile::is_true(e, tile, 0x1004i32)
    ) {
        turn_page(e, book, interface);
        return;
    }
    let text = e.get(book, BookMenu::text);
    let line = value(e, text, 0x100b);
    let before = truncate(e, line);
    let wheel = engine_core::typed_call!(
        super::FAMILY,
        0x0070_ec70,
        super::unplaced_a_012::truncated_float_at_44(e, crate::word_as(interface))
    );
    for delta in [-(wheel / 120), 0] {
        let scroll = e.get(book, BookMenu::scroll);
        set(e, scroll.addr(), 0x100d, delta);
    }
    let text = e.get(book, BookMenu::text);
    if f64::from(before) != value(e, text, 0x100b) {
        e.vcall(book.addr(), 0x14, &args![first, second]);
        let interface = manager(e);
        typed_call!(
            FAMILY,
            0x0071_57b0,
            super::control::interface_manager_clear_over_tile_target(e, Ptr::new(interface), 0)
        );
    }
}

pub(super) fn read_menu(e: &mut Engine, interface: u32, file: u32) -> (Ptr, Ptr) {
    use crate::{cell_refs, dispatch::tile_graph};
    let reader = typed_call!(
        cell_refs::FAMILY,
        0x0058_6150,
        cell_refs::records::get_tes_world_space_p_music_type(e, Ptr::new(interface))
    );
    let root = typed_call!(
        dispatch::FAMILY,
        0x00a0_1b00,
        tile_graph::read_file(e, reader.cast(), Ptr::new(file))
    );
    let menu = typed_call!(dispatch::FAMILY, 0x00a0_3c90, tile_graph::get_menu(e, root));
    (root.cast(), menu)
}
pub(super) fn cast(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, object, 0u32, source, target, 0u32)
    )
}

pub(super) fn uses_depth(e: &mut Engine, root: Ptr) -> bool {
    let kind = value(e, root, 0xfa7);
    kind == e.global::<f64>(0x0107_04f0) || value(e, root, 0xfa7) == e.global::<f64>(0x0107_04e8)
}
fn stack_book(e: &mut Engine, root: Ptr, depth: u32) {
    if uses_depth(e, root) {
        let depth = f32::from_bits(x87_quiet_bits(depth));
        typed_call!(
            dispatch::FAMILY,
            0x00a0_12d0,
            tile::set_float(e, root, 0xfadi32, depth, 1u8)
        );
    }
}

// Typed from 0073ad50
pub fn create(e: &mut Engine, book: u32, reference: u32) -> u32 {
    use crate::magic;
    use dispatch::{menu_archive, tile_graph};
    const CLASS: i32 = 0x402;
    let old = typed_call!(
        dispatch::FAMILY,
        0x00a0_9030,
        tile_graph::get_menu_by_class(e, CLASS)
    );
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    if book == 0 {
        return 0;
    }
    let interface = manager(e);
    let depth = x87_store32(
        typed_call!(
            dispatch::FAMILY,
            0x00a0_1530,
            tile_graph::get_maximum_depth(e); registers
        )
        .f64(),
    );
    let (root, menu) = read_menu(e, interface, 0x0107_0f68);
    // The store precedes the class and null checks in the original.
    e.mem.set_u32(menu.addr().wrapping_add(0x34), book);
    if menu.is_null() {
        return 0;
    }
    if e.vcall(menu.addr(), 0x34, &[]).i32() != CLASS {
        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu)) != 0 {
            e.vcall(menu.addr(), 0, &args![1u32]);
        }
        return 0;
    }
    let tile = cast(e, root.addr(), 0x0119_f4cc, 0x0119_f49c);
    typed_call!(
        dispatch::FAMILY,
        0x00a1_dc70,
        menu_archive::set_tile(e, menu.cast(), Ptr::new(tile), false)
    );
    let instance = Ptr::new(cast(e, menu.addr(), 0x0119_f34c, 0x0119_f400));
    if !typed_call!(
        FAMILY,
        0x0073_af60,
        super::methods::bookmenu_address_of_p_text_tile(e, instance)
    ) {
        e.call(0x005b_5e40, &args![0x0107_0f18u32]);
        return 0;
    }
    stack_book(e, root, depth);
    typed_call!(
        FAMILY,
        0x0073_b2f0,
        super::framed::bookmenu_update_book_test(e, instance, book, reference); inline
    );
    let current = e.mem.u32(instance.addr() + 0x34);
    let sound = if typed_call!(
        magic::FAMILY,
        0x0040_9700,
        magic::enchantment_item::book_flag_1(e, current)
    ) {
        0x18u32
    } else {
        0x1a
    };
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_7280,
        crate::interface::interface_manager_p2::interface_manager_play_menu_sound(
            e,
            crate::word_as(sound)
        )
    );
    typed_call!(
        dispatch::FAMILY,
        0x00a1_dc20,
        menu_archive::prepare_visibility(e, menu.cast(), false)
    );
    root.addr()
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0073_ad50, create(u32,u32)->u32),
        entry!(0x0073_afd0, grab_scroll(Ptr<BookMenu>, i32, u32)),
        entry!(0x0073_b020,cursor_y(Ptr)->u64),
        entry!(0x0073_b050, drag_scroll(Ptr<BookMenu>, i32, u32)),
        entry!(0x0073_b150, wheel(Ptr<BookMenu>, u32, u32)),
    ]
}
