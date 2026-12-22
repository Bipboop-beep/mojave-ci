//! Credits file selection, inline formatting and scrolling scene construction.
use super::{screen_quad as screen, FAMILY};
use crate::{archives, crt, dispatch, forms, game_update, magic, scripts};
use engine_core::prelude::*;

layout! {
    pub struct Credits: 0x80 {
        0x28 click: Ptr,
        0x34 offset: u32,
        0x38 size: u32,
        0x3c data: Ptr,
        0x40 font_index: u32,
        0x44 justification: u32,
        0x48 x: i32,
        0x4c y: i32,
        0x70 height: u32,
    }
}

fn alternate(e: &mut Engine) -> bool {
    let holder = e.global::<u32>(0x011d_ea0c);
    let input = typed_call!(
        game_update::FAMILY,
        0x0087_7720,
        game_update::readers::controls(e, holder)
    );
    let form = typed_call!(
        forms::FAMILY,
        0x0048_39c0,
        forms::tesform::form_by_id(e, 0x000e_d568)
    );
    let item = super::book::cast(e, form, 0x0118_3028, 0x0118_61dc);
    let requested = [0x1d, 0x9d].into_iter().any(|key| {
        typed_call!(
            game_update::FAMILY,
            0x00a2_4180,
            game_update::controls::keyboard_state(e, input, key, 0); registers
            input,
            key,
            0u32
        )
        .u32()
            != 0
    }) || {
        let player = e.global::<u32>(0x011d_ea3c);
        e.vcall(player, 0x4a0, &args![item, 0u32]).bool()
    };
    let audio = e.global::<u32>(0x011c_3f3c);
    // The audio query is observable even when a key has already selected this version.
    let special =
        audio != 0 && engine_core::typed_call!(crate::multibound::FAMILY, 0x0052_6ac0, crate::multibound::bsmultiboundcapsule::fn_00526ac0(e, crate::word_as(audio)); registers audio).f64() == e.global::<f64>(0x0101_1590);
    requested || special
}

const CAPACITY: u32 = 0x104;
const DATA: u32 = 0x0107_24e8;
const FILE_SIZE: u32 = 0x158;

fn localized(e: &mut Engine, path: Ptr, language: u32, file: u32) {
    let folder = typed_call!(
        forms::FAMILY,
        0x004b_7650,
        forms::record_values::globalfunc_get_language_names(e, crate::crt::signed(language))
    );
    for part in [folder, 0x0101_3444, file] {
        typed_call!(
            crt::FAMILY,
            0x0040_6d50,
            crt::game_wrappers::strcat_s(e, path, CAPACITY, Ptr::new(part))
        );
    }
}

fn open_file(e: &mut Engine, file: Ptr, name: Ptr) {
    typed_call!(
        archives::FAMILY,
        0x00b0_0260,
        archives::files::construct(e, file, name, 0, 0x4000, 0)
    );
}

fn exists(e: &mut Engine, file: Ptr) -> bool {
    typed_call!(
        archives::FAMILY,
        0x00af_fc60,
        archives::files::exist(e, file)
    )
}

fn select_file(e: &mut Engine, path: Ptr, files: [Ptr; 4], special: bool) -> Ptr {
    let [localized_base, base, localized_patch, patch] = files;
    let first = e.mem.u32(DATA);
    e.mem.set_u32(path.addr(), first);
    let end = e.mem.u16(DATA + 4);
    e.mem.set_u16(path.byte_add(4).addr(), end);
    typed_call!(
        crt::FAMILY,
        0x00ec_61c0,
        crt::mem::memset(e, path.byte_add(6).addr(), 0, 0xfe)
    );
    let language = typed_call!(
        dispatch::FAMILY,
        0x004b_7220,
        dispatch::forward::get_current_tex_language(e)
    );
    let [file_name, base_path, patch_name, patch_path] = if special {
        [0x0107_24d4, 0x0107_24b0, 0x0107_2484, 0x0107_2454]
    } else {
        [0x0107_24c8, 0x0107_249c, 0x0107_2470, 0x0107_243c]
    };
    localized(e, path, language, file_name);
    open_file(e, localized_base, path);
    open_file(e, base, Ptr::new(base_path));
    typed_call!(
        crt::FAMILY,
        0x0040_6d30,
        crt::game_wrappers::strcpy_s(e, path, CAPACITY, Ptr::new(DATA))
    );
    localized(e, path, language, patch_name);
    open_file(e, localized_patch, path);
    open_file(e, patch, Ptr::new(patch_path));
    if exists(e, localized_base) {
        if exists(e, localized_patch) {
            localized_patch
        } else {
            localized_base
        }
    } else if exists(e, patch) {
        patch
    } else {
        base
    }
}

fn free_text(e: &mut Engine, menu: Ptr<Credits>) {
    let data = e.get(menu, Credits::data);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, data)
    );
    e.set(menu, Credits::data, Ptr::NULL);
}

fn read_text(e: &mut Engine, menu: Ptr<Credits>, file: Ptr) -> bool {
    if file.is_null() || !e.vcall(file.addr(), 0x40, &[]).bool() {
        return false;
    }
    let size = e.vcall(file.addr(), 0x28, &[]).u32().wrapping_add(1);
    e.set(menu, Credits::size, size);
    let data = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size));
    e.set(menu, Credits::data, data);
    let end = e.get(menu, Credits::size).wrapping_sub(1);
    e.mem.set_u8(data.byte_add(end).addr(), 0);
    let wanted = e.get(menu, Credits::size).wrapping_sub(1);
    let data = e.get(menu, Credits::data);
    let actual = typed_call!(
        forms::FAMILY,
        0x0046_2d80,
        forms::file_records::tesdatahandler_update_frame_bytes(e, file, data, wanted)
    );
    if actual != e.get(menu, Credits::size).wrapping_sub(1) {
        free_text(e, menu);
        return false;
    }
    true
}

fn root(e: &mut Engine, menu: Ptr<Credits>) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, menu.byte_add(0x30))
    )
}

fn change_lock(e: &mut Engine, acquire: bool) {
    let lock = typed_call!(
        forms::FAMILY,
        0x004b_c3f0,
        forms::methods::read_global_global_pointer_slot(e)
    );
    if acquire {
        e.call(0x004a_0370, &args![lock]);
    } else {
        e.call(0x004a_03c0, &args![lock]);
    }
}

fn create_root(e: &mut Engine, menu: Ptr<Credits>) {
    let node = screen::new_node(e);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, menu.byte_add(0x30).cast(), node)
    );
    e.with_stack(12, |e, temp| {
        let z = x87_quiet_bits(e.global(0x0107_2438));
        let point = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, temp, 0u32, 0u32, z)
        );
        let node = root(e, menu);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(e, Ptr::new(node), Ptr::new(point))
        );
    });
    change_lock(e, true);
    let tile = e.get(menu, Credits::click);
    let parent = typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, tile)
    );
    let node = root(e, menu);
    e.vcall(parent, 0xdc, &args![node, 1u32]);
    let property = screen::alpha_property(e);
    let node = root(e, menu);
    screen::attach(e, Ptr::new(node), property);
}

fn font(e: &mut Engine, menu: Ptr<Credits>) -> u32 {
    let index = e.get(menu, Credits::font_index);
    let fonts = typed_call!(
        scripts::FAMILY,
        0x005b_d5b0,
        scripts::fields::tesscriptfunctions_read_debug_line_array(e)
    );
    typed_call!(
        scripts::FAMILY,
        0x005b_d5c0,
        scripts::components::tesscriptfunctions_get_stride(e, fonts, index)
    )
}

fn line_height(e: &mut Engine, font: u32) -> i32 {
    let height = typed_call!(
        FAMILY,
        0x0075_9450,
        super::fields::computersmenu_read_f32_at_2c(e, Ptr::new(font)); registers
        font
    )
    .f64();
    super::menu_manager_p2::ftol2(e, height)
}

fn line_break(e: &mut Engine, menu: Ptr<Credits>, font: u32) {
    let step = line_height(e, font);
    let y = e.get(menu, Credits::y).wrapping_sub(step);
    e.set(menu, Credits::y, y);
    let step = line_height(e, font);
    let total = e
        .get(menu, Credits::height)
        .wrapping_add(crate::crt::unsigned(step));
    e.set(menu, Credits::height, total);
}

fn cursor(e: &Engine, menu: Ptr<Credits>, ahead: u32) -> Ptr {
    e.get(menu, Credits::data)
        .byte_add(e.get(menu, Credits::offset))
        .byte_add(ahead)
}

fn byte(e: &Engine, menu: Ptr<Credits>, ahead: u32) -> u8 {
    e.mem.u8(cursor(e, menu, ahead).addr())
}

fn number(e: &mut Engine, menu: Ptr<Credits>, ahead: u32) -> i32 {
    let text = cursor(e, menu, ahead);
    typed_call!(crt::FAMILY, 0x00ec_a6d3, crt::str2::atol(e, text))
}

fn fraction(e: &mut Engine, menu: Ptr<Credits>, ahead: u32) -> u32 {
    let value = number(e, menu, ahead);
    x87_store32(x87_div(f64::from(value), e.global::<f64>(0x0101_e568)))
}

fn skip(e: &mut Engine, menu: Ptr<Credits>, n: u32) {
    let position = e.get(menu, Credits::offset).wrapping_add(n);
    e.set(menu, Credits::offset, position);
}

fn get_text(e: &mut Engine, menu: Ptr<Credits>, text: Ptr) {
    typed_call!(
        FAMILY,
        0x0076_0bd0,
        super::menu_navigation::creditsmenu_get_string(e, menu.cast(), text.addr()); inline
    );
}

fn background(e: &mut Engine, menu: Ptr<Credits>, text: Ptr) {
    skip(e, menu, 2);
    get_text(e, menu, text);
    e.with_stack(12, |e, name| {
        typed_call!(
            magic::FAMILY,
            0x0040_37b0,
            magic::lifecycle::calendar_get_date_string(e, name)
        );
        let pointer = e.mem.u32(text.addr());
        let length = e.mem.u32(text.byte_add(4).addr());
        const FORMAT: u32 = 0x0107_2420;
        typed_call!(
            magic::FAMILY,
            0x0040_6f60,
            magic::methods::format_string(e, &args![name, FORMAT, pointer, length]); words
            name,
            FORMAT,
            pointer,
            length
        );
        let chars = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
        let fixed = name.byte_add(8);
        let made = screen::fixed(e, fixed, Ptr::new(chars));
        typed_call!(
            FAMILY,
            0x0076_14c0,
            super::methods::creditsmenu_query_array_construct_elements(
                e,
                menu.byte_add(0x60).cast(),
                made.addr()
            )
        );
        screen::release(e, fixed);
        typed_call!(
            magic::FAMILY,
            0x0040_37d0,
            magic::lifecycle::destruct(e, name)
        );
    });
}

fn add_image(e: &mut Engine, menu: Ptr<Credits>, text: Ptr) {
    let width = number(e, menu, 2);
    let height = number(e, menu, 7);
    let alpha = fraction(e, menu, 12);
    skip(e, menu, 16);
    get_text(e, menu, text);
    let image = typed_call!(
        FAMILY,
        0x0076_0cf0,
        super::credits_image::create_image(
            e,
            menu.cast(),
            text.addr(),
            width,
            height,
            f32::from_bits(x87_quiet_bits(alpha))
    ); inline
    );
    let node = root(e, menu);
    e.vcall(node, 0xdc, &args![image, 1u32]);
    let y = e.get(menu, Credits::y).wrapping_sub(height);
    e.set(menu, Credits::y, y);
    let total = e
        .get(menu, Credits::height)
        .wrapping_add(crate::crt::unsigned(height));
    e.set(menu, Credits::height, total);
}

fn position_tag(e: &mut Engine, menu: Ptr<Credits>, horizontal: bool) {
    let axis = if horizontal { Credits::x } else { Credits::y };
    let sign = byte(e, menu, 2);
    let value = if matches!(sign, b'+' | b'-') {
        let delta = number(e, menu, 3);
        let old = e.get(menu, axis);
        if (sign == b'+') == horizontal {
            old.wrapping_add(delta)
        } else {
            old.wrapping_sub(delta)
        }
    } else {
        number(e, menu, 2)
    };
    e.set(menu, axis, value);
}

fn tag(e: &mut Engine, menu: Ptr<Credits>, text: Ptr, current: &mut u32) {
    match byte(e, menu, 0) {
        b'B' => background(e, menu, text),
        b'C' => {
            for i in 0..4 {
                let channel = fraction(e, menu, 2 + 4 * i);
                e.mem.set_u32(menu.byte_add(0x50 + 4 * i).addr(), channel);
            }
        }
        b'F' => {
            let index = i32::from(byte(e, menu, 2) as i8) - 0x31;
            e.set(menu, Credits::font_index, crate::crt::unsigned(index));
            *current = font(e, menu);
        }
        b'I' => add_image(e, menu, text),
        b'J' => {
            let value = match byte(e, menu, 2) {
                b'C' => 2,
                b'R' => 4,
                _ => 1,
            };
            e.set(menu, Credits::justification, value);
        }
        b'X' => position_tag(e, menu, true),
        b'Y' => position_tag(e, menu, false),
        _ => {}
    }
    typed_call!(
        FAMILY,
        0x0076_0b80,
        super::streams::creditsmenu_initialize_limit(e, menu.cast()); inline
    );
}

fn add_line(e: &mut Engine, menu: Ptr<Credits>, text: Ptr, font: u32) {
    get_text(e, menu, text);
    let shape = e.with_stack(4, |e, width| {
        e.mem.set_u32(width.addr(), 0x500);
        let flags = e.get(menu, Credits::justification);
        typed_call!(
            dispatch::FAMILY,
            0x00a1_2460,
            dispatch::text_layout::make_string(
                e,
                Ptr::new(font),
                0.0,
                0.0,
                0.0,
                text.cast(),
                width,
                flags,
                menu.byte_add(0x50).addr(),
                1,
                1
            )
        )
    });
    let x = x87_store32(f64::from(e.get(menu, Credits::x)));
    let y = x87_store32(f64::from(e.get(menu, Credits::y)));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(shape),
            crate::word_as(x),
            crate::word_as(0u32),
            crate::word_as(y)
        )
    );
    let node = root(e, menu);
    e.vcall(node, 0xdc, &args![shape, 1u32]);
    line_break(e, menu, font);
}

fn skip_line(e: &mut Engine, menu: Ptr<Credits>) {
    typed_call!(
        FAMILY,
        0x0076_0b40,
        super::menu_navigation::creditsmenu_initialize_limit(e, menu.cast()); inline
    );
}

fn populate(e: &mut Engine, menu: Ptr<Credits>, text: Ptr) {
    create_root(e, menu);
    let mut current = font(e, menu);
    typed_call!(
        magic::FAMILY,
        0x0040_37b0,
        magic::lifecycle::calendar_get_date_string(e, text)
    );
    let pending = |e: &Engine| e.get(menu, Credits::offset) < e.get(menu, Credits::size);
    while pending(e) {
        if byte(e, menu, 0) == b'\r' {
            line_break(e, menu, current);
        }
        while byte(e, menu, 0) != b'\n' && pending(e) {
            match byte(e, menu, 0) {
                b'*' => skip_line(e, menu),
                b'<' => {
                    skip(e, menu, 1);
                    tag(e, menu, text, &mut current);
                }
                0..=31 => skip(e, menu, 1),
                _ => add_line(e, menu, text, current),
            }
        }
        skip_line(e, menu);
        skip(e, menu, 1);
    }
    free_text(e, menu);
    let node = root(e, menu);
    typed_call!(
        crate::shader::FAMILY,
        0x00b5_7e30,
        crate::shader::manager::prepare_object(e, node, 0, 0)
    );
    let node = root(e, menu);
    typed_call!(
        crt::FAMILY,
        0x00a2_9680,
        crt::ni_alloc::empty(e); words
        node
    );
    super::credits::update_node(e, |e| root(e, menu));
    change_lock(e, false);
    typed_call!(
        magic::FAMILY,
        0x0040_37d0,
        magic::lifecycle::destruct(e, text)
    );
}

// Typed from 0075fb90
/// Prefer the language-specific credits and their patch. Destroy all four
/// file objects in reverse order even when the selected file cannot be read.
pub fn initialize(e: &mut Engine, menu: Ptr<Credits>) {
    let special = alternate(e);
    e.with_stack(CAPACITY + 4 * FILE_SIZE + 8, |e, path| {
        let files = [0, 1, 2, 3].map(|i| path.byte_add(CAPACITY + i * FILE_SIZE));
        let file = select_file(e, path, files, special);
        if read_text(e, menu, file) {
            populate(e, menu, path.byte_add(CAPACITY + 4 * FILE_SIZE));
        }
        for file in files.into_iter().rev() {
            typed_call!(
                archives::FAMILY,
                0x00af_f240,
                archives::files::destruct(e, file)
            );
        }
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0075_fb90, initialize(Ptr<Credits>))]
}
