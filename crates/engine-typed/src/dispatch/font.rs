//! Font manager, texture ownership and the first line of each text page.
use super::{
    menu_arrays,
    templates::{clear_text, reset_list},
    tile::{allocate, deallocate},
    FAMILY,
};
use crate::{crt, scene::helpers::in_context};
use engine_core::{prelude::*, typed::leaf, x87::x87_quiet};

const MANAGER: u32 = 0x011f_33f8;
const STATIC_BLOCK: u32 = 0x011f_33fc;
const FONT_DATA: u32 = 0x38;
const TEXTURES: u32 = 0x0c;
const ATLAS: u32 = 0x3c;
const ICONS: u32 = 0x44;

// Typed from 00a12020
pub fn construct(e: &mut Engine, this: Ptr, number: i32, filename: u32, load: u8) -> Ptr {
    let font = this.addr();
    e.call(
        0x00ec_782f,
        &args![font + TEXTURES, 4u32, 8u32, 0x00a1_b410u32, 0x0045_cec0u32],
    );
    e.mem.set_u32(font + ATLAS, 0);
    e.mem.set_u16(font + ATLAS + 4, 0);
    e.mem.set_u16(font + ATLAS + 6, 0);
    typed_call!(
        FAMILY,
        0x00a1_bef0,
        menu_arrays::init_icons(e, Ptr::new(font + ICONS))
    );
    in_context(e, 12, |e| {
        e.mem.set_u32(font + 4, 0);
        e.mem.set_u16(font, 0);
        e.mem.set_u32(font + FONT_DATA, 0);
        if filename == 0 {
            return;
        }
        let len = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, filename));
        if len != 0 {
            let copy = allocate(e, len + 1);
            e.mem.set_u32(font + 4, copy);
            crate::shader::program_factory::copy_cstr(e, copy, len + 1, filename);
        }
        e.mem.set_i32(font + 8, number);
        if load != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_5320,
                crate::dispatch::text_layout::load(e, crate::word_as(this))
            );
        }
    });
    this
}

// Typed from 00a121e0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let shared = e.mem.u32(STATIC_BLOCK);
    deallocate(e, shared);
    e.mem.set_u32(STATIC_BLOCK + 4, 0);
    e.mem.set_u32(STATIC_BLOCK, 0);
    typed_call!(FAMILY, 0x00a1_2300, unload(e, this));
    let file = e.mem.u32(this.addr() + 4);
    deallocate(e, file);
    typed_call!(
        FAMILY,
        0x00a1_bf80,
        menu_arrays::destroy_icons(e, Ptr::new(this.addr() + ICONS))
    );
    clear_text(e, this.addr() + ATLAS);
    typed_call!(
        crt::FAMILY,
        0x00ec_5fce,
        crt::runtime::eh_vector_destructor_iterator(
            e,
            Ptr::new(this.addr() + TEXTURES),
            4u32,
            8i32,
            0x0045_cec0u32
        )
    );
}

// Typed from 00a122b0
pub fn convert_quote(e: &mut Engine, character: Ptr) {
    let slot = character.addr();
    match e.mem.u8(slot) {
        0x91 | 0x92 => e.mem.set_u8(slot, b'\''),
        0x93 | 0x94 => e.mem.set_u8(slot, b'"'),
        _ => {}
    }
}

// Typed from 00a12300
pub fn unload(e: &mut Engine, this: Ptr) {
    let slot = this.addr() + FONT_DATA;
    let mut index = 0;
    loop {
        let data = e.mem.u32(slot);
        if data == 0 || index >= e.mem.i32(data + 4) {
            break;
        }
        let texture = this.addr() + TEXTURES + 4 * index as u32;
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, Ptr::new(texture), Ptr::NULL)
        );
        index += 1;
    }
    let data = e.mem.u32(slot);
    deallocate(e, data);
    e.mem.set_u32(slot, 0);
}

// Typed from 00a152d0
pub fn release(e: &mut Engine, this: Ptr) {
    let font = this.addr();
    if e.mem.u16(font) != 0 {
        let next = e.mem.u16(font).wrapping_sub(1);
        e.mem.set_u16(font, next);
        if e.mem.u16(font) == 0 {
            typed_call!(FAMILY, 0x00a1_2300, unload(e, this));
        }
    }
}

// Typed from 00a16700
pub fn extract_field(e: &mut Engine, _this: u32, text: u32, out: Ptr, index: i32, separator: u8) {
    let mut start = text;
    let mut cursor = text;
    let mut field = 0i32;
    while e.mem.u8(cursor) != 0 && field != index {
        if e.mem.u8(cursor) == separator {
            start = cursor;
            field = field.wrapping_add(1);
        }
        cursor = cursor.wrapping_add(1);
    }
    while e.mem.u8(cursor) != 0 && e.mem.u8(cursor) != separator {
        cursor = cursor.wrapping_add(1);
    }
    e.mem.set_u8(cursor, 0);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(e, out, Ptr::new(start), 0u32)
    );
    e.mem.set_u8(cursor, separator);
}

// Typed from 00a167c0
pub fn init_manager(e: &mut Engine) {
    if e.mem.u32(MANAGER) == 0 {
        let block = allocate(e, 0x24);
        let manager = if block == 0 {
            0
        } else {
            typed_call!(FAMILY, 0x00a1_68b0, construct_manager(e, Ptr::new(block))).addr()
        };
        e.mem.set_u32(MANAGER, manager);
    }
}

// Typed from 00a16850
pub fn shutdown(e: &mut Engine) {
    let manager = e.mem.u32(MANAGER);
    if manager != 0 {
        typed_call!(FAMILY, 0x00a1_6d20, destroy_manager(e, Ptr::new(manager)));
        deallocate(e, manager);
        e.mem.set_u32(MANAGER, 0);
    }
}

// Typed from 00a168b0
pub fn construct_manager(e: &mut Engine, this: Ptr) -> Ptr {
    in_context(e, 12, |e| {
        for i in 0..8u32 {
            let block = allocate(e, 0x54);
            let font = if block == 0 {
                0
            } else {
                let name = e.mem.u32(0x011f_3418 + 12 * i);
                typed_call!(
                    FAMILY,
                    0x00a1_2020,
                    construct(e, Ptr::new(block), i as i32 + 1, name, 1u8)
                )
                .addr()
            };
            e.mem.set_u32(this.addr() + 4 * i, font);
        }
        e.mem.set_u8(this.addr() + 32, 0);
        for i in 0..8 {
            let font = e.mem.u32(this.addr() + 4 * i);
            if e.mem.u32(font.wrapping_add(FONT_DATA)) != 0 {
                return;
            }
        }
        typed_call!(leaf::FAMILY,0x0040_fbe0,leaf::nothing(e); words 0x0109_518cu32);
    });
    this
}

// Typed from 00a16d20
pub fn destroy_manager(e: &mut Engine, this: Ptr) {
    for i in 0..8 {
        let slot = this.addr() + 4 * i;
        let font = e.mem.u32(slot);
        if font != 0 {
            typed_call!(FAMILY, 0x00a1_21e0, destroy(e, Ptr::new(font)));
            deallocate(e, font);
        }
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 00a16da0
pub fn character_type(_e: &mut Engine, _this: Ptr, c: i8) -> u32 {
    match c as u8 {
        0 => 0x20,
        b'"' | b'\'' => 8,
        b'<' | b'{' => 1,
        b'=' => 0x10,
        b'>' | b'}' => 2,
        _ if c <= 0x20 => 4,
        _ => 0,
    }
}

// Typed from 00a18ff0
pub fn current_page(e: &mut Engine, this: Ptr) -> u32 {
    if e.mem.u32(this.addr() + 8) == 0 {
        return 0;
    }
    page_at_cursor(e, this.addr())
}

pub(super) fn page_at_cursor(e: &Engine, doc: u32) -> u32 {
    let mut index = e.mem.i32(doc + 20);
    let mut link = e.mem.u32(doc);
    while link != 0 {
        if index == 0 {
            return e.mem.u32(link + 8);
        }
        index = index.wrapping_sub(1);
        link = e.mem.u32(link);
    }
    0
}

// Typed from 00a1b3a0
pub fn line_padding(e: &mut Engine, _this: Ptr, font: i32) -> f32 {
    let at = match font {
        2 | 6 => 0x0101_e570,
        3 => 0x0105_0c48,
        7 => 0x0101_62c0,
        _ => return 0.0,
    };
    x87_quiet(e.mem.f32(at))
}

// Typed from 00a1b410
pub fn init_texture(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0);
    let object = e.mem.u32(this.addr());
    if object != 0 {
        e.call(0x00fd_f1c0, &args![object + 4]);
    }
}

// Typed from 00a1b770
pub fn reset_character(e: &mut Engine, this: Ptr) {
    let glyph = this.addr();
    e.mem.set_u32(glyph, 0);
    let [red, green, blue] =
        [0x0109_5268, 0x0109_5264, 0x0109_5260].map(|at| x87_quiet(e.mem.f32(at)));
    for (offset, value) in [(8, red), (12, green), (16, blue), (20, 1.0)] {
        e.mem.set_f32(glyph + offset, value);
    }
    e.mem.set_i32(glyph + 24, 1);
    clear_text(e, glyph + 28);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a1_b7f0, crate::dispatch::text_layout::set_char(e, crate::word_as(this), crate::word_as(b' ')); words this, b' ');
}

// Typed from 00a1bc70
pub fn init_page(e: &mut Engine, this: Ptr, doc: Ptr, glyph: u32, width: i32, height: i32) -> Ptr {
    let page = this.addr();
    reset_list(e, page);
    e.mem.set_u32(page + 16, 0);
    e.mem.set_i32(page + 20, width);
    e.mem.set_i32(page + 24, height);
    e.mem.set_u32(page + 64, doc.addr());
    for i in 0..8 {
        e.mem.set_u32(page + 32 + 4 * i, 0);
    }
    e.mem.set_u32(page + 28, 35);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_9c00,
        crate::dispatch::text_layout::page_add_char(
            e,
            crate::word_as(this),
            crate::word_as(glyph),
            0
        )
    );
    this
}

// Typed from 00a1bd40
pub fn init_line(
    e: &mut Engine,
    this: Ptr,
    page: Ptr,
    glyph: u32,
    skipped: i32,
    width: i32,
) -> Ptr {
    let line = this.addr();
    reset_list(e, line);
    e.mem.set_u32(line + 12, 0);
    e.mem.set_i32(line + 32, e.mem.i32(glyph + 24));
    e.mem.set_i32(line + 36, width);
    e.mem.set_u32(line + 44, page.addr());
    for offset in [16, 20, 24] {
        e.mem.set_u32(line + offset, 0);
    }
    e.mem.set_i32(line + 28, skipped);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a1_9f70, crate::dispatch::text_layout::line_add_char(e, crate::word_as(this), crate::word_as(glyph), crate::word_as(0u32)); words this, glyph, 0u32);
    this
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a1_2020, construct(Ptr,i32,u32,u8) -> Ptr),
        entry!(0x00a1_21e0, destroy(Ptr)),
        entry!(0x00a1_22b0, convert_quote(Ptr)),
        entry!(0x00a1_2300, unload(Ptr)),
        entry!(0x00a1_52d0, release(Ptr)),
        entry!(0x00a1_6700, extract_field(u32, u32, Ptr, i32, u8)),
        entry!(0x00a1_67c0, init_manager()),
        entry!(0x00a1_6850, shutdown()),
        entry!(0x00a1_68b0, construct_manager(Ptr) -> Ptr),
        entry!(0x00a1_6d20, destroy_manager(Ptr)),
        entry!(0x00a1_6da0, character_type(Ptr,i8) -> u32),
        entry!(0x00a1_8ff0, current_page(Ptr) -> u32),
        entry!(0x00a1_b3a0, line_padding(Ptr,i32) -> f32),
        entry!(0x00a1_b410, init_texture(Ptr)),
        entry!(0x00a1_b770, reset_character(Ptr)),
        entry!(0x00a1_bc70, init_page(Ptr,Ptr,u32,i32,i32) -> Ptr),
        entry!(0x00a1_bd40, init_line(Ptr,Ptr,u32,i32,i32) -> Ptr),
    ]
}
