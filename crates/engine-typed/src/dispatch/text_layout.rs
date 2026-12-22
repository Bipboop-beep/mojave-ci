//! Font metrics, wrapping, hypertext layout and glyph geometry.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::x87::x87_step;

pub use super::tile_text::{Font, ManagerTextData};
use engine_core::types::{BSSimpleList, BSStringT, NiTPointerList};
crate::image! {
    /// `FontData` (Xbox PDB), using PC field offsets.
    pub struct FontData / FontDataImage: 0x3928 {
        0x00 fBaseLine: f32,
        0x04 iTextureCount: i32,
        0x08 bytes_08: [u8; 14624],
    }
}

crate::image! {
    /// `FontLetter` (Xbox PDB), using PC field offsets.
    pub struct FontLetter / FontLetterImage: 0x38 {
        0x00 iTextureIndex: i32,
        0x04 bytes_04: [u8; 32],
        0x24 fWidth: f32,
        0x28 fHeight: f32,
        0x2c fLeadingEdge: f32,
        0x30 fSpacing: f32,
        0x34 fTopEdge: f32,
    }
}

crate::image! {
    /// `TextData` (Xbox PDB), using PC field offsets.
    pub struct TextData / TextDataImage: 0x28 {
        0x00 xNewText: Inline<BSStringT> = [u8; 8],
        0x08 iWidth: i32,
        0x0c iHeight: i32,
        0x10 iLineStart: i32,
        0x14 iLineEnd: i32,
        0x18 iCharCount: i32,
        0x1c cLineSep: u8,
        0x1d bytes_1d: [u8; 3],
        0x20 xLineWidths: Inline<BSSimpleList> = [u8; 8],
    }
}

crate::image! {
    /// `FontManager` (Xbox PDB), using PC field offsets.
    pub struct FontManager / FontManagerImage: 0x24 {
        0x00 pFont: u32,
        0x04 bytes_04: [u8; 28],
        0x20 bUseNewFonts: u8,
        0x21 bytes_21: [u8; 3],
    }
}

crate::image! {
    /// `TextDoc` (Xbox PDB), using PC field offsets.
    pub struct TextDoc / TextDocImage: 0x18 {
        0x00 xPages: Inline<NiTPointerList> = [u8; 12],
        0x0c iPageWidth: i32,
        0x10 iPageHeight: i32,
        0x14 iPageNum: i32,
    }
}

crate::image! {
    /// `TextPage` (Xbox PDB), using PC field offsets.
    pub struct TextPage / TextPageImage: 0x44 {
        0x00 xLines: Inline<NiTPointerList> = [u8; 12],
        0x0c iWidth: i32,
        0x10 iHeight: i32,
        0x14 iPageWidth: i32,
        0x18 iPageHeight: i32,
        0x1c iLastFontHeight: i32,
        0x20 pCharsPerFont: i32,
        0x24 bytes_24: [u8; 28],
        0x40 pDoc: u32,
    }
}

crate::image! {
    /// `TextLine` (Xbox PDB), using PC field offsets.
    pub struct TextLine / TextLineImage: 0x30 {
        0x00 xChars: Inline<NiTPointerList> = [u8; 12],
        0x0c iWidth: i32,
        0x10 iNextSpacing: i32,
        0x14 iRise: i32,
        0x18 iDrop: i32,
        0x1c iSkippedSpace: i32,
        0x20 iJustify: i32,
        0x24 iPageWidth: i32,
        0x28 iY: i32,
        0x2c pPage: u32,
    }
}

crate::image! {
    /// `CharData` (Xbox PDB), using PC field offsets.
    pub struct CharData / CharDataImage: 0x38 {
        0x00 iFontIndex: i32,
        0x04 cChar: u8,
        0x05 bytes_05: [u8; 3],
        0x08 xColor: u32,
        0x0c bytes_0c: [u8; 12],
        0x18 iJustification: i32,
        0x1c xFilename: Inline<BSStringT> = [u8; 8],
        0x24 iWidth: i32,
        0x28 iRise: i32,
        0x2c iDrop: i32,
        0x30 iLeadingEdge: i32,
        0x34 iX: i32,
    }
}

pub(crate) const MEMORY_MANAGER: u32 = 0x011f_6238;

pub(crate) const ALLOCATE: u32 = 0x00aa_3e40;

pub(crate) const DEALLOCATE: u32 = 0x00aa_4060;

pub(crate) const REALLOCATE: u32 = 0x00aa_4150;

pub(crate) const FONT_MANAGER_INSTANCE: u32 = 0x011f_33f8;

pub(crate) const ZERO_DOUBLE: u32 = 0x0101_2060;

pub(crate) const FLOAT_MAX: u32 = 0x0101_6970;

pub(crate) const TWO_DOUBLE: u32 = 0x0101_1590;

pub(crate) const TAB_WIDTH_FLOAT: u32 = 0x0102_f0f8;

pub(crate) const TAB_WIDTH_DOUBLE: u32 = 0x0107_31a8;

pub(crate) const FONT_LETTERS: u32 = 0x128;

pub(crate) const FONT_LETTER_SIZE: u32 = 0x38;

pub(crate) const PERCENT_S: u32 = 0x0101_9f08;

pub(crate) const GLOW_FORMAT: u32 = 0x0109_50a8;

const ICON_FIRST: u32 = 0x0103_4294;

const ICON_FACE_SECOND: u32 = 0x0105_3114;

const ICON_FACE_FOURTH: u32 = 0x0104_f754;

const ICON_SHOULDER_SECOND: u32 = 0x0109_50b0;

const ICON_SHOULDER_FOURTH: u32 = 0x0104_f408;

const ICON_OTHER_SECOND: u32 = 0x0104_eb20;

const ICON_OTHER_FOURTH: u32 = 0x0101_e578;

const ICON_ADJUST_SECOND: u32 = 0x0101_8c00;

const ICON_ADJUST_THIRD_FONT_1: u32 = 0x0102_1928;

const ICON_ADJUST_FOURTH: u32 = 0x0102_0998;

const ICON_ADJUST_THIRD_FONT_7: u32 = 0x0102_0758;

pub(crate) const NI_FIXED_STRING_CREATE: u32 = 0x00a5_b690;

pub(crate) const NI_FIXED_STRING_EMPTY: u32 = 0x0109_b220;

pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

pub(crate) const INTERFACE_TEXT_NAME: u32 = 0x0109_50b4;

pub(crate) const INTERFACE_TEXT_ICONS_NAME: u32 = 0x0109_50c4;

pub(crate) const ICON_SHADER_COLOR: u32 = 0x011a_9be0;

pub(crate) const TEXTURES_PATH_FORMAT: u32 = 0x0104_a64c;

pub(crate) const TEXTURE_FORMAT_PREFS: u32 = 0x011a_9598;

pub(crate) const PRINT_MESSAGE: u32 = 0x005b_5e40;

pub(crate) const FONT_NOT_FOUND_FORMAT: u32 = 0x0109_5164;

pub(crate) const TOO_MANY_TEXTURES_FORMAT: u32 = 0x0109_5118;

pub(crate) const TEXTURE_NOT_FOUND_FORMAT: u32 = 0x0109_50dc;

pub(crate) const FONT_TEXTURE_PATH_FORMAT: u32 = 0x0109_5100;

pub(crate) const FONT_PIXEL_FORMAT: u32 = 0x011a_a2a0;

pub(crate) const SPACE_STRING: u32 = 0x0102_0770;

pub(crate) const TWO_NEWLINES: u32 = 0x0109_5188;

pub(crate) const ONE_NEWLINE: u32 = 0x0101_2648;

pub(crate) const COLLECT_TO_NO_SEMICOLON: u32 = 0x0109_51c8;

pub(crate) const TEXTURE_ATLAS_MANAGER: u32 = 0x011f_336c;

pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

pub(crate) const DEFAULT_RED: u32 = 0x0109_5268;

pub(crate) const DEFAULT_GREEN: u32 = 0x0109_5264;

pub(crate) const DEFAULT_BLUE: u32 = 0x0109_5260;

pub(crate) const DIMENSIONS_START: u32 = 0x011f_426c;

pub(crate) const EMPTY_TEXT: u32 = 0x0101_1584;

pub(crate) const TRUE_TEXT: u32 = 0x0102_fd2c;

pub(crate) const PERCENT_I: u32 = 0x0102_0774;

pub(crate) const COLOR_SCALE: u32 = 0x0101_e568;

pub(crate) const TAG_IMG: u32 = 0x0109_525c;

pub(crate) const ATTR_SRC: u32 = 0x0109_5258;

pub(crate) const ATTR_WIDTH: u32 = 0x0109_5250;

pub(crate) const ATTR_HEIGHT: u32 = 0x0109_5248;

pub(crate) const TAG_DIV: u32 = 0x0109_5244;

pub(crate) const ATTR_ALIGN: u32 = 0x0109_523c;

pub(crate) const VALUE_LEFT: u32 = 0x0109_0cb8;

pub(crate) const VALUE_CENTER: u32 = 0x0109_5234;

pub(crate) const VALUE_RIGHT: u32 = 0x0109_0cb0;

pub(crate) const TAG_FONT: u32 = 0x0109_522c;

pub(crate) const ATTR_FACE: u32 = 0x0109_5224;

pub(crate) const ATTR_COLOR: u32 = 0x0109_521c;

pub(crate) const TAG_BR: u32 = 0x0109_5218;

pub(crate) const TAG_P: u32 = 0x0106_3e34;

pub(crate) const TAG_HR: u32 = 0x0109_5214;

pub(crate) const TAG_END_FONT: u32 = 0x0109_520c;

pub(crate) const FONT_LINE_RISES: u32 = 0x011a_709c;

pub(crate) const RENDER_RED: u32 = 0x0109_5274;

pub(crate) const RENDER_GREEN: u32 = 0x0109_5270;

pub(crate) const RENDER_BLUE: u32 = 0x0109_526c;
fn letter(font_data: u32, c: u8) -> u32 {
    font_data
        .wrapping_add(FONT_LETTERS)
        .wrapping_add(u32::from(c) * FONT_LETTER_SIZE)
}

fn guarded_byte(e: &Engine, text: u32, i: u32) -> u8 {
    let index = if text != 0 { i } else { 0 };
    e.mem.u8(text.wrapping_add(index))
}

fn line_width(e: &Engine, list: u32, line: i32) -> i32 {
    let mut node = list;
    let mut i = 0;
    while i < line && node != 0 {
        node = e.mem.u32(node + 4);
        i += 1;
    }
    if node != 0 {
        e.mem.i32(node)
    } else {
        -1
    }
}

fn compute_geometry_bound(e: &mut Engine, geometry: u32) {
    let data = e.mem.u32(geometry + 0xb8);
    let vertices = e.mem.u32(data + 0x20);
    let count = e.mem.u16(data + 8);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_ee30,
        crate::geometry::bound::compute_from_data(
            e,
            crate::word_as(data + 0x10),
            crate::word_as(u32::from(count)),
            crate::word_as(vertices)
        )
    );
}

fn aligned_line_start(e: &Engine, widths: u32, alignment: i32, line: i32) -> Option<i32> {
    match alignment {
        4 => Some(line_width(e, widths, line).wrapping_neg()),
        2 => Some((line_width(e, widths, line) / 2).wrapping_neg()),
        _ => None,
    }
}

fn letter_advance(e: &mut Engine, letter: u32) -> i32 {
    let advance = x87_add(
        f64::from(e.mem.f32(letter + 0x24)),
        f64::from(e.mem.f32(letter + 0x30)),
    );
    super::tile_text::truncate(e, advance)
}

fn signed_letter(font_data: u32, c: i8) -> u32 {
    font_data.wrapping_add(FONT_LETTERS).wrapping_add(
        (u32::from_ne_bytes(i32::from(c).to_ne_bytes())).wrapping_mul(FONT_LETTER_SIZE),
    )
}

fn finish_line(e: &mut Engine, lines_list: u32, width_at: u32, widest: &mut i32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00af_25b0,
        crate::dispatch::platform::add_tail(
            e,
            crate::word_as(lines_list),
            crate::word_as(width_at)
        )
    );
    let width = e.mem.i32(width_at);
    *widest = if *widest > width { *widest } else { width };
}

fn store_point(e: &mut Engine, at: u32, point: [f32; 3]) {
    for (k, v) in (0u32..).zip(point.iter()) {
        e.mem.set_f32(at + 4 * k, x87_quiet(*v));
    }
}

fn store_quad_triangles(e: &mut Engine, data: u32, index: u32) {
    let base = index.wrapping_mul(4);
    let list = typed_call!(
        crate::scene::FAMILY,
        0x00a7_b850,
        crate::scene::helpers::tri_list(e, crate::word_as(data))
    );
    let at = list.wrapping_add(index.wrapping_mul(6).wrapping_mul(2));
    for (k, add) in (0u32..).zip([0u32, 1, 2, 2, 1, 3].iter()) {
        e.mem
            .set_u16(at + 2 * k, crate::word_as(base.wrapping_add(*add)));
    }
}

fn array_bytes(count: u32, size: u32) -> u32 {
    count.saturating_mul(size)
}

fn set_interface_text_name(e: &mut Engine, object: u32) {
    let handle = e
        .call(NI_FIXED_STRING_CREATE, &args![INTERFACE_TEXT_NAME])
        .u32();
    super::tile_image::release_after_use(e, handle, |e, local| {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(object), crate::word_as(local))
        );
    });
}

fn font_texture(e: &Engine, this: Ptr<Font>) -> u32 {
    let property = e.mem.u32(this.addr() + 0x0c);
    let maps = e.mem.u32(property + 0x20);
    let map = e.mem.u32(maps);
    if map != 0 {
        e.mem.u32(map + 8)
    } else {
        0
    }
}

fn attach_tile_shader(e: &mut Engine, shape: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xb0)
    );
    let property = if block != 0 {
        engine_core::typed_call!(crate::shader::FAMILY, 0x00bb_7c30, crate::shader::tile_property::construct(e, crate::word_as(block), crate::word_as(0u32)); words block, 0u32).addr()
    } else {
        0
    };
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(shape),
            crate::word_as(property)
        )
    );
    property
}

fn new_quad_shape(e: &mut Engine, quads: u32) -> u32 {
    let vertex_count = quads.wrapping_mul(4);

    let vertices = e
        .call(
            ALLOCATE,
            &args![MEMORY_MANAGER, array_bytes(vertex_count, 0x0c)],
        )
        .u32();
    let uvs = e
        .call(
            ALLOCATE,
            &args![MEMORY_MANAGER, array_bytes(vertex_count, 8)],
        )
        .u32();
    let triangles = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(
            e,
            crate::word_as(quads.wrapping_mul(6).wrapping_shl(1))
        )
    )
    .addr();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xd4)
    );
    if block != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY, 0x00c5_cf30,
            crate::scene::bsscissortrishape::bs_scissor_tri_shape_bs_scissor_tri_shape(e,
                crate::word_as(block),
                crate::word_as(vertex_count & 0xffff),
                crate::word_as(vertices),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(uvs),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(quads.wrapping_shl(1)),
                crate::word_as(triangles),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            ); registers block, vertex_count & 0xffff, vertices, 0u32, 0u32, uvs, 1u32, 0u32, quads.wrapping_shl(1), triangles, 0u32, 0u32, 0u32, 0u32
        )
        .u32()
    } else {
        0
    }
}

fn file_read(e: &mut Engine, file: u32, buffer: u32, size: u32) {
    let read = e.mem.u32(file + 8);
    let n = e.with_stack(4, |e, one| {
        e.mem.set_u32(one.addr(), 1);
        e.call(read, &args![file, buffer, size, one, 1u32]).u32()
    });
    let pos = e.mem.u32(file + 4).wrapping_add(n);
    e.mem.set_u32(file + 4, pos);
}

fn load_letter_metrics(e: &mut Engine, this: Ptr<Font>, tallest: &mut f32) {
    for i in 0..0x100u32 {
        let data = e.get(this, Font::pFontData);
        let at = data.wrapping_add(i * 0x38);
        let reach =
            crate::native::to_float(f64::from(e.mem.f32(data)) - f64::from(e.mem.f32(at + 0x15c)));
        let reach = crate::native::to_float(f64::from(reach) + f64::from(e.mem.f32(at + 0x150)));
        let height = x87_quiet(e.get(this, Font::fFontHeight));
        let keep = (f64::from(reach)) < f64::from(height);
        e.set(this, Font::fFontHeight, if keep { height } else { reach });

        let data = e.get(this, Font::pFontData);
        let letter_height = x87_quiet(e.mem.f32(data.wrapping_add(i * 0x38) + 0x150));
        let keep = f64::from(letter_height) < f64::from(*tallest);
        *tallest = x87_quiet(if keep { *tallest } else { letter_height });

        let drop = x87_quiet(e.get(this, Font::fMaxDrop));
        let data = e.get(this, Font::pFontData);
        let at = data.wrapping_add(i * 0x38);
        let candidate = crate::native::to_float(
            f64::from(e.mem.f32(at + 0x15c)) - f64::from(e.mem.f32(at + 0x150)),
        );
        let replace = candidate.partial_cmp(&drop) != Some(std::cmp::Ordering::Greater);
        e.set(this, Font::fMaxDrop, if replace { candidate } else { drop });
    }
}

fn copy_data_float(e: &mut Engine, data: u32, from: u32, to: u32) {
    let v = x87_quiet(e.mem.f32(data + from));
    e.mem.set_f32(data + to, v);
}

fn load_font_texture(e: &mut Engine, this: Ptr<Font>, index: u32) -> bool {
    e.with_stack(0x114, |e, locals| {
        let path = locals.addr();
        let header = path + 0x100;
        let prefs = path + 0x108;
        let data = e.get(this, Font::pFontData);
        let texture_name = data
            .wrapping_add(0x0c)
            .wrapping_add(index.wrapping_mul(0x24));
        typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![path, 0x100u32, FONT_TEXTURE_PATH_FORMAT, texture_name]); words path, 0x100u32, FONT_TEXTURE_PATH_FORMAT, texture_name);
        let file = typed_call!(crate::archives::FAMILY, 0x00af_df20, crate::archives::finder::get_file_ov2(e, crate::word_as(path), 0, 0x4000, 2));
        if file == 0 || e.mem.u8(file + 0x2c) == 0 {
            e.call(PRINT_MESSAGE, &args![TEXTURE_NOT_FOUND_FORMAT, path]);
            super::menu_archive::delete_file(e, file);
            return false;
        }
        file_read(e, file, header, 8);
        e.mem.set_u32(prefs, 6);
        e.mem.set_u32(prefs + 4, 3);
        e.mem.set_u32(prefs + 8, 2);
        let block = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x74));
        let pixels = if block != 0 {
            let width = e.mem.u32(header);
            let height = e.mem.u32(header + 4);
            typed_call!(crate::nimain::FAMILY, 0x00a7_c190, crate::nimain::pixel_data::sized_constructor(e, crate::word_as(block), crate::word_as(width), crate::word_as(height), crate::word_as(FONT_PIXEL_FORMAT), 1, 1)).addr()
        } else {
            0
        };
        let size = e
            .mem
            .u32(header)
            .wrapping_mul(e.mem.u32(header + 4))
            .wrapping_shl(2);


        let offsets = e.mem.u32(pixels + 0x5c);
        let faces = e.mem.u32(pixels + 0x60);
        let _ = e.mem.u32(offsets.wrapping_add(faces.wrapping_mul(4)));
        let buffer = e.mem.u32(pixels + 0x50).wrapping_add(e.mem.u32(offsets));
        file_read(e, file, buffer, size);
        e.mem.set_u8(pixels + 0x70, 1);
        let block = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x30));
        let texture = if block != 0 {
            let file_name = e.get(this, Font::pFontFile);
            let handle = if file_name == 0 {
                e.global::<u32>(NI_FIXED_STRING_EMPTY)
            } else {
                e.call(NI_FIXED_STRING_CREATE, &args![file_name]).u32()
            };
            let mut texture = 0;
            super::tile_image::release_after_use(e, handle, |e, local| {
                texture = typed_call!(crate::nimain::FAMILY, 0x00a6_abb0, crate::nimain::texturing_property::construct_from_file(e, crate::word_as(block), crate::word_as(pixels), crate::word_as(local), crate::word_as(prefs))).addr();
            });
            texture
        } else {
            0
        };
        super::menu_archive::delete_file(e, file);
        typed_call!(crate::forms::FAMILY, 0x0060_aeb0, crate::forms::actor_forms::tesnpc_update_operator_new(e, crate::word_as(texture), 1));
        let slot = this.addr() + 0x0c + index.wrapping_mul(4);
        typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(texture)));
        true
    })
}

fn string_length(e: &mut Engine, text: Ptr<BSStringT>) -> u32 {
    if e.get(text, BSStringT::sLen) == 0xffff {
        let s = e.get(text, BSStringT::pString);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(s))
        )
    } else {
        u32::from(e.get(text, BSStringT::sLen))
    }
}

fn guarded_at(e: &Engine, text: Ptr<BSStringT>, i: u32) -> u32 {
    let s = e.get(text, BSStringT::pString);
    s.wrapping_add(if s != 0 { i } else { 0 })
}

fn manager_font(e: &Engine, index: i32) -> u32 {
    let manager: u32 = e.global(FONT_MANAGER_INSTANCE);
    e.mem
        .u32(manager.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(4)))
}

fn letter_extent(e: &Engine, at: u32) -> f32 {
    let width = x87_add(
        f64::from(e.mem.f32(at + 0x2c)),
        f64::from(e.mem.f32(at + 0x24)),
    );
    crate::native::to_float(x87_add(width, f64::from(e.mem.f32(at + 0x30))))
}

fn x87_keep_larger(current: f32, candidate: f32) -> f32 {
    if (f64::from(candidate)) < f64::from(current) {
        x87_quiet(current)
    } else {
        x87_quiet(candidate)
    }
}

fn add_dash_extent(e: &Engine, letters: u32, value: f64) -> f64 {
    let left = x87_add(value, f64::from(e.mem.f32(letters + 0xa04)));
    let right = x87_add(left, f64::from(e.mem.f32(letters + 0x9fc)));
    x87_add(right, f64::from(e.mem.f32(letters + 0xa08)))
}

fn new_text_doc(e: &mut Engine, info: Ptr<ManagerTextData>) -> Ptr<TextDoc> {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x18u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    let page_num = e.get(info, ManagerTextData::iPageNum);
    let height = e.get(info, ManagerTextData::iHeight);
    let width = e.get(info, ManagerTextData::iWidth);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_b940,
        crate::dispatch::templates::init_text_list(e, crate::word_as(block))
    );
    let doc: Ptr<TextDoc> = Ptr::new(block);
    e.set(doc, TextDoc::iPageWidth, width);
    e.set(doc, TextDoc::iPageHeight, height);
    e.set(doc, TextDoc::iPageNum, page_num);
    doc
}

fn store_page_measurements(e: &mut Engine, info: Ptr<ManagerTextData>, doc: Ptr<TextDoc>) {
    let pages = i32::from_ne_bytes(e.mem.u32(doc.addr() + 8).to_ne_bytes());
    e.set(info, ManagerTextData::iNumPages, pages);
    let page = typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_8ff0,
        crate::dispatch::font::current_page(e, crate::word_as(doc))
    );
    if page == 0 {
        return;
    }
    e.set(info, ManagerTextData::iHeight, 0);
    e.set(info, ManagerTextData::iWidth, 0);
    let mut node = e.mem.u32(page);
    while node != 0 {
        let line = e.mem.u32(node + 8);
        node = e.mem.u32(node);
        let height = e
            .mem
            .i32(line + 0x14)
            .wrapping_add(e.mem.i32(line + 0x1c))
            .wrapping_add(e.get(info, ManagerTextData::iHeight));
        e.set(info, ManagerTextData::iHeight, height);
        let line_width = e.mem.i32(line + 0x0c);
        let width = e.get(info, ManagerTextData::iWidth);
        e.set(
            info,
            ManagerTextData::iWidth,
            if width > line_width {
                width
            } else {
                line_width
            },
        );
    }
    let lines = e.mem.i32(page + 8);
    e.set(info, ManagerTextData::iNumLines, lines);
}

struct Hypertext {
    this: Ptr<FontManager>,
    buffer: u32,
    pos: u32,
    kind: u32,
    character: u32,
    run: Ptr<BSStringT>,
    tag: Ptr<BSStringT>,
    name: Ptr<BSStringT>,
    value: Ptr<BSStringT>,
    collected: Ptr<BSStringT>,
    temporary: Ptr<BSStringT>,
    data: Ptr<CharData>,
    doc: Ptr<TextDoc>,
    pending_image: bool,
    skipped: i32,
    new_page: u8,
    icons: u32,
}
impl Hypertext {
    fn kind(&self, e: &Engine) -> u32 {
        e.mem.u32(self.kind)
    }

    fn skip(&self, e: &mut Engine, stop: u32, accept: u32) {
        typed_call!(
            FAMILY,
            0x00a1_6ea0,
            manager_collect_to(
                e,
                self.this,
                self.temporary,
                self.buffer,
                Ptr::new(self.pos),
                stop,
                accept,
                Ptr::new(self.kind),
                Ptr::new(self.character),
                0
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(self.temporary),
                Ptr::new(0),
                0
            )
        );
    }

    fn collect(&self, e: &mut Engine, into: Ptr<BSStringT>, stop: u32) {
        let r = typed_call!(
            FAMILY,
            0x00a1_6ea0,
            manager_collect_to(
                e,
                self.this,
                self.temporary,
                self.buffer,
                Ptr::new(self.pos),
                stop,
                0,
                Ptr::new(self.kind),
                Ptr::new(self.character),
                1
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8470,
            crate::extra_data::object_templates::bs_string_t_set(
                e,
                crate::word_as(into),
                crate::word_as(r)
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(self.temporary),
                Ptr::new(0),
                0
            )
        );
    }

    fn upper(&self, e: &mut Engine, string: Ptr<BSStringT>) {
        let mut k: u32 = 0;
        while k < string_length(e, string) {
            let at = guarded_at(e, string, k);
            let c = e.mem.i8(at);
            let upper = typed_call!(
                crate::crt::FAMILY,
                0x00ec_a7f4,
                crate::crt::string::toupper(e, crate::word_as(i32::from(c)))
            );
            e.mem.set_u8(at, upper.to_le_bytes()[0]);
            k += 1;
        }
    }

    fn equals(&self, e: &mut Engine, string: Ptr<BSStringT>, text: u32) -> bool {
        u32::from_ne_bytes(typed_call!(crate::magic::FAMILY, 0x0040_8a80, crate::magic::effect_setting::str_cmp(e, crate::word_as(string), crate::word_as(text), crate::word_as(1u32)); words string, text, 1u32).to_ne_bytes()) == 0
    }

    fn add_copy(&mut self, e: &mut Engine) {
        let copy = typed_call!(FAMILY, 0x00a1_b660, copy_char(e, self.data));
        typed_call!(
            FAMILY,
            0x00a1_9a10,
            manager_text_doc_add_char(
                e,
                self.doc,
                copy.addr(),
                u32::from_ne_bytes(self.skipped.to_ne_bytes()),
                self.new_page
            )
        );
        self.skipped = 0;
        self.new_page = 0;
    }

    fn flush_image(&mut self, e: &mut Engine) {
        self.pending_image = false;
        e.set(self.data, CharData::cChar, 0);
        self.add_copy(e);
        let file = self.data.at(CharData::xFilename);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(file),
                crate::word_as(EMPTY_TEXT),
                0
            )
        );
    }

    fn hex_digit(&self, e: &mut Engine, index: u32) -> i32 {
        let at = guarded_at(e, self.value, index);
        let c = i32::from(e.mem.i8(at));
        let upper = i32::from_ne_bytes(
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_a7f4,
                crate::crt::string::toupper(e, crate::word_as(c))
            )
            .to_ne_bytes(),
        );
        let at = guarded_at(e, self.value, index);
        let c = i32::from(e.mem.i8(at));
        let again = i32::from_ne_bytes(
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_a7f4,
                crate::crt::string::toupper(e, crate::word_as(c))
            )
            .to_ne_bytes(),
        );
        if upper < 0x41 {
            again.wrapping_sub(0x30)
        } else {
            again.wrapping_sub(0x37)
        }
    }

    fn color_component(&self, e: &mut Engine, index: u32) -> i32 {
        let high = self.hex_digit(e, index).wrapping_shl(4);
        let value = high.wrapping_add(self.hex_digit(e, index + 1));
        let value = if value > 0 { value } else { 0 };
        if value < 0xff {
            value
        } else {
            0xff
        }
    }

    fn apply_attribute(&mut self, e: &mut Engine) {
        if self.equals(e, self.tag, TAG_IMG) {
            self.pending_image = true;
            if self.equals(e, self.name, ATTR_SRC) {
                let file = self.data.at(CharData::xFilename);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_8470,
                    crate::extra_data::object_templates::bs_string_t_set(
                        e,
                        crate::word_as(file),
                        crate::word_as(self.value)
                    )
                );
            } else if self.equals(e, self.name, ATTR_WIDTH) {
                let s = e.get(self.value, BSStringT::pString);
                let w = self.data.addr() + 0x24;
                typed_call!(crate::crt::FAMILY, 0x00ec_a4a6, crate::crt::scanf::sscanf_entry(e,&args![s, PERCENT_I, w]); words s, PERCENT_I, w);
            } else if self.equals(e, self.name, ATTR_HEIGHT) {
                let s = e.get(self.value, BSStringT::pString);
                let h = self.data.addr() + 0x28;
                typed_call!(crate::crt::FAMILY, 0x00ec_a4a6, crate::crt::scanf::sscanf_entry(e,&args![s, PERCENT_I, h]); words s, PERCENT_I, h);
                e.set(self.data, CharData::iDrop, 0);
            }
        } else if self.pending_image {
            self.flush_image(e);
        }
        if self.equals(e, self.tag, TAG_DIV) {
            self.skipped = self.skipped.wrapping_add(1);
            if self.equals(e, self.name, ATTR_ALIGN) {
                if self.equals(e, self.value, VALUE_LEFT) {
                    e.set(self.data, CharData::iJustification, 1);
                } else if self.equals(e, self.value, VALUE_CENTER) {
                    e.set(self.data, CharData::iJustification, 2);
                } else if self.equals(e, self.value, VALUE_RIGHT) {
                    e.set(self.data, CharData::iJustification, 4);
                }
            }
        } else if self.equals(e, self.tag, TAG_FONT) {
            if self.equals(e, self.name, ATTR_FACE) {
                for i in 0..8i32 {
                    let font = e
                        .mem
                        .u32(self.this.addr() + 4 * u32::from_ne_bytes(i.to_ne_bytes()));
                    let file = e.mem.u32(font + 4);
                    let s = e.get(self.value, BSStringT::pString);
                    let mut matched = u32::from_ne_bytes(
                        typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_68e4,
                            crate::crt::string::stricmp(e, crate::word_as(s), crate::word_as(file))
                        )
                        .to_ne_bytes(),
                    ) == 0;
                    if !matched {
                        let s = e.get(self.value, BSStringT::pString);
                        matched = i.wrapping_add(1)
                            == typed_call!(
                                crate::crt::FAMILY,
                                0x00ec_a6d3,
                                crate::crt::str2::atol(e, crate::word_as(s))
                            );
                    }
                    if matched {
                        e.set(self.data, CharData::iFontIndex, i);
                        let c = e.get(self.data, CharData::cChar);
                        typed_call!(FAMILY, 0x00a1_b7f0, set_char(e, self.data, c));
                        break;
                    }
                }
            }
            if self.equals(e, self.name, ATTR_COLOR) && string_length(e, self.value) == 6 {
                let red = self.color_component(e, 0);
                let green = self.color_component(e, 2);
                let blue = self.color_component(e, 4);
                let scale: f64 = e.global(COLOR_SCALE);
                let color = [
                    (x87_step(f64::from(red)) / scale).single(),
                    (x87_step(f64::from(green)) / scale).single(),
                    (x87_step(f64::from(blue)) / scale).single(),
                    1.0,
                ];
                for (k, v) in (0u32..).zip(color.iter()) {
                    e.mem.set_f32(self.data.addr() + 8 + 4 * k, *v);
                }
            }
        }
    }
}

fn is_text_char(e: &Engine, data: u32) -> bool {
    let file = e.mem.u32(data + 0x1c);
    file == 0 || e.mem.u8(file) == 0
}

fn count_font_char(e: &mut Engine, page: u32, data: u32) {
    let font = e.mem.u32(data);
    let at = page.wrapping_add(0x20).wrapping_add(font.wrapping_mul(4));
    let n = e.mem.i32(at).wrapping_add(1);
    e.mem.set_i32(at, n);
}

fn new_line_after(e: &mut Engine, line: Ptr<TextLine>, char_data: u32) -> u32 {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x30u32]).u32();
    let new_line = if block != 0 {
        let page = e.get(line, TextLine::pPage);
        let width = e.get(line, TextLine::iPageWidth);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_bd40,
            crate::dispatch::font::init_line(
                e,
                crate::word_as(block),
                crate::word_as(page),
                crate::word_as(char_data),
                crate::word_as(0u32),
                crate::word_as(width)
            )
        )
        .cast::<TextLine>()
        .addr()
    } else {
        0
    };
    let font = e.mem.u32(char_data);
    let rise: i32 = e.global(FONT_LINE_RISES.wrapping_add(font.wrapping_mul(4)));
    e.mem.set_i32(new_line + 0x14, rise);
    new_line
}

fn relayout_line(e: &mut Engine, line: Ptr<TextLine>) {
    let mut node = e.mem.u32(line.addr());
    while node != 0 {
        let c = e.mem.u32(node + 8);
        node = e.mem.u32(node);
        let x = e
            .get(line, TextLine::iWidth)
            .wrapping_add(e.mem.i32(c + 0x30));
        e.mem.set_i32(c + 0x34, x);
        let width = e
            .get(line, TextLine::iWidth)
            .wrapping_add(e.mem.i32(c + 0x24));
        e.set(line, TextLine::iWidth, width);
    }
}

fn keep_max(e: &mut Engine, line: Ptr<TextLine>, field: Field<TextLine, i32>, value: i32) {
    let current = e.get(line, field);
    e.set(line, field, if current > value { current } else { value });
}

fn scaled_uv(scale: f32, size: i32, dimension: u32) -> f32 {
    let scaled = x87_mul(f64::from(scale), f64::from(size));
    crate::native::to_float(x87_div(scaled, f64::from(dimension)))
}

fn release_reference(e: &mut Engine, object: u32) {
    if object != 0 {
        let count = e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32();
        if count == 0 {
            e.vcall(object, 4, &args![]);
        }
    }
}

fn attach_rendered(e: &mut Engine, out: u32, shape: u32) {
    compute_geometry_bound(e, shape);
    for k in 0..3 {
        let v: u32 = e.global(DIMENSIONS_START + 4 * k);
        e.mem.set_u32(shape + 0x58 + 4 * k, v);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(shape))
    );
    e.with_stack(0x0c, |e, update| {
        e.mem.set_f32(update.addr(), 0.0);
        for k in 4..9 {
            e.mem.set_u8(update.addr() + k, 0);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(shape), crate::word_as(update))
        );
    });
    e.vcall(out, 0xdc, &args![shape, 1u32]);
}

// Typed from 00a12370
pub fn get_line_offsets(
    e: &mut Engine,
    this: Ptr<Font>,
    text: u32,
    offset: Ptr,
    _unused_3: u32,
    flags: u32,
    line: u32,
) {
    let entry = e.mem.f32(offset.addr());
    let zero: f64 = e.global(ZERO_DOUBLE);

    let not_above = f64::from(entry).partial_cmp(&zero) != Some(std::cmp::Ordering::Greater);
    let limit = if not_above {
        x87_quiet(e.global::<f32>(FLOAT_MAX))
    } else {
        x87_quiet(entry)
    };

    let measure = |e: &mut Engine| {
        let manager: u32 = e.global(FONT_MANAGER_INSTANCE);
        let font_num = e.get(this, Font::iFontNum);
        e.with_stack(0x0c, |e, result| {
            let r = typed_call!(
                FAMILY,
                0x00a1_b020,
                manager_calculate_string_dimensions(
                    e,
                    Ptr::new(manager),
                    result,
                    text,
                    font_num,
                    limit,
                    i32::from_ne_bytes(line.to_ne_bytes())
                )
            );
            e.mem.f32(r.addr())
        })
    };
    match flags & 0xf {
        2 => {
            let width = measure(e);
            let two: f64 = e.global(TWO_DOUBLE);
            e.mem
                .set_f32(offset.addr(), (-x87_step(f64::from(width)) / two).single());
        }
        4 => {
            let width = measure(e);
            e.mem.set_f32(offset.addr(), x87_quiet(-width));
        }
        _ => e.mem.set_f32(offset.addr(), 0.0),
    }
}

// Typed from 00a12460
#[allow(clippy::too_many_arguments)]
pub fn make_string(
    e: &mut Engine,
    this: Ptr<Font>,
    x: f32,
    y: f32,
    z: f32,
    text: Ptr<BSStringT>,
    width: Ptr,
    flags: u32,
    shape_arg: u32,
    raise: u8,
    shape_flag: u8,
) -> u32 {
    let length = |e: &mut Engine| -> u32 {
        if e.get(text, BSStringT::sLen) == 0xffff {
            let s = e.get(text, BSStringT::pString);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6130,
                crate::crt::string::strlen(e, crate::word_as(s))
            )
        } else {
            u32::from(e.get(text, BSStringT::sLen))
        }
    };
    if length(e) == 0 || e.get(this, Font::pFontData) == 0 {
        return 0;
    }

    e.with_stack(0x28, |e, locals| {
        let cursor = locals.addr();
        let depth_at = cursor + 4;
        let line_y_at = cursor + 8;
        let offset = cursor + 0x0c;
        let unused = cursor + 0x10;
        let rect = cursor + 0x14;
        let character = cursor + 0x24;

        e.mem.set_f32(
            offset,
            crate::native::to_float(f64::from(e.mem.i32(width.addr()))),
        );
        let s = e.get(text, BSStringT::pString);
        typed_call!(
            FAMILY,
            0x00a1_2370,
            get_line_offsets(e, this, s, Ptr::new(offset), unused, flags, 0)
        );
        e.mem.set_f32(
            cursor,
            crate::native::to_float(f64::from(x) + f64::from(e.mem.f32(offset))),
        );
        e.mem.set_f32(line_y_at, x87_quiet(y));
        e.mem.set_f32(depth_at, x87_quiet(z));
        if raise != 0 {
            let data = e.get(this, Font::pFontData);
            let rise = x87_sub(
                f64::from(e.mem.f32(data + 0x850)),
                f64::from(e.mem.f32(data)),
            );
            let line_y = x87_sub(f64::from(e.mem.f32(line_y_at)), x87_add(rise, rise));
            e.mem.set_f32(line_y_at, crate::native::to_float(line_y));
        }

        let mut count: u32 = 0;
        loop {
            let len = length(e);
            if count >= len {
                break;
            }
            let s = e.get(text, BSStringT::pString);
            if guarded_byte(e, s, count) == 0 {
                break;
            }
            count += 1;
        }
        if count == 0 {
            return 0;
        }

        let shape = typed_call!(
            FAMILY,
            0x00a1_4a20,
            make_tri_shape(e, this, count, shape_arg, shape_flag)
        );
        e.mem.set_f32(shape + 0x58, x87_quiet(x));
        let depth = x87_quiet(e.mem.f32(depth_at));
        e.mem.set_f32(shape + 0x5c, depth);
        let line_y = x87_quiet(e.mem.f32(line_y_at));
        e.mem.set_f32(shape + 0x60, line_y);
        let mut current_rect: u32 = 0;
        e.mem.set_f32(rect, 0.0);
        e.mem.set_f32(rect + 4, 0.0);
        e.mem.set_f32(rect + 8, 1.0);
        e.mem.set_f32(rect + 0x0c, 1.0);
        e.mem.set_i32(width.addr(), 0);
        let start = x87_quiet(e.mem.f32(cursor));
        let mut index: u32 = 0;
        let mut i: u32 = 0;
        loop {
            let s = e.get(text, BSStringT::pString);
            let c = guarded_byte(e, s, i);
            if c == 0 {
                break;
            }
            if c == 3 {
                current_rect = 0;
            }
            if c == b'\t' {
                let at = x87_quiet(e.mem.f32(cursor));
                let tab = f64::from(e.global::<f32>(TAB_WIDTH_FLOAT));
                let rem = crate::native::to_float(typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_9130,
                    crate::crt::crt_d::fmod(e, f64::from(at), tab)
                ));
                let tab_double: f64 = e.global(TAB_WIDTH_DOUBLE);
                let next = x87_add(
                    x87_sub(tab_double, f64::from(rem)),
                    f64::from(e.mem.f32(cursor)),
                );
                e.mem.set_f32(cursor, crate::native::to_float(next));
            } else if c == b'\n' {
                e.mem.set_f32(
                    offset,
                    crate::native::to_float(f64::from(e.mem.i32(width.addr()))),
                );
                let s = e.get(text, BSStringT::pString);
                typed_call!(
                    FAMILY,
                    0x00a1_2370,
                    get_line_offsets(e, this, s, Ptr::new(offset), unused, flags, i + 1)
                );
                e.mem.set_f32(cursor, x87_quiet(e.mem.f32(offset)));
                let data = e.get(this, Font::pFontData);
                let line_y = (x87_step(f64::from(e.mem.f32(line_y_at)))
                    - f64::from(e.mem.f32(data)))
                .value();
                e.mem.set_f32(line_y_at, crate::native::to_float(line_y));
            }
            let s = e.get(text, BSStringT::pString);
            let c = guarded_byte(e, s, i);
            e.mem.set_u8(character, c);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_22b0,
                crate::dispatch::font::convert_quote(e, crate::word_as(character))
            );
            if i32::from(e.mem.u8(character)) > 0x100 {
                e.mem.set_u8(character, 0);
            }
            let data = e.get(this, Font::pFontData);
            let char_letter = letter(data, e.mem.u8(character));
            typed_call!(
                FAMILY,
                0x00a1_42d0,
                add_char(
                    e,
                    this,
                    char_letter,
                    index,
                    shape,
                    Ptr::new(cursor),
                    current_rect
                )
            );
            index += 1;
            let widest = e.mem.i32(width.addr());
            let moved = x87_sub(f64::from(e.mem.f32(cursor)), f64::from(start));
            let travel = super::tile_text::truncate(e, moved);
            e.mem
                .set_i32(width.addr(), if travel > widest { travel } else { widest });
            let s = e.get(text, BSStringT::pString);
            if guarded_byte(e, s, i) == 2 {
                current_rect = rect;
            }
            i += 1;
        }
        compute_geometry_bound(e, shape);
        shape
    })
}

// Typed from 00a12880
#[allow(clippy::too_many_arguments)]
pub fn create_text(
    e: &mut Engine,
    this: Ptr<Font>,
    text: Ptr,
    width: Ptr,
    height: Ptr,
    line_start: i32,
    line_end: i32,
    alignment: i32,
    separator: u8,
    shape_arg: u32,
    shape_out: Ptr,
    icons_out: Ptr,
) {
    if e.mem.i32(height.addr()) == 0 {
        e.mem.set_i32(height.addr(), 0x7fff_ffff);
    }
    let line_end = if line_end == 0 { 0x7fff_ffff } else { line_end };
    let manager: u32 = e.global(FONT_MANAGER_INSTANCE);
    let font_num = e.get(this, Font::iFontNum);
    let padding = typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_b3a0,
        crate::dispatch::font::line_padding(e, crate::word_as(manager), crate::word_as(font_num))
    );

    e.with_stack(0x34, |e, locals| {
        let data_ptr: Ptr<TextData> = locals.cast();
        let cursor = locals.addr() + 0x28;
        let w = e.mem.i32(width.addr());
        let h = e.mem.i32(height.addr());
        typed_call!(
            crate::interface::FAMILY,
            0x0075_9330,
            crate::interface::unplaced_a_012::font_text_data_ctor(
                e,
                data_ptr.cast(),
                crate::word_as(w),
                crate::word_as(h),
                crate::word_as(line_start),
                crate::word_as(line_end),
                u32::from(separator),
            );
            words data_ptr, w, h, line_start, line_end, u32::from(separator)
        );
        let source = e.mem.u32(text.addr());
        typed_call!(FAMILY,0x00a1_2fb0,prep_text(e,this,source,data_ptr));
        let measured_width = e.get(data_ptr, TextData::iWidth);
        e.mem.set_i32(width.addr(), measured_width);
        let measured_height = e.get(data_ptr, TextData::iHeight);
        e.mem.set_i32(height.addr(), measured_height);
        let widths = data_ptr.addr() + 0x20;

        let mut line: i32 = 0;
        let first = aligned_line_start(e, widths, alignment, 0).unwrap_or(0);
        e.mem.set_f32(cursor, crate::native::to_float(f64::from(first)));
        let font_data = e.get(this, Font::pFontData);
        let top = x87_sub(f64::from(e.mem.f32(font_data)), f64::from(e.get(this, Font::fFontHeight)));
        let y_at = cursor + 8;
        e.mem.set_f32(y_at, crate::native::to_float(x87_add(top, top)));
        e.mem.set_f32(cursor + 4, 0.0);
        let count = u32::from_ne_bytes(e.get(data_ptr, TextData::iCharCount).to_ne_bytes());
        let shape = typed_call!(FAMILY,0x00a1_4a20,make_tri_shape(e,this,count,shape_arg,1));
        e.mem.set_u32(shape_out.addr(), shape);
        let position = [
            0.0f32,
            x87_quiet(e.mem.f32(cursor + 4)),
            x87_quiet(e.mem.f32(y_at)),
        ];
        let shape = e.mem.u32(shape_out.addr());
        for (k, v) in (0u32..).zip(position.iter()) {
            e.mem.set_f32(shape + 0x58 + 4 * k, *v);
        }
        let icon_count = e.mem.u32(this.addr() + 0x4c);
        if icon_count != 0 {
            let icons = typed_call!(FAMILY,0x00a1_4da0,make_icons_tri_shape(e,this));
            e.mem.set_u32(icons_out.addr(), icons);
            let icons = e.mem.u32(icons_out.addr());
            for (k, v) in (0u32..).zip(position.iter()) {
                e.mem.set_f32(icons + 0x58 + 4 * k, *v);
            }
            let icons = e.mem.u32(icons_out.addr());
            let data = e.mem.u32(icons + 0xb8);
            typed_call!(crate::nimain::FAMILY, 0x00a6_7050, crate::nimain::geometry_data::set_consistency(e, crate::word_as(data), 0x4000));
        }
        let start = x87_quiet(e.mem.f32(cursor));
        let mut char_index: u32 = 0;
        let mut icon_index: u32 = 0;
        let mut i: u32 = 0;
        loop {
            let s = e.mem.u32(data_ptr.addr());
            let c = guarded_byte(e, s, i);
            if c == 0 {
                break;
            }
            if c == separator {
                line += 1;
                e.mem.set_f32(cursor, 0.0);
                if let Some(x) = aligned_line_start(e, widths, alignment, line) {
                    e.mem.set_f32(cursor, crate::native::to_float(f64::from(x)));
                }
                let font_data = e.get(this, Font::pFontData);
                let step = x87_add(f64::from(e.mem.f32(font_data)), f64::from(padding));
                let y = x87_sub(f64::from(e.mem.f32(y_at)), step);
                e.mem.set_f32(y_at, crate::native::to_float(y));
            } else if c == b'\t' {
                let at = x87_quiet(e.mem.f32(cursor));
                let tab = f64::from(e.global::<f32>(TAB_WIDTH_FLOAT));
                let rem = crate::native::to_float(typed_call!(crate::crt::FAMILY, 0x00ec_9130, crate::crt::crt_d::fmod(e, f64::from(at), tab)));
                let tab_double: f64 = e.global(TAB_WIDTH_DOUBLE);
                let next = x87_add(x87_sub(tab_double, f64::from(rem)), f64::from(e.mem.f32(cursor)));
                e.mem.set_f32(cursor, crate::native::to_float(next));
            }
            let s = e.mem.u32(data_ptr.addr());
            let raw = guarded_byte(e, s, i);
            let ch = e.with_stack(4, |e, p| {
                e.mem.set_u8(p.addr(), raw);
                typed_call!(crate::dispatch::FAMILY, 0x00a1_22b0, crate::dispatch::font::convert_quote(e, crate::word_as(p)));
                e.mem.u8(p.addr())
            });
            let ch = if i32::from(ch) > 0x100 { 0 } else { ch };
            if ch == 1 {
                if e.mem.u32(this.addr() + 0x4c) > 0 {
                    let icons = e.mem.u32(icons_out.addr());
                    typed_call!(FAMILY,0x00a1_4650,add_icon(e,this,icon_index,icons,Ptr::new(cursor)));
                    icon_index += 1;
                }
            } else {
                let font_data = e.get(this, Font::pFontData);
                let shape = e.mem.u32(shape_out.addr());
                typed_call!(FAMILY,0x00a1_42d0,add_char(e,this,letter(font_data, ch),char_index,shape,Ptr::new(cursor),shape_arg));
                char_index += 1;
            }
            let widest = e.mem.i32(width.addr());
            let moved = x87_sub(f64::from(e.mem.f32(cursor)), f64::from(start));
            let travel = super::tile_text::truncate(e, moved);
            e.mem
                .set_i32(width.addr(), if travel > widest { travel } else { widest });
            i += 1;
        }
        let shape = e.mem.u32(shape_out.addr());
        compute_geometry_bound(e, shape);
        let icons = e.mem.u32(icons_out.addr());
        if icons != 0 {
            compute_geometry_bound(e, icons);
        }
        let button_icons = this.at(Font::ButtonIcons);
        typed_call!(crate::dispatch::FAMILY, 0x00a1_bfa0, crate::dispatch::menu_arrays::clear_icons(e, crate::word_as(button_icons), crate::word_as(1u32)); words button_icons, 1u32);
        typed_call!(crate::interface::FAMILY, 0x0075_93e0, crate::interface::lifecycle::font_text_data_destructor(e, crate::word_as(data_ptr)));
    });
}

// Typed from 00a12fb0
pub fn prep_text(e: &mut Engine, this: Ptr<Font>, text: u32, data: Ptr<TextData>) {
    if text == 0 {
        return;
    }
    if e.get(data, TextData::iWidth) <= 0 {
        e.set(data, TextData::iWidth, 0x7fff_ffff);
    }
    if e.get(data, TextData::iHeight) <= 0 {
        e.set(data, TextData::iHeight, 0x7fff_ffff);
    }
    if e.get(data, TextData::iLineEnd) <= 0 {
        e.set(data, TextData::iLineEnd, 0x7fff_ffff);
    }
    let manager: u32 = e.global(FONT_MANAGER_INSTANCE);
    let font_num = e.get(this, Font::iFontNum);
    let padding = typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_b3a0,
        crate::dispatch::font::line_padding(e, crate::word_as(manager), crate::word_as(font_num))
    );

    e.with_stack(0x6ac, |e, locals| {
        let width_at = locals.addr();
        let break_width_at = width_at + 4;
        let name = width_at + 8;
        let out = width_at + 0x8c;
        let icon_name = width_at + 0x48c;
        let icon_copy = width_at + 0x594;
        let cleared = width_at + 0x698;
        let character = width_at + 0x6a8;
        let lines_list = data.addr() + 0x20;

        let mut wrap_pos: u32 = 0;
        let mut break_full_width: i32 = 0;
        let mut widest: i32 = 0;
        let font_data = e.get(this, Font::pFontData);
        let mut height = x87_quiet(e.mem.f32(font_data + 0x850));
        let mut lines: i32 = 1;
        let mut len = typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e, crate::word_as(text)));
        let line_end = e.get(data, TextData::iLineEnd);
        let size = len.wrapping_add(4);
        let mut source = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        typed_call!(crate::crt::FAMILY, 0x00ec_61c0, crate::crt::mem::memset(e, crate::word_as(source), 0, crate::word_as(size)));
        let size = len.wrapping_add(4);
        let mut dest = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        typed_call!(crate::crt::FAMILY, 0x00ec_61c0, crate::crt::mem::memset(e, crate::word_as(dest), 0, crate::word_as(size)));
        typed_call!(crate::crt::FAMILY, 0x00ec_623a, crate::crt::printf::sprintf_entry(e,&args![source, PERCENT_S, text]); words source, PERCENT_S, text);
        let mut pos: u32 = 0;
        let mut capacity = len.wrapping_add(4);
        let mut hyphen = false;
        e.mem.set_u8(out, 0);
        let mut replaced = false;

        let mut i: u32 = 0;
        while i < len {
            if e.mem.u8(source.wrapping_add(i)) != b'&' {
                let c = e.mem.u8(source.wrapping_add(i));
                e.mem.set_u8(dest.wrapping_add(pos), c);
                pos = pos.wrapping_add(1);
                i = i.wrapping_add(1);
                continue;
            }
            let mut j: i32 = 0;
            let mut skip: i32 = 1;
            let mut flag: u8 = 1;
            if e.mem.u8(source.wrapping_add(i).wrapping_add(1)) == b'-' {
                flag = 0;
                skip = 2;
            }
            let separator = e.get(data, TextData::cLineSep);
            loop {
                let at = source.wrapping_add(i).wrapping_add(u32::from_ne_bytes(j.to_ne_bytes()));
                if e.mem.u8(at.wrapping_add(u32::from_ne_bytes(skip.to_ne_bytes()))) == 0 || j >= 0x7f {
                    break;
                }
                let c = e.mem.u8(at);
                if c == b';' || c == b'\n' || c == separator {
                    break;
                }
                let copied = e.mem.u8(at.wrapping_add(u32::from_ne_bytes(skip.to_ne_bytes())));
                e.mem.set_u8(name.wrapping_add(u32::from_ne_bytes(j.to_ne_bytes())), copied);
                j += 1;
            }
            let end = if j != 0 { j - skip } else { j };
            e.mem.set_u8(name.wrapping_add(u32::from_ne_bytes(end.to_ne_bytes())), 0);
            let mut consumed = typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e, crate::word_as(name))).wrapping_add(1);
            if e.mem.u8(source.wrapping_add(i).wrapping_add(u32::from_ne_bytes(j.to_ne_bytes()))) == b';' {
                consumed = consumed.wrapping_add(u32::from_ne_bytes(skip.to_ne_bytes()));
            }
            let found = typed_call!(crate::interface::FAMILY, 0x0070_70c0, crate::interface::interface_cpp_p2::interface_find_text_replacement_string(e, crate::word_as(name), crate::word_as(out), 0x400, crate::word_as(u32::from(flag))); words name, out, 0x400u32, u32::from(flag))
                || typed_call!(crate::interface::FAMILY, 0x0070_73d0, crate::interface::interface_cpp_p2::fn_007073d0(e, crate::word_as(name), crate::word_as(out)));
            if found {
                let mut out_len = typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e, crate::word_as(out)));
                let mut growth = i32::from_ne_bytes(out_len.wrapping_sub(consumed).to_ne_bytes());
                if e.mem.u8(out.wrapping_add(out_len).wrapping_sub(1)) == b'\\' {
                    for k in 0..4 {
                        e.mem.set_f32(cleared + 4 * k, 0.0);
                    }
                    let mut k: u32 = 0;
                    while e.mem.u8(out.wrapping_add(k)) != b'\\' {
                        k = k.wrapping_add(1);
                    }
                    e.mem.set_u8(icon_name, 0);
                    typed_call!(crate::crt::FAMILY, 0x00ec_6370, crate::crt::string::strcpy(e, crate::word_as(icon_name), crate::word_as(out.wrapping_add(k).wrapping_add(1))));
                    let n = typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e, crate::word_as(icon_name)));
                    e.mem.set_u8(icon_name.wrapping_add(n).wrapping_sub(1), 0);
                    if e.get(this, Font::iFontNum) == 7 {
                        typed_call!(crate::crt::FAMILY, 0x00ec_65a6, crate::crt::string_b::strcpy_s(e, crate::word_as(icon_copy), 0x104, crate::word_as(icon_name)));
                        typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![icon_name, 0x104u32, GLOW_FORMAT, icon_copy]); words icon_name, 0x104u32, GLOW_FORMAT, icon_copy);
                    }
                    typed_call!(FAMILY,0x00a1_aee0,add_text_icon(e,this,icon_name));
                    e.mem.set_u8(out.wrapping_add(k), 1);
                    e.mem.set_u8(out.wrapping_add(k).wrapping_add(1), 0);
                    out_len = typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e, crate::word_as(out)));
                    growth = i32::from_ne_bytes(out_len.wrapping_sub(consumed).to_ne_bytes());
                }
                if growth > 0 {
                    capacity = capacity.wrapping_add(u32::from_ne_bytes(growth.to_ne_bytes()));
                    dest = e
                        .call(REALLOCATE, &args![MEMORY_MANAGER, dest, capacity])
                        .u32();
                }
                for k in 0..out_len {
                    let c = e.mem.u8(out.wrapping_add(k));
                    e.mem.set_u8(dest.wrapping_add(pos), c);
                    pos = pos.wrapping_add(1);
                }
                i = i.wrapping_sub(1).wrapping_add(consumed);
            } else {
                let c = e.mem.u8(source.wrapping_add(i));
                e.mem.set_u8(dest.wrapping_add(pos), c);
                pos = pos.wrapping_add(1);
            }
            replaced = true;
            i = i.wrapping_add(1);
        }
        e.mem.set_u8(dest.wrapping_add(pos), 0);
        if replaced {
            len = pos;
            source = e
                .call(
                    REALLOCATE,
                    &args![MEMORY_MANAGER, source, len.wrapping_add(4)],
                )
                .u32();
            typed_call!(crate::crt::FAMILY, 0x00ec_6370, crate::crt::string::strcpy(e, crate::word_as(source), crate::word_as(dest)));
        }

        e.mem.set_u8(dest, 0);
        pos = 0;
        let mut icon_index: u32 = 0;
        let separator = e.get(data, TextData::cLineSep);

        let next_line = |e: &Engine, height: f32| -> f32 {
            let font_data = e.mem.u32(this.addr() + 0x38);
            let step = x87_add(f64::from(e.mem.f32(font_data)), f64::from(padding));
            crate::native::to_float(x87_add(step, f64::from(height)))
        };
        let mut j: u32 = 0;
        while j < len && e.mem.u8(source.wrapping_add(j)) != 0 {
            let c = e.mem.u8(source.wrapping_add(j));
            if c == separator {
                e.mem.set_u8(dest.wrapping_add(pos), separator);
                pos = pos.wrapping_add(1);
                if pos >= capacity {
                    dest = e
                        .call(
                            REALLOCATE,
                            &args![MEMORY_MANAGER, dest, pos.wrapping_add(4)],
                        )
                        .u32();
                    capacity = pos.wrapping_add(4);
                }
                height = next_line(e, height);
                finish_line(e, lines_list, width_at, &mut widest);
                e.mem.set_i32(width_at, 0);
                wrap_pos = 0;
                lines = lines.wrapping_add(1);
            } else if c == b'\t' {
                let width = e.mem.i32(width_at);
                let next = (75i32.wrapping_sub(width.wrapping_rem(75))).wrapping_add(width);
                e.mem.set_i32(width_at, next);
                j = j.wrapping_add(1);
                continue;
            } else {
                e.mem.set_u8(character, c);
                typed_call!(crate::dispatch::FAMILY, 0x00a1_22b0, crate::dispatch::font::convert_quote(e, crate::word_as(character)));
                let mut ch = e.mem.u8(character);
                let font_data = e.get(this, Font::pFontData);
                let current = letter(font_data, ch);
                if ch == 1 {
                    let count = e.mem.u32(this.addr() + 0x4c);
                    if icon_index < count {
                        let icons = e.mem.u32(this.addr() + 0x48);
                        let icon = icons.wrapping_add(icon_index << 5);
                        let w = x87_quiet(e.mem.f32(icon));
                        e.mem.set_f32(current + 0x24, w);
                        let s = x87_quiet(e.mem.f32(icon.wrapping_add(0x0c)));
                        e.mem.set_f32(current + 0x30, s);
                    }
                    icon_index = icon_index.wrapping_add(1);
                }
                let advance = letter_advance(e, current);
                let width = advance.wrapping_add(e.mem.i32(width_at));
                e.mem.set_i32(width_at, width);
                if ch == b' ' {
                    wrap_pos = pos;
                    let advance = letter_advance(e, current);
                    e.mem.set_i32(break_width_at, width.wrapping_sub(advance));
                    break_full_width = width;
                    hyphen = false;
                } else if ch == b'~' {
                    wrap_pos = pos;
                    e.mem.set_i32(break_width_at, width);
                    break_full_width = width;
                    hyphen = true;
                    let advance = letter_advance(e, current);
                    e.mem.set_i32(width_at, width.wrapping_sub(advance));
                }
                if e.mem.i32(width_at) > e.get(data, TextData::iWidth) {
                    if wrap_pos != 0 && !hyphen {
                        if wrap_pos == pos {
                            ch = separator;
                        } else {
                            e.mem.set_u8(dest.wrapping_add(wrap_pos), separator);
                        }
                        height = next_line(e, height);
                        finish_line(e, lines_list, break_width_at, &mut widest);
                        wrap_pos = 0;
                        lines = lines.wrapping_add(1);
                        let width = e.mem.i32(width_at).wrapping_sub(break_full_width);
                        e.mem.set_i32(width_at, width);
                    } else {
                        let before_at = if wrap_pos != 0 {

                            hyphen = false;
                            capacity = capacity.wrapping_add(4);
                            dest = e
                                .call(REALLOCATE, &args![MEMORY_MANAGER, dest, capacity])
                                .u32();
                            typed_call!(crate::crt::FAMILY, 0x00ec_7230, crate::crt::mem::memmove(e, crate::word_as(dest.wrapping_add(wrap_pos).wrapping_add(2)), crate::word_as(dest.wrapping_add(wrap_pos)), crate::word_as(pos.wrapping_sub(wrap_pos))));
                            e.mem
                                .set_u8(dest.wrapping_add(wrap_pos).wrapping_add(1), b'\n');
                            e.mem.set_u8(dest.wrapping_add(wrap_pos), b'-');
                            pos = pos.wrapping_add(2);


                            dest.wrapping_sub(1)
                        } else {


                            if pos.wrapping_add(3) >= capacity {
                                dest = e
                                    .call(
                                        REALLOCATE,
                                        &args![MEMORY_MANAGER, dest, pos.wrapping_add(6)],
                                    )
                                    .u32();
                                capacity = pos.wrapping_add(6);
                            }
                            let at = dest.wrapping_add(pos);
                            let c0 = e.mem.u8(at);
                            e.mem.set_u8(at.wrapping_add(2), c0);
                            let c1 = e.mem.u8(at.wrapping_sub(1));
                            e.mem.set_u8(at.wrapping_add(1), c1);
                            e.mem.set_u8(at, b'\n');
                            e.mem.set_u8(at.wrapping_sub(1), b'-');
                            pos = pos.wrapping_add(2);
                            dest.wrapping_add(pos).wrapping_sub(1)
                        };
                        let font_data = e.get(this, Font::pFontData);
                        let dash = font_data.wrapping_add(0xb00);
                        height = next_line(e, height);
                        let advance = letter_advance(e, dash);
                        let width = e.mem.i32(width_at).wrapping_sub(advance);
                        e.mem.set_i32(width_at, width);
                        finish_line(e, lines_list, width_at, &mut widest);
                        wrap_pos = 0;
                        lines = lines.wrapping_add(1);
                        let font_data = e.get(this, Font::pFontData);
                        let before = e.mem.i8(before_at);
                        let width = letter_advance(e, signed_letter(font_data, before));
                        e.mem.set_i32(width_at, width);
                        let font_data = e.get(this, Font::pFontData);
                        let advance = letter_advance(e, letter(font_data, ch));
                        let width = advance.wrapping_add(e.mem.i32(width_at));
                        e.mem.set_i32(width_at, width);
                    }
                }
                if ch != b'~' {
                    e.mem.set_u8(dest.wrapping_add(pos), ch);
                    pos = pos.wrapping_add(1);
                }
                if pos >= capacity {
                    dest = e
                        .call(
                            REALLOCATE,
                            &args![MEMORY_MANAGER, dest, pos.wrapping_add(4)],
                        )
                        .u32();
                    capacity = pos.wrapping_add(4);
                }
            }
            if line_end > 0 && lines > line_end && pos != 0 {
                while e.mem.u8(dest.wrapping_add(pos)) != separator {
                    pos = pos.wrapping_sub(1);
                }
                e.mem.set_u8(dest.wrapping_add(pos), 0);
                let font_data = e.get(this, Font::pFontData);
                let step = x87_add(f64::from(e.mem.f32(font_data)), f64::from(padding));
                height = crate::native::to_float(x87_sub(f64::from(height), step));
                break;
            }
            j = j.wrapping_add(1);
        }

        let line_start = u32::from_ne_bytes(e.get(data, TextData::iLineStart).to_ne_bytes());
        if e.mem.u8(dest) != 0 && line_start != 0 {
            let mut kept: u32 = 0;
            let mut line: u32 = 0;
            let mut k: u32 = 0;
            while k < pos {
                let last = u32::from_ne_bytes(e.get(data, TextData::iLineEnd).to_ne_bytes());
                if line >= line_start && line < last {
                    let c = e.mem.u8(dest.wrapping_add(k));
                    e.mem.set_u8(dest.wrapping_add(kept), c);
                    kept = kept.wrapping_add(1);
                }
                if e.mem.u8(dest.wrapping_add(k)) == b'\n' {
                    line = line.wrapping_add(1);
                }
                k += 1;
            }
            e.mem.set_u8(dest.wrapping_add(kept), 0);
            pos = kept;
        }
        if e.mem.u8(dest) == 0 {
            e.mem.set_u8(dest, b' ');
            e.mem.set_u8(dest + 1, 0);
            pos = 1;
            lines = 1;
            let font_data = e.get(this, Font::pFontData);
            height = x87_quiet(e.mem.f32(font_data + 0x850));
            let space_width = f64::from(e.mem.f32(font_data + 0x84c));
            let width = super::tile_text::truncate(e, space_width);
            e.mem.set_i32(width_at, width);
        }
        finish_line(e, lines_list, width_at, &mut widest);
        e.mem.set_u8(dest.wrapping_add(pos), 0);
        typed_call!(crate::magic::FAMILY, 0x0040_37f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(data), crate::word_as(dest), 0));
        e.set(data, TextData::iWidth, widest);
        e.set(data, TextData::iHeight, engine_core::x87::fistp(f64::from(height)));
        e.set(data, TextData::iLineStart, 0);
        e.set(data, TextData::iLineEnd, lines);
        e.set(data, TextData::iCharCount, i32::from_ne_bytes(pos.to_ne_bytes()));
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, source]);
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, dest]);
    });
}

// Typed from 00a14170
pub fn measure_icon(e: &mut Engine, this: Ptr<Font>, out: Ptr, name: u32) {
    let out = out.addr();
    let first = x87_quiet(e.global::<f32>(ICON_FIRST));
    e.mem.set_f32(out, first);
    let height = x87_quiet(e.get(this, Font::fFontHeight));
    e.mem.set_f32(out + 8, height);
    let c0 = e.mem.u8(name);
    let (second, fourth) = if matches!(c0, b'a' | b'b' | b'x' | b'y') {
        (ICON_FACE_SECOND, ICON_FACE_FOURTH)
    } else if matches!(c0, b'l' | b'r') && matches!(e.mem.u8(name.wrapping_add(1)), b's' | b't') {
        (ICON_SHOULDER_SECOND, ICON_SHOULDER_FOURTH)
    } else {
        (ICON_OTHER_SECOND, ICON_OTHER_FOURTH)
    };
    let second = x87_quiet(e.global::<f32>(second));
    e.mem.set_f32(out + 4, second);
    let fourth = x87_quiet(e.global::<f32>(fourth));
    e.mem.set_f32(out + 0x0c, fourth);
    let adjust = |e: &mut Engine, at: u32, by: u32, add: bool| {
        let value = f64::from(e.mem.f32(at));
        let by: f64 = e.global(by);
        let r = if add {
            (x87_step(value) + by).value()
        } else {
            (x87_step(value) - by).value()
        };
        e.mem.set_f32(at, crate::native::to_float(r));
    };
    match e.get(this, Font::iFontNum) {
        1 => {
            adjust(e, out + 4, ICON_ADJUST_SECOND, false);
            adjust(e, out + 8, ICON_ADJUST_THIRD_FONT_1, false);
            adjust(e, out + 0x0c, ICON_ADJUST_FOURTH, false);
        }
        7 => {
            adjust(e, out + 4, ICON_ADJUST_SECOND, true);
            adjust(e, out + 8, ICON_ADJUST_THIRD_FONT_7, false);
            adjust(e, out + 0x0c, ICON_ADJUST_FOURTH, false);
        }
        _ => {}
    }
}

// Typed from 00a142d0
pub fn add_char(
    e: &mut Engine,
    _this: Ptr<Font>,
    letter: u32,
    index: u32,
    shape: u32,
    pos: Ptr,
    _unused_5: u32,
) {
    let pos = pos.addr();
    let x = (x87_step(f64::from(e.mem.f32(pos))) + f64::from(e.mem.f32(letter + 0x2c))).value();
    e.mem.set_f32(pos, crate::native::to_float(x));
    let base = index.wrapping_mul(4);
    let data = e.mem.u32(shape + 0xb8);
    let vertices = e.mem.u32(data + 0x20).wrapping_add(base.wrapping_mul(0x0c));
    let width = |e: &Engine| f64::from(e.mem.f32(letter + 0x24));
    let top = |e: &Engine| {
        crate::native::to_float(f64::from(e.mem.f32(letter + 0x34)) + f64::from(e.mem.f32(pos + 8)))
    };
    let bottom = |e: &Engine| {
        let top = x87_add(
            f64::from(e.mem.f32(letter + 0x34)),
            f64::from(e.mem.f32(pos + 8)),
        );
        crate::native::to_float(x87_sub(top, f64::from(e.mem.f32(letter + 0x28))))
    };
    let corner = |e: &Engine, right: bool, low: bool| -> [f32; 3] {
        let x = if right {
            crate::native::to_float(width(e) + f64::from(e.mem.f32(pos)))
        } else {
            x87_quiet(e.mem.f32(pos))
        };
        let y = x87_quiet(e.mem.f32(pos + 4));
        let z = if low { bottom(e) } else { top(e) };
        [x, y, z]
    };
    let c0 = corner(e, false, false);
    store_point(e, vertices, c0);
    let c1 = corner(e, false, true);
    store_point(e, vertices.wrapping_add(0x0c), c1);
    let c2 = corner(e, true, false);
    store_point(e, vertices.wrapping_add(0x18), c2);
    let c3 = corner(e, true, true);
    store_point(e, vertices.wrapping_add(0x24), c3);

    let uv = e.mem.u32(data + 0x2c).wrapping_add(base.wrapping_mul(8));
    for (k, from) in (0u32..).zip([0x04u32, 0x08, 0x14, 0x18, 0x0c, 0x10, 0x1c, 0x20].iter()) {
        let v = x87_quiet(e.mem.f32(letter + from));
        e.mem.set_f32(uv.wrapping_add(4 * k), v);
    }
    store_quad_triangles(e, data, index);

    let letter_width = e.mem.f32(letter + 0x24);
    let zero: f64 = e.global(ZERO_DOUBLE);

    let spacing = if f64::from(letter_width) > zero {
        x87_quiet(e.mem.f32(letter + 0x30))
    } else {
        0.0
    };
    let advance = x87_add(f64::from(letter_width), f64::from(spacing));
    let x = x87_add(advance, f64::from(e.mem.f32(pos)));
    e.mem.set_f32(pos, crate::native::to_float(x));
}

// Typed from 00a14650
pub fn add_icon(e: &mut Engine, this: Ptr<Font>, index: u32, shape: u32, pos: Ptr) {
    let pos = pos.addr();
    let base = index.wrapping_mul(4);
    let icon = |e: &Engine| e.mem.u32(this.addr() + 0x48).wrapping_add(index << 5);
    let at = icon(e);
    let size = x87_quiet(e.mem.f32(at));
    let at = icon(e);
    let top = crate::native::to_float(f64::from(e.mem.f32(pos + 8)) + f64::from(e.mem.f32(at + 8)));
    let at = icon(e);
    let left = crate::native::to_float(f64::from(e.mem.f32(pos)) + f64::from(e.mem.f32(at + 4)));
    let data = e.mem.u32(shape + 0xb8);
    let vertices = e.mem.u32(data + 0x20).wrapping_add(base.wrapping_mul(0x0c));
    let right = crate::native::to_float(f64::from(size) + f64::from(left));
    let bottom = crate::native::to_float(f64::from(top) - f64::from(size));
    let y = x87_quiet(e.mem.f32(pos + 4));
    store_point(e, vertices, [left, y, top]);
    let y = x87_quiet(e.mem.f32(pos + 4));
    store_point(e, vertices.wrapping_add(0x0c), [left, y, bottom]);
    let y = x87_quiet(e.mem.f32(pos + 4));
    store_point(e, vertices.wrapping_add(0x18), [right, y, top]);
    let y = x87_quiet(e.mem.f32(pos + 4));
    store_point(e, vertices.wrapping_add(0x24), [right, y, bottom]);

    let data = e.mem.u32(shape + 0xb8);
    let uv = e.mem.u32(data + 0x2c).wrapping_add(base.wrapping_mul(8));
    for (k, from) in (0u32..).zip([0x10u32, 0x18, 0x10, 0x1c, 0x14, 0x18, 0x14, 0x1c].iter()) {
        let at = icon(e);
        let v = x87_quiet(e.mem.f32(at.wrapping_add(*from)));
        e.mem.set_f32(uv.wrapping_add(4 * k), v);
    }
    store_quad_triangles(e, data, index);
    let at = icon(e);
    let advance = x87_add(f64::from(size), f64::from(e.mem.f32(at + 0x0c)));
    let x = x87_add(advance, f64::from(e.mem.f32(pos)));
    e.mem.set_f32(pos, crate::native::to_float(x));
}

// Typed from 00a14a20
pub fn make_tri_shape(e: &mut Engine, this: Ptr<Font>, count: u32, color: u32, prepare: u8) -> u32 {
    let shape = new_quad_shape(e, count);
    let data = e.mem.u32(shape + 0xb8);
    e.mem.set_u8(data + 0x38, 0);
    e.mem.set_u8(data + 0x39, 1);
    set_interface_text_name(e, shape);
    let data = e.mem.u32(shape + 0xb8);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_7050,
        crate::nimain::geometry_data::set_consistency(e, crate::word_as(data), 0x4000)
    );
    let property = attach_tile_shader(e, shape);
    for k in 0..4 {
        let v = e.mem.u32(color + 4 * k);
        e.mem.set_u32(property + 0x68 + 4 * k, v);
    }
    if prepare != 0 {
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(shape), crate::word_as(0u32), crate::word_as(0u32)); words shape, 0u32, 0u32);
    }
    let texture = font_texture(e, this);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bb_7a10,
        crate::shader::tile_property::set_texture(
            e,
            crate::word_as(property),
            crate::word_as(texture)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(shape))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6d50,
        crate::interface::interface_cpp_p2::interface_attach_default_alpha_property(
            e,
            crate::word_as(shape)
        )
    );
    shape
}

// Typed from 00a14da0
pub fn make_icons_tri_shape(e: &mut Engine, this: Ptr<Font>) -> u32 {
    let count = e.mem.u32(this.addr() + 0x4c);
    let shape = new_quad_shape(e, count);
    let data = e.mem.u32(shape + 0xb8);
    e.mem.set_u8(data + 0x38, 0);
    e.mem.set_u8(data + 0x39, 1);
    let handle = e
        .call(NI_FIXED_STRING_CREATE, &args![INTERFACE_TEXT_ICONS_NAME])
        .u32();
    super::tile_image::release_after_use(e, handle, |e, local| {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(shape), crate::word_as(local))
        );
    });
    let data = e.mem.u32(shape + 0xb8);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_7050,
        crate::nimain::geometry_data::set_consistency(e, crate::word_as(data), 0x4000)
    );
    let property = attach_tile_shader(e, shape);
    for k in 0..4 {
        let v: u32 = e.global(ICON_SHADER_COLOR + 4 * k);
        e.mem.set_u32(property + 0x68 + 4 * k, v);
    }
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(shape), crate::word_as(0u32), crate::word_as(0u32)); words shape, 0u32, 0u32);
    e.with_stack(0x208, |e, buffers| {
        let name = buffers.addr();
        let path = name + 0x104;
        let atlas = e.mem.u32(this.addr() + 0x3c);
        typed_call!(crate::crt::FAMILY, 0x00ec_8d5f, crate::crt::string::strncpy_s(e, crate::word_as(name), 0x104, crate::word_as(atlas), 0x103));
        typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![path, 0x104u32, TEXTURES_PATH_FORMAT, name]); words path, 0x104u32, TEXTURES_PATH_FORMAT, name);
        let handle = e.call(NI_FIXED_STRING_CREATE, &args![path]).u32();
        super::tile_image::release_after_use(e, handle, |e, local| {
            let texture = typed_call!(crate::nimain::FAMILY, 0x00a5_fd70, crate::nimain::source_texture::create(e, crate::word_as(local), crate::word_as(TEXTURE_FORMAT_PREFS), 1, 0)).addr();
            engine_core::typed_call!(crate::shader::FAMILY, 0x00bb_7a10, crate::shader::tile_property::set_texture(e, crate::word_as(property), crate::word_as(texture)));
        });
    });
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(shape))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6d50,
        crate::interface::interface_cpp_p2::interface_attach_default_alpha_property(
            e,
            crate::word_as(shape)
        )
    );
    shape
}

// Typed from 00a15320
pub fn load(e: &mut Engine, this: Ptr<Font>) {
    let at = e.tls() + 0x2b4;
    let saved = e.mem.u32(at);
    e.mem.set_u32(at, 0x0c);
    let restore = |e: &mut Engine| {
        let at = e.tls() + 0x2b4;
        e.mem.set_u32(at, saved);
    };
    if e.get(this, Font::iRefCount) == 0 && e.get(this, Font::pFontFile) != 0 {
        let file_name = e.get(this, Font::pFontFile);
        let file = typed_call!(
            crate::archives::FAMILY,
            0x00af_df20,
            crate::archives::finder::get_file_ov2(e, crate::word_as(file_name), 0, 0x4000, 2)
        );
        if file == 0 || e.mem.u8(file + 0x2c) == 0 {
            let file_name = e.get(this, Font::pFontFile);
            e.call(PRINT_MESSAGE, &args![FONT_NOT_FOUND_FORMAT, file_name]);
            super::menu_archive::delete_file(e, file);
            restore(e);
            return;
        }
        let data = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x3928u32]).u32();
        e.set(this, Font::pFontData, data);
        let size = e.vcall(file, 0x28, &args![]).u32();

        let size = e.site(0x00a1_54dd, &[size]).unwrap_or(size);
        let data = e.get(this, Font::pFontData);
        file_read(e, file, data, size);
        super::menu_archive::delete_file(e, file);
        e.set(this, Font::fFontHeight, 0.0);
        let mut tallest = 0.0f32;
        e.set(this, Font::fMaxDrop, 0.0);
        load_letter_metrics(e, this, &mut tallest);

        let data = e.get(this, Font::pFontData);
        let space_width = x87_quiet(e.mem.f32(data + 0x84c));
        copy_data_float(e, data, 0x858, 0x84c);
        e.mem.set_f32(data + 0x858, x87_quiet(space_width));
        e.mem.set_f32(data + 0x850, x87_quiet(tallest));
        let top =
            crate::native::to_float(f64::from(e.get(this, Font::fMaxDrop)) + f64::from(tallest));
        e.mem.set_f32(data + 0x85c, top);
        for (from, to) in [
            (0x84c, 0x244c),
            (0x858, 0x2458),
            (0x850, 0x2450),
            (0x85c, 0x245c),
            (0x1c6c, 0x1d14),
            (0x1c74, 0x1d1c),
            (0x1c78, 0x1d20),
            (0x1c70, 0x1d18),
            (0x1c7c, 0x1d24),
        ] {
            copy_data_float(e, data, from, to);
        }
        e.mem.set_f32(data + 0x14c, 0.0);
        e.mem.set_f32(data + 0x158, 0.0);
        e.mem.set_f32(data + 0x150, x87_quiet(tallest));
        let top =
            crate::native::to_float(f64::from(e.get(this, Font::fMaxDrop)) + f64::from(tallest));
        e.mem.set_f32(data + 0x15c, top);
        for off in [0x12c, 0x134, 0x13c, 0x144, 0x130, 0x138, 0x140, 0x148] {
            e.mem.set_f32(data + off, 0.0);
        }
        let count = e.mem.i32(data + 4);
        if count > 8 {
            let file_name = e.get(this, Font::pFontFile);
            e.call(
                PRINT_MESSAGE,
                &args![TOO_MANY_TEXTURES_FORMAT, file_name, 8u32, count],
            );
            restore(e);
            return;
        }
        let mut i: i32 = 0;
        loop {
            let data = e.get(this, Font::pFontData);
            if i >= e.mem.i32(data + 4) {
                break;
            }
            if !load_font_texture(e, this, u32::from_ne_bytes(i.to_ne_bytes())) {
                restore(e);
                return;
            }
            i += 1;
        }
    }
    let count = e.get(this, Font::iRefCount).wrapping_add(1);
    e.set(this, Font::iRefCount, count);
    restore(e);
}

// Typed from 00a15ee0
pub fn keep_line(e: &mut Engine, _this: u32, text: Ptr<BSStringT>, line: i32) {
    let mut current: i32 = 1;
    let mut start: u32 = u32::MAX;
    let mut end: u32 = u32::MAX;
    let len = string_length(e, text);
    let mut i: u32 = 0;
    while i < len {
        let s = e.get(text, BSStringT::pString);
        if guarded_byte(e, s, i) == 0 {
            break;
        }
        if current == line && start == u32::MAX {
            start = i;
        }
        let s = e.get(text, BSStringT::pString);
        if guarded_byte(e, s, i) == b'\n' {
            current = current.wrapping_add(1);
        }
        if current == line.wrapping_add(1) && end == u32::MAX {
            end = i;
            break;
        }
        i += 1;
    }
    if start == 0 && end == u32::MAX {
        return;
    }
    if start == u32::MAX {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(text),
                crate::word_as(SPACE_STRING),
                0
            )
        );
        return;
    }
    if end == u32::MAX {
        end = len;
    }
    let count = end.wrapping_sub(start);
    let size = count.wrapping_add(1);
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(block), 0, crate::word_as(size))
    );
    let mut k: u32 = 0;
    while k < count {
        let s = e.get(text, BSStringT::pString);
        let c = guarded_byte(e, s, k.wrapping_add(start));
        e.mem.set_u8(block.wrapping_add(k), c);
        k += 1;
    }
    e.mem.set_u8(block.wrapping_add(k), 0);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(text),
            crate::word_as(SPACE_STRING),
            0
        )
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(text),
            crate::word_as(block),
            0
        )
    );
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

// Typed from 00a160c0
pub fn line_break_text(
    e: &mut Engine,
    this: Ptr<Font>,
    text: Ptr<BSStringT>,
    max_width: Ptr,
    lines: Ptr,
    _unused_4: u32,
    separator: u8,
) -> i32 {
    if e.get(text, BSStringT::pString) == 0 || e.get(this, Font::pFontData) == 0 {
        return 0;
    }
    let base_line = |e: &mut Engine| {
        let data = e.get(this, Font::pFontData);
        let value = f64::from(e.mem.f32(data));
        super::tile_text::truncate(e, value)
    };
    let mut mark: u32 = 0;
    let mut width_at_mark: i32 = 0;
    let mut width: i32 = 0;
    let mut widest: i32 = 0;
    let data = e.get(this, Font::pFontData);
    let space_height = f64::from(e.mem.f32(data + 0x850));
    let mut height = super::tile_text::truncate(e, space_height);
    let mut count: i32 = 0;
    let len = string_length(e, text);
    let max_lines = e.mem.i32(lines.addr());
    if e.mem.i32(max_width.addr()) == 0 {
        e.mem.set_i32(max_width.addr(), 999_999);
    }
    let mut i: u32 = 0;
    while i < len {
        let at = guarded_at(e, text, i);
        if e.mem.u8(at) == 0 {
            break;
        }
        let c = e.mem.u8(at);
        if c == b'\t' {
            width = (75i32.wrapping_sub(width.wrapping_rem(75))).wrapping_add(width);
        } else if c == b'\n' {
            let at = guarded_at(e, text, i);
            e.mem.set_u8(at, separator);
            height = base_line(e).wrapping_add(height);
            widest = if widest > width { widest } else { width };
            width = 0;
            mark = 0;
            count = count.wrapping_add(1);
        } else {
            if c == b' ' {
                mark = i;
            }
            let ch = e.with_stack(4, |e, p| {
                let at = guarded_at(e, text, i);
                e.mem.set_u8(p.addr(), e.mem.u8(at));
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a1_22b0,
                    crate::dispatch::font::convert_quote(e, crate::word_as(p))
                );
                e.mem.u8(p.addr())
            });
            let data = e.get(this, Font::pFontData);
            let current = letter(data, ch);
            width = letter_advance(e, current).wrapping_add(width);
            if mark == i {
                width_at_mark = width;
            }
            if width > e.mem.i32(max_width.addr()) {
                if mark != 0 {
                    let at = guarded_at(e, text, mark);
                    e.mem.set_u8(at, separator);
                    height = base_line(e).wrapping_add(height);
                    widest = if widest > width_at_mark {
                        widest
                    } else {
                        width_at_mark
                    };
                    mark = 0;
                    count = count.wrapping_add(1);
                    width = width.wrapping_sub(width_at_mark);
                } else {
                    let length = string_length(e, text);
                    let capacity = u32::from(e.get(text, BSStringT::sMaxLen));
                    if length >= capacity {
                        let length = string_length(e, text);
                        let capacity = u32::from(e.get(text, BSStringT::sMaxLen));
                        if length.wrapping_add(1) >= capacity {
                            typed_call!(
                                crate::magic::FAMILY,
                                0x0040_4820,
                                crate::magic::operations::bs_string_append(
                                    e,
                                    crate::word_as(text),
                                    crate::word_as(TWO_NEWLINES)
                                )
                            );
                            let n = string_length(e, text);
                            let at = guarded_at(e, text, n.wrapping_sub(1));
                            e.mem.set_u8(at, 0);
                            let n = string_length(e, text);
                            let at = guarded_at(e, text, n.wrapping_sub(2));
                            e.mem.set_u8(at, 0);
                        } else {
                            typed_call!(
                                crate::magic::FAMILY,
                                0x0040_4820,
                                crate::magic::operations::bs_string_append(
                                    e,
                                    crate::word_as(text),
                                    crate::word_as(ONE_NEWLINE)
                                )
                            );
                            let n = string_length(e, text);
                            let at = guarded_at(e, text, n.wrapping_sub(1));
                            e.mem.set_u8(at, 0);
                        }
                    }
                    let mut k = len.wrapping_add(2);
                    while k > i {
                        let from = guarded_at(e, text, k.wrapping_sub(2));
                        let c = e.mem.u8(from);
                        let to = guarded_at(e, text, k);
                        e.mem.set_u8(to, c);
                        k = k.wrapping_sub(1);
                    }
                    let at = guarded_at(e, text, i.wrapping_sub(1));
                    e.mem.set_u8(at, b'-');
                    let at = guarded_at(e, text, i);
                    e.mem.set_u8(at, separator);
                    height = base_line(e).wrapping_add(height);
                    let without = width.wrapping_sub(letter_advance(e, current));
                    widest = if widest > without { widest } else { without };
                    mark = 0;
                    count = count.wrapping_add(1);
                    width = 0;
                }
            }
        }
        if max_lines > 0 && count >= max_lines {
            loop {
                let at = guarded_at(e, text, i);
                if e.mem.u8(at) == separator {
                    break;
                }
                i = i.wrapping_sub(1);
            }
            let at = guarded_at(e, text, i);
            e.mem.set_u8(at, 0);
            height = height.wrapping_sub(base_line(e));
            break;
        }
        i = i.wrapping_add(1);
    }
    let first = e.get(text, BSStringT::pString);
    if e.mem.u8(first) != 0 && i >= len {
        count = count.wrapping_add(1);
    }
    widest = if widest > width { widest } else { width };
    e.mem.set_i32(max_width.addr(), widest);
    e.mem.set_i32(lines.addr(), height);
    count
}

// Typed from 00a16ea0
#[allow(clippy::too_many_arguments)]
pub fn manager_collect_to(
    e: &mut Engine,
    this: Ptr<FontManager>,
    result: Ptr<BSStringT>,
    text: u32,
    pos: Ptr,
    stop: u32,
    accept: u32,
    type_out: Ptr,
    char_out: Ptr,
    collect: u8,
) -> Ptr<BSStringT> {
    e.with_stack(0x90c, |e, locals| {
        let string: Ptr<BSStringT> = locals.cast();
        let buffer = locals.addr() + 8;
        let out = locals.addr() + 0x808;
        e.set(string, BSStringT::pString, 0);
        e.set(string, BSStringT::sLen, 0);
        e.set(string, BSStringT::sMaxLen, 0);
        let mut count: u32 = 0;
        typed_call!(crate::crt::FAMILY, 0x00ec_61c0, crate::crt::mem::memset(e, crate::word_as(buffer), 0, 0x800));
        let get_pos = |e: &Engine| e.mem.u32(pos.addr());
        let advance = |e: &mut Engine, by: u32| {
            let p = e.mem.u32(pos.addr()).wrapping_add(by);
            e.mem.set_u32(pos.addr(), p);
        };
        loop {
            let c = e.mem.u8(text.wrapping_add(get_pos(e)));
            e.mem.set_u8(char_out.addr(), c);
            let c = e.mem.u8(char_out.addr());
            let kind = typed_call!(crate::dispatch::FAMILY, 0x00a1_6da0, crate::dispatch::font::character_type(e, crate::word_as(this), crate::word_as(i8::from_ne_bytes(c.to_ne_bytes()))); words this, i8::from_ne_bytes(c.to_ne_bytes()));
            if kind & 0x20 != 0 {
                e.mem.set_u32(type_out.addr(), 0x20);
                break;
            }
            if kind & stop != 0 {
                e.mem.set_u32(type_out.addr(), kind);
                advance(e, 1);
                break;
            }
            if accept != 0 && kind & accept == 0 {
                let c = e.mem.u8(text.wrapping_add(get_pos(e)));
                e.mem.set_u8(char_out.addr(), c);
                let c = e.mem.u8(char_out.addr());
                let kind = typed_call!(crate::dispatch::FAMILY, 0x00a1_6da0, crate::dispatch::font::character_type(e, crate::word_as(this), crate::word_as(i8::from_ne_bytes(c.to_ne_bytes()))); words this, i8::from_ne_bytes(c.to_ne_bytes()));
                e.mem.set_u32(type_out.addr(), kind);
                break;
            }
            let c = e.mem.u8(char_out.addr());
            if c == b'\n' || c == b'\r' {
                advance(e, 1);
                continue;
            }
            if collect != 0 {
                let at = text.wrapping_add(get_pos(e));
                if e.mem.u8(at) == b'&' {
                    let mut n: u32 = 1;
                    loop {
                        let p = get_pos(e).wrapping_add(n);
                        let next = e.mem.u8(text.wrapping_add(p));
                        if typed_call!(crate::dispatch::FAMILY, 0x00a1_6da0, crate::dispatch::font::character_type(e, crate::word_as(this), crate::word_as(i8::from_ne_bytes(next.to_ne_bytes()))); words this, i8::from_ne_bytes(next.to_ne_bytes())) != 0 {
                            break;
                        }
                        if e.mem.u8(text.wrapping_add(p).wrapping_sub(1)) == b';' {
                            break;
                        }
                        n = n.wrapping_add(1);
                    }
                    let p = get_pos(e).wrapping_add(n);
                    if e.mem.u8(text.wrapping_add(p).wrapping_sub(1)) != b';' {
                        e.call(
                            PRINT_MESSAGE,
                            &args![0x12u32, COLLECT_TO_NO_SEMICOLON, 0u32],
                        );
                    } else {
                        let name = e
                            .call(ALLOCATE, &args![MEMORY_MANAGER, n.wrapping_add(1)])
                            .u32();
                        let source = text.wrapping_add(get_pos(e));
                        typed_call!(crate::crt::FAMILY, 0x00ec_8d5f, crate::crt::string::strncpy_s(e, crate::word_as(name), crate::word_as(n.wrapping_add(1)), crate::word_as(source), crate::word_as(n)));
                        e.mem.set_u8(name.wrapping_add(n), 0);
                        e.mem.set_u8(out, 0);
                        typed_call!(crate::interface::FAMILY, 0x0070_70c0, crate::interface::interface_cpp_p2::interface_find_text_replacement_string(e, crate::word_as(name), crate::word_as(out), 0x104, crate::word_as(0u32)); words name, out, 0x104u32, 0u32);
                        let first = e.mem.u8(out);
                        if first == b'\\' {
                            let len = typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e, crate::word_as(out)));
                            e.mem.set_u8(out.wrapping_add(len).wrapping_sub(1), 0);
                            let font = e.mem.u32(this.addr());
                            typed_call!(FAMILY,0x00a1_aee0,add_text_icon(e,Ptr::new(font),out + 1));
                            e.mem.set_u8(buffer.wrapping_add(count), 1);
                            count = count.wrapping_add(1);
                        } else if first != 0 {
                            let len = typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e, crate::word_as(out)));
                            typed_call!(crate::crt::FAMILY, 0x00ec_7c66, crate::crt::mem::memcpy_s(e, crate::word_as(buffer.wrapping_add(count)), crate::word_as(len), crate::word_as(out), crate::word_as(len)));
                            count = count.wrapping_add(len);
                        } else if n != 0 {
                            typed_call!(crate::crt::FAMILY, 0x00ec_7c66, crate::crt::mem::memcpy_s(e, crate::word_as(buffer.wrapping_add(count)), crate::word_as(n), crate::word_as(name), crate::word_as(n)));
                            count = count.wrapping_add(n);
                        }
                        let p = n.wrapping_add(get_pos(e)).wrapping_sub(1);
                        e.mem.set_u32(pos.addr(), p);
                        e.call(DEALLOCATE, &args![MEMORY_MANAGER, name]);
                    }
                } else {
                    let c = e.mem.u8(at);
                    e.mem.set_u8(buffer.wrapping_add(count), c);
                    count = count.wrapping_add(1);
                    if i32::from_ne_bytes(count.to_ne_bytes()) > 2000 {
                        typed_call!(crate::magic::FAMILY, 0x0040_4820, crate::magic::operations::bs_string_append(e, crate::word_as(string), crate::word_as(buffer)));
                        count = 0;
                    }
                }
            }
            advance(e, 1);
        }
        typed_call!(crate::magic::FAMILY, 0x0040_4820, crate::magic::operations::bs_string_append(e, crate::word_as(string), crate::word_as(buffer)));
        typed_call!(crate::magic::FAMILY, 0x0040_47f0, crate::magic::methods::effectitem_query_in_order(e, crate::word_as(result), crate::word_as(string)));
        typed_call!(crate::magic::FAMILY, 0x0040_37f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(string), Ptr::new(0), 0));
    });
    result
}

// Typed from 00a17390
pub fn manager_prep_hypertext(
    e: &mut Engine,
    this: Ptr<FontManager>,
    text: Ptr<BSStringT>,
    info: Ptr<ManagerTextData>,
) -> Ptr<TextDoc> {
    let len = string_length(e, text);
    let size = len.wrapping_add(1);
    let buffer = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(buffer), 0, crate::word_as(size))
    );
    let source = e.get(text, BSStringT::pString);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_6370,
        crate::crt::string::strcpy(e, crate::word_as(buffer), crate::word_as(source))
    );
    e.with_stack(0x74, |e, locals| {
        let base = locals.addr();
        let string = |off: u32| -> Ptr<BSStringT> { Ptr::new(base + off) };
        let mut h = Hypertext {
            this,
            buffer,
            pos: base,
            kind: base + 4,
            character: base + 8,
            run: string(0x0c),
            tag: string(0x14),
            name: string(0x1c),
            value: string(0x24),
            collected: string(0x2c),
            temporary: string(0x34),
            data: Ptr::new(base + 0x3c),
            doc: Ptr::NULL,
            pending_image: false,
            skipped: 0,
            new_page: 0,
            icons: 0,
        };
        for s in [h.run, h.tag, h.name, h.value, h.collected] {
            e.set(s, BSStringT::pString, 0);
            e.set(s, BSStringT::sLen, 0);
            e.set(s, BSStringT::sMaxLen, 0);
        }
        let red = x87_quiet(e.global::<f32>(DEFAULT_RED)).to_bits();
        let green = x87_quiet(e.global::<f32>(DEFAULT_GREEN)).to_bits();
        let blue = x87_quiet(e.global::<f32>(DEFAULT_BLUE)).to_bits();
        typed_call!(FAMILY,0x00a1_b450,construct_char(e,h.data,0,b' ',red,green,blue,1.0f32.to_bits(),1));
        h.skip(e, 0, 4);
        if h.kind(e) == 1 {
            h.doc = new_text_doc(e, info);
            e.mem.set_u32(h.pos, 0);
            loop {
                h.collect(e, h.run, 1);
                if e.get(h.run, BSStringT::pString) != 0 {
                    if h.pending_image {
                        h.flush_image(e);
                    }
                    typed_call!(crate::interface::FAMILY, 0x007e_0d80, crate::interface::stats_menu::bs_string_operator_add_assign_ov2(e, crate::word_as(h.collected), crate::word_as(h.run)));
                    let mut k: u32 = 0;
                    while k < string_length(e, h.run) {
                        let at = guarded_at(e, h.run, k);
                        let c = e.mem.u8(at);
                        typed_call!(FAMILY,0x00a1_b7f0,set_char(e,h.data,c));
                        if e.get(h.data, CharData::cChar) == 1 {
                            let font = e.mem.u32(this.addr());
                            let icon = e.mem.u32(font + 0x48).wrapping_add(h.icons.wrapping_shl(5));
                            let advance = x87_add(f64::from(e.mem.f32(icon)), f64::from(e.mem.f32(icon.wrapping_add(0x0c))));
                            let width = super::tile_text::truncate(e, advance);
                            e.set(h.data, CharData::iWidth, width);
                            h.icons = h.icons.wrapping_add(1);
                        }
                        h.add_copy(e);
                        k += 1;
                    }
                }
                if h.kind(e) & 0x20 != 0 {
                    break;
                }
                h.collect(e, h.tag, 6);
                h.upper(e, h.tag);
                if h.kind(e) & 0x20 != 0 {
                    break;
                }
                if h.kind(e) & 4 != 0 {
                    loop {
                        h.skip(e, 0, 4);
                        if h.kind(e) & 0x20 != 0 || h.kind(e) & 2 != 0 {
                            break;
                        }
                        h.collect(e, h.name, 0x16);
                        h.upper(e, h.name);
                        if h.kind(e) & 0x20 != 0 || h.kind(e) & 2 != 0 {
                            break;
                        }
                        if h.kind(e) & 4 != 0 {
                            typed_call!(crate::magic::FAMILY, 0x0040_37f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(h.value), crate::word_as(TRUE_TEXT), 0));
                        } else {
                            h.skip(e, 0, 4);
                            if h.kind(e) & 0x20 != 0 || h.kind(e) & 2 != 0 {
                                break;
                            }
                            if h.kind(e) == 8 {
                                let p = e.mem.u32(h.pos).wrapping_add(1);
                                e.mem.set_u32(h.pos, p);
                                h.collect(e, h.value, 0x0a);
                                let p = e.mem.u32(h.pos);
                                let c = e.mem.u8(buffer.wrapping_add(p));
                                e.mem.set_u8(h.character, c);
                                e.mem.set_u32(h.pos, p.wrapping_add(1));
                                let kind = typed_call!(crate::dispatch::FAMILY, 0x00a1_6da0, crate::dispatch::font::character_type(e, crate::word_as(this), crate::word_as(i8::from_ne_bytes(c.to_ne_bytes()))); words this, i8::from_ne_bytes(c.to_ne_bytes()));
                                e.mem.set_u32(h.kind, kind);
                            } else {
                                h.collect(e, h.value, 6);
                                h.upper(e, h.value);
                            }
                        }
                        h.apply_attribute(e);
                        if h.kind(e) & 0x20 != 0 || h.kind(e) & 2 != 0 {
                            break;
                        }
                    }
                }
                if h.equals(e, h.tag, TAG_BR) {
                    h.skipped = h.skipped.wrapping_add(1);
                } else if h.equals(e, h.tag, TAG_P) {
                    h.skipped = h.skipped.wrapping_add(2);
                } else if h.equals(e, h.tag, TAG_HR) {
                    if e.get(info, ManagerTextData::iHeight) == 0x7fff_ffff {
                        h.skipped = h.skipped.wrapping_add(2);
                    } else {
                        h.new_page = 1;
                        h.skipped = 0;
                    }
                } else if h.equals(e, h.tag, TAG_END_FONT) {
                    typed_call!(crate::dispatch::FAMILY, 0x00a1_b770, crate::dispatch::font::reset_character(e, crate::word_as(h.data)));
                }
            }
            typed_call!(crate::extra_data::FAMILY, 0x0043_8470, crate::extra_data::object_templates::bs_string_t_set(e, crate::word_as(text), crate::word_as(h.collected)));
        }
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, buffer]);
        if !h.doc.is_null() {
            e.set(info, ManagerTextData::bIsHypertext, 1);
            store_page_measurements(e, info, h.doc);
        }
        let file = h.data.at(CharData::xFilename);
        typed_call!(crate::magic::FAMILY, 0x0040_37f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(file), Ptr::new(0), 0));
        for s in [h.collected, h.value, h.name, h.tag, h.run] {
            typed_call!(crate::magic::FAMILY, 0x0040_37f0, crate::magic::effect_processing::bs_string_set(e, crate::word_as(s), Ptr::new(0), 0));
        }
        h.doc
    })
}

// Typed from 00a18a30
pub fn manager_prep_text(
    e: &mut Engine,
    this: Ptr<FontManager>,
    text: Ptr<BSStringT>,
    info: u32,
) -> Ptr<TextDoc> {
    let info: Ptr<ManagerTextData> = Ptr::new(info);
    if e.get(text, BSStringT::pString) == 0 {
        return Ptr::NULL;
    }
    if e.get(info, ManagerTextData::iWidth) < 2 {
        e.set(info, ManagerTextData::iWidth, 0x7fff_ffff);
    }
    if e.get(info, ManagerTextData::iHeight) < 2 {
        e.set(info, ManagerTextData::iHeight, 0x7fff_ffff);
    }
    let hyper = typed_call!(
        FAMILY,
        0x00a1_7390,
        manager_prep_hypertext(e, this, text, info)
    );
    if !hyper.is_null() {
        return hyper;
    }
    let doc = new_text_doc(e, info);
    e.with_stack(0x3c, |e, locals| {
        let data: Ptr<CharData> = locals.cast();
        let character = locals.addr() + 0x38;
        let red = x87_quiet(e.global::<f32>(DEFAULT_RED)).to_bits();
        let green = x87_quiet(e.global::<f32>(DEFAULT_GREEN)).to_bits();
        let blue = x87_quiet(e.global::<f32>(DEFAULT_BLUE)).to_bits();
        typed_call!(
            FAMILY,
            0x00a1_b450,
            construct_char(e, data, 0, b' ', red, green, blue, 1.0f32.to_bits(), 1)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_b770,
            crate::dispatch::font::reset_character(e, crate::word_as(data))
        );
        let font = e.get(info, ManagerTextData::iDefaultFont);
        e.set(data, CharData::iFontIndex, font);
        for k in 0..4 {
            let v = e.mem.u32(info.addr() + 8 + 4 * k);
            e.mem.set_u32(data.addr() + 8 + 4 * k, v);
        }
        let justification = e.get(info, ManagerTextData::iJustification);
        e.set(data, CharData::iJustification, justification);
        if string_length(e, text) == 0 {
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37f0,
                crate::magic::effect_processing::bs_string_set(
                    e,
                    crate::word_as(text),
                    crate::word_as(SPACE_STRING),
                    0
                )
            );
        }
        let new_text = info.at(ManagerTextData::xNewText);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_8470,
            crate::extra_data::object_templates::bs_string_t_set(
                e,
                crate::word_as(new_text),
                crate::word_as(text)
            )
        );
        let mut skipped: i32 = 0;
        let mut i: u32 = 0;
        while i < string_length(e, text) {
            let at = guarded_at(e, text, i);
            e.mem.set_u8(character, e.mem.u8(at));
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_22b0,
                crate::dispatch::font::convert_quote(e, crate::word_as(character))
            );
            let c = e.mem.u8(character);
            let separator = i32::from(i8::from_ne_bytes(
                e.get(info, ManagerTextData::cLineSep).to_ne_bytes(),
            ));
            if i32::from(c) == separator {
                skipped = skipped.wrapping_add(1);
            } else if c == b'\t' || c >= 0x20 {
                typed_call!(FAMILY, 0x00a1_b7f0, set_char(e, data, c));
                let copy = typed_call!(FAMILY, 0x00a1_b660, copy_char(e, data));
                typed_call!(
                    FAMILY,
                    0x00a1_9a10,
                    manager_text_doc_add_char(
                        e,
                        doc,
                        copy.addr(),
                        u32::from_ne_bytes(skipped.to_ne_bytes()),
                        0
                    )
                );
                skipped = 0;
            }
            i += 1;
        }
        e.set(info, ManagerTextData::bIsHypertext, 0);
        e.set(info, ManagerTextData::iNumPages, 0);
        e.set(info, ManagerTextData::iWidth, 0);
        e.set(info, ManagerTextData::iHeight, 0);
        e.set(info, ManagerTextData::iNumLines, 0);
        if !doc.is_null() {
            store_page_measurements(e, info, doc);
        }
        super::templates::clear_text(e, data.addr() + 0x1c);
    });
    doc
}

// Typed from 00a18f00
pub fn manager_create_text(
    e: &mut Engine,
    this: Ptr<FontManager>,
    text: u32,
    text_lengths: u32,
    info: u32,
    out: u32,
) -> bool {
    e.with_stack(0x10, |e, locals| {
        let argument: Ptr<BSStringT> = locals.cast();
        let copy: Ptr<BSStringT> = Ptr::new(locals.addr() + 8);
        e.mem.set_u32(argument.addr(), text);
        e.mem.set_u32(argument.addr() + 4, text_lengths);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_47f0,
            crate::magic::methods::effectitem_query_in_order(
                e,
                crate::word_as(copy),
                crate::word_as(argument)
            )
        );
        let doc = typed_call!(FAMILY, 0x00a1_8a30, manager_prep_text(e, this, copy, info));
        if !doc.is_null() {
            typed_call!(
                FAMILY,
                0x00a1_9060,
                manager_text_doc_render(e, doc, out, info)
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_b990,
                crate::dispatch::templates::destroy_text_doc(e, crate::word_as(doc))
            );
            e.call(DEALLOCATE, &args![MEMORY_MANAGER, doc]);
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(e, crate::word_as(copy), Ptr::new(0), 0)
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(argument),
                Ptr::new(0),
                0
            )
        );
    });
    true
}

// Typed from 00a19060
pub fn manager_text_doc_render(e: &mut Engine, this: Ptr<TextDoc>, out: u32, info: u32) {
    let page = super::font::page_at_cursor(e, this.addr());
    if page == 0 {
        return;
    }
    let info: Ptr<ManagerTextData> = Ptr::new(info);

    e.with_stack(0x6c, |e, locals| {
        let counters = locals.addr();
        let shapes = counters + 0x20;
        let list = counters + 0x40;
        let color = counters + 0x4c;
        let pen = counters + 0x5c;
        let slot = counters + 0x68;
        let mut icon_index: u32 = 0;
        for f in 0..8u32 {
            e.mem.set_u32(counters + 4 * f, 0);
            e.mem.set_u32(shapes + 4 * f, 0);
            let count = typed_call!(FAMILY,0x00a1_9b00,manager_text_page_get_char_count_for_font(e,Ptr::new(page),i32::from_ne_bytes(f.to_ne_bytes())));
            if count > 0 {
                e.mem.set_f32(color, x87_quiet(e.global::<f32>(RENDER_RED)));
                e.mem
                    .set_f32(color + 4, x87_quiet(e.global::<f32>(RENDER_GREEN)));
                e.mem
                    .set_f32(color + 8, x87_quiet(e.global::<f32>(RENDER_BLUE)));
                e.mem.set_f32(color + 12, 1.0);
                let font = manager_font(e, i32::from_ne_bytes(f.to_ne_bytes()));
                let shape = typed_call!(FAMILY,0x00a1_4a20,make_tri_shape(e,Ptr::new(font),u32::from_ne_bytes(count.to_ne_bytes()),color,1));
                e.mem.set_u32(shapes + 4 * f, shape);
                for k in 0..3 {
                    let v: u32 = e.global(DIMENSIONS_START + 4 * k);
                    e.mem.set_u32(shape + 0x58 + 4 * k, v);
                }
            }
        }
        super::templates::reset_list(e, list);
        let mut icons: u32 = 0;
        let font = manager_font(e, 0);
        if e.mem.u32(font + 0x4c) != 0 {
            let font = manager_font(e, 0);
            icons = typed_call!(FAMILY,0x00a1_4da0,make_icons_tri_shape(e,Ptr::new(font)));
            for k in 0..3 {
                let v: u32 = e.global(DIMENSIONS_START + 4 * k);
                e.mem.set_u32(icons + 0x58 + 4 * k, v);
            }
            let node = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x0cu32]).u32();
            e.mem.set_u32(node + 8, icons);
            typed_call!(crate::dispatch::FAMILY, 0x00a1_c270, crate::dispatch::templates::prepend_text_node(e, crate::word_as(list), crate::word_as(node)));
        }
        let mut z: f32 = e.global(DIMENSIONS_START + 8);
        let mut line_node = e.mem.u32(page);
        while line_node != 0 && 0 < e.get(info, ManagerTextData::iLines) {
            let line = e.mem.u32(line_node + 8);
            line_node = e.mem.u32(line_node);
            let mut x = 0.0f32;
            let mut width: i32 = 0;
            if e.get(info, ManagerTextData::bIsHypertext) != 0 {
                width = e.get(this, TextDoc::iPageWidth);
            }
            let justify = e.mem.i32(line + 0x20);
            if justify == 4 {
                x = crate::native::to_float(f64::from(width.wrapping_sub(e.mem.i32(line + 0x0c))));
            }
            if justify == 2 {
                x = crate::native::to_float(f64::from(width.wrapping_sub(e.mem.i32(line + 0x0c)) / 2));
            }
            let y = 0.0f32;
            let drop = e.mem.i32(line + 0x14).wrapping_add(e.mem.i32(line + 0x1c));
            z = crate::native::to_float(f64::from(z) - f64::from(drop));
            let mut char_node = e.mem.u32(line);
            while char_node != 0 {
                let c = e.mem.u32(char_node + 8);
                char_node = e.mem.u32(char_node);
                let index = e.mem.i32(c);
                let font = manager_font(e, index);
                let pen_x = crate::native::to_float(f64::from(e.mem.i32(c + 0x34)) + f64::from(x));
                e.mem.set_f32(pen, pen_x);
                e.mem.set_f32(pen + 4, y);
                e.mem.set_f32(pen + 8, z);
                if is_text_char(e, c) {
                    if e.mem.u8(c + 4) == 1 {
                        let first = manager_font(e, 0);
                        typed_call!(FAMILY,0x00a1_4650,add_icon(e,Ptr::new(first),icon_index,icons,Ptr::new(pen)));
                        icon_index = icon_index.wrapping_add(1);
                    } else {
                        let counter = counters.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(4));
                        let n = e.mem.u32(counter);
                        e.mem.set_u32(counter, n.wrapping_add(1));
                        let shape = e
                            .mem
                            .u32(shapes.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(4)));
                        let font_data = e.mem.u32(font + 0x38);
                        let l = letter(font_data, e.mem.u8(c + 4));
                        typed_call!(FAMILY,0x00a1_42d0,add_char(e,Ptr::new(font),l,n,shape,Ptr::new(pen),c + 8));
                    }
                } else {
                    let image = e.with_stack(8, |e, name| {
                        typed_call!(crate::magic::FAMILY, 0x0040_47f0, crate::magic::methods::effectitem_query_in_order(e, crate::word_as(name), crate::word_as(c + 0x1c)));
                        let words = [e.mem.u32(name.addr()), e.mem.u32(name.addr() + 4)];
                        let manager: u32 = e.global(FONT_MANAGER_INSTANCE);
                        let image_width = e.mem.i32(c + 0x24);
                        let extent = e.mem.i32(c + 0x28).wrapping_add(e.mem.i32(c + 0x2c));
                        typed_call!(FAMILY,0x00a1_a800,manager_make_image(e,Ptr::new(manager),words[0],words[1],pen_x,y,z,image_width,extent))
                    });
                    e.mem.set_u32(slot, image);
                    if image != 0 {
                        typed_call!(crate::dispatch::FAMILY, 0x00a1_1c00, crate::dispatch::templates::append_text_item(e, crate::word_as(list), crate::word_as(slot)));
                    }
                }
            }
        }
        for f in 0..8u32 {
            let shape = e.mem.u32(shapes + 4 * f);
            if shape != 0 {
                attach_rendered(e, out, shape);
            }
        }
        while e.mem.u32(list + 8) != 0 {
            let shape = typed_call!(crate::dispatch::FAMILY, 0x00a1_c080, crate::dispatch::templates::pop_text_head(e, crate::word_as(list)));
            attach_rendered(e, out, shape);
        }
        let first = manager_font(e, 0);
        typed_call!(crate::dispatch::FAMILY, 0x00a1_bfa0, crate::dispatch::menu_arrays::clear_icons(e, crate::word_as(first + 0x44), crate::word_as(1u32)); words first + 0x44, 1u32);
        typed_call!(crate::dispatch::FAMILY, 0x00a1_c2d0, crate::dispatch::templates::clear_text_nodes(e, crate::word_as(list)));
    });
}

// Typed from 00a19a10
pub fn manager_text_doc_add_char(
    e: &mut Engine,
    this: Ptr<TextDoc>,
    char_data: u32,
    skipped: u32,
    new_page: u8,
) {
    let pages = this.at(TextDoc::xPages);
    let page = if e.get(pages, NiTPointerList::m_uiCount) != 0 && new_page == 0 {
        let tail = e.get(pages, NiTPointerList::m_pkTail);
        let last = e.mem.u32(tail + 8);
        typed_call!(
            FAMILY,
            0x00a1_9c00,
            page_add_char(e, Ptr::new(last), char_data, skipped)
        )
    } else {
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x44u32]).u32();
        if block != 0 {
            let width = e.get(this, TextDoc::iPageWidth);
            let height = e.get(this, TextDoc::iPageHeight);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_bc70,
                crate::dispatch::font::init_page(
                    e,
                    crate::word_as(block),
                    crate::word_as(this),
                    crate::word_as(char_data),
                    crate::word_as(width),
                    crate::word_as(height)
                )
            )
            .cast::<TextPage>()
            .addr()
        } else {
            0
        }
    };
    if page != 0 {
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), page);
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ae_8bf0,
                crate::bs_audio::bsaudiomanager::fn_00ae8bf0(
                    e,
                    crate::word_as(this),
                    crate::word_as(local)
                )
            );
        });
    }
}

// Typed from 00a19b00
pub fn manager_text_page_get_char_count_for_font(
    e: &mut Engine,
    this: Ptr<TextPage>,
    font: i32,
) -> i32 {
    let mut count: i32 = 0;
    let mut line_node = e.mem.u32(this.addr());
    while line_node != 0 {
        let line = e.mem.u32(line_node + 8);
        line_node = e.mem.u32(line_node);
        if line == 0 {
            continue;
        }
        let mut char_node = e.mem.u32(line);
        while char_node != 0 {
            let data = e.mem.u32(char_node + 8);
            char_node = e.mem.u32(char_node);
            if data == 0 {
                continue;
            }
            let file = e.mem.u32(data + 0x1c);
            let no_file = file == 0 || e.mem.u8(file) == 0;
            if no_file && e.mem.i32(data) == font {
                count = count.wrapping_add(1);
            }
        }
    }
    count
}

// Typed from 00a19c00
pub fn page_add_char(e: &mut Engine, this: Ptr<TextPage>, char_data: u32, skipped: u32) -> u32 {
    let page = this.addr();
    let mut skipped = i32::from_ne_bytes(skipped.to_ne_bytes());
    let mut space: i32 = 0;
    while skipped > 1 {
        space = space.wrapping_add(e.get(this, TextPage::iLastFontHeight));
        skipped -= 1;
    }
    let line = if e.mem.u32(page + 8) != 0 && skipped == 0 {
        let tail = e.mem.u32(page + 4);
        let last = e.mem.u32(tail + 8);
        typed_call!(
            FAMILY,
            0x00a1_9f70,
            line_add_char(e, Ptr::new(last), char_data, 0)
        )
    } else {
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x30u32]).u32();
        if block != 0 {
            let width = e.get(this, TextPage::iPageWidth);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_bd40,
                crate::dispatch::font::init_line(
                    e,
                    crate::word_as(block),
                    crate::word_as(this),
                    crate::word_as(char_data),
                    crate::word_as(space),
                    crate::word_as(width)
                )
            )
            .cast::<TextLine>()
            .addr()
        } else {
            0
        }
    };
    if char_data != 0 && is_text_char(e, char_data) {
        let font = e.mem.i32(char_data);
        let font_data = e.mem.u32(manager_font(e, font) + 0x38);
        let l = letter(font_data, e.mem.u8(char_data + 4));
        let base = f64::from(e.mem.f32(font_data));
        let rise = super::tile_text::truncate(e, base);
        let below = x87_sub(
            f64::from(e.mem.f32(l + 0x28)),
            f64::from(e.mem.f32(l + 0x34)),
        );
        let drop = super::tile_text::truncate(e, below);
        e.set(this, TextPage::iLastFontHeight, rise.wrapping_add(drop));
    }
    if line == 0 {
        if char_data != 0 && is_text_char(e, char_data) {
            count_font_char(e, page, char_data);
        }
        return 0;
    }
    let mut target = page;
    let line_height = e
        .get(this, TextPage::iHeight)
        .wrapping_add(e.mem.i32(line + 0x14))
        .wrapping_add(e.mem.i32(line + 0x1c));
    if line_height > e.get(this, TextPage::iPageHeight) {
        e.mem.set_i32(line + 0x1c, 0);
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x44u32]).u32();
        let new_page = if block != 0 {
            let doc = e.get(this, TextPage::pDoc);
            let width = e.get(this, TextPage::iPageWidth);
            let height = e.get(this, TextPage::iPageHeight);
            typed_call!(
                FAMILY,
                0x00a1_be10,
                split_page(
                    e,
                    Ptr::new(block),
                    Ptr::new(doc),
                    Ptr::new(line),
                    width,
                    height
                )
            )
            .addr()
        } else {
            0
        };
        target = new_page;
        let rise = e.mem.i32(line + 0x14);
        e.mem.set_i32(target + 0x10, rise);
        e.mem.set_u32(line + 0x2c, target);
    } else {
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), line);
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ae_8bf0,
                crate::bs_audio::bsaudiomanager::fn_00ae8bf0(
                    e,
                    crate::word_as(page),
                    crate::word_as(local)
                )
            );
        });
        let height = e
            .mem
            .i32(line + 0x14)
            .wrapping_add(e.mem.i32(line + 0x1c))
            .wrapping_add(e.get(this, TextPage::iHeight));
        e.set(this, TextPage::iHeight, height);
    }
    if is_text_char(e, char_data) {
        count_font_char(e, target, char_data);
    }
    if target != page {
        target
    } else {
        0
    }
}

// Typed from 00a19f70
pub fn line_add_char(e: &mut Engine, this: Ptr<TextLine>, char_data: u32, at_head: u8) -> u32 {
    let list = this.addr();
    let char_width = e.mem.i32(char_data + 0x24);
    if e.get(this, TextLine::iWidth).wrapping_add(char_width) > e.get(this, TextLine::iPageWidth) {
        if e.mem.u8(char_data + 4) == b' ' {
            typed_call!(FAMILY, 0x00a1_b7f0, set_char(e, Ptr::new(char_data), 0));
            return new_line_after(e, this, char_data);
        }
        let mut node = e.mem.u32(list + 4);
        while node != 0 && e.mem.u8(e.mem.u32(node + 8) + 4) != b' ' {
            node = e.mem.u32(node + 4);
        }
        let new_line = new_line_after(e, this, char_data);
        if node != 0 {
            let mut c = typed_call!(
                crate::dispatch::FAMILY,
                0x00ae_8010,
                crate::dispatch::methods::remove_tail_update_free_node(e, crate::word_as(list))
            );
            while e.mem.u32(list + 8) != 0 && e.mem.u8(c + 4) != b' ' {
                typed_call!(
                    FAMILY,
                    0x00a1_9f70,
                    line_add_char(e, Ptr::new(new_line), c, 1)
                );
                c = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ae_8010,
                    crate::dispatch::methods::remove_tail_update_free_node(e, crate::word_as(list))
                );
                let width = e
                    .get(this, TextLine::iWidth)
                    .wrapping_sub(e.mem.i32(c + 0x24));
                e.set(this, TextLine::iWidth, width);
            }
            if c != 0 {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(c + 0x1c),
                        Ptr::new(0),
                        0
                    )
                );
                e.call(DEALLOCATE, &args![MEMORY_MANAGER, c]);
            }
        } else {
            let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x38u32]).u32();
            let dash = if block != 0 {
                let red = x87_quiet(e.global::<f32>(DEFAULT_RED)).to_bits();
                let green = x87_quiet(e.global::<f32>(DEFAULT_GREEN)).to_bits();
                let blue = x87_quiet(e.global::<f32>(DEFAULT_BLUE)).to_bits();
                typed_call!(
                    FAMILY,
                    0x00a1_b450,
                    construct_char(
                        e,
                        Ptr::new(block),
                        0,
                        b'-',
                        red,
                        green,
                        blue,
                        1.0f32.to_bits(),
                        1
                    )
                )
                .addr()
            } else {
                0
            };
            let mut moved: i32 = 0;
            while e.mem.u32(list + 8) != 0
                && e.get(this, TextLine::iWidth)
                    .wrapping_sub(moved)
                    .wrapping_add(e.mem.i32(dash + 0x24))
                    > e.get(this, TextLine::iPageWidth)
            {
                let c = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ae_8010,
                    crate::dispatch::methods::remove_tail_update_free_node(e, crate::word_as(list))
                );
                typed_call!(
                    FAMILY,
                    0x00a1_9f70,
                    line_add_char(e, Ptr::new(new_line), c, 1)
                );
                moved = moved.wrapping_add(e.mem.i32(c + 0x24));
            }
            let width = e.get(this, TextLine::iWidth).wrapping_sub(moved);
            e.set(this, TextLine::iWidth, width);
            typed_call!(FAMILY, 0x00a1_9f70, line_add_char(e, this, dash, 0));
        }
        return new_line;
    }
    if is_text_char(e, char_data) {
        let mut font_change = false;
        if e.mem.u32(list + 8) == 0 {
            let font = e.mem.u32(char_data);
            let rise: i32 = e.global(FONT_LINE_RISES.wrapping_add(font.wrapping_mul(4)));
            e.set(this, TextLine::iRise, rise);
        }
        if at_head != 0 {
            let first = if e.mem.u32(list + 8) != 0 {
                e.mem.u32(e.mem.u32(list) + 8)
            } else {
                0
            };
            if first != 0 && e.mem.u32(char_data) != e.mem.u32(first) {
                font_change = true;
            }
            let lead = e.mem.i32(char_data + 0x30);
            e.mem.set_i32(char_data + 0x34, lead);
            e.set(this, TextLine::iWidth, e.mem.i32(char_data + 0x24));
            relayout_line(e, this);
        } else {
            let last = if e.mem.u32(list + 8) != 0 {
                e.mem.u32(e.mem.u32(list + 4) + 8)
            } else {
                0
            };
            if last != 0 && e.mem.u32(char_data) != e.mem.u32(last) {
                font_change = true;
            }
            let x = e
                .get(this, TextLine::iWidth)
                .wrapping_add(e.mem.i32(char_data + 0x30));
            e.mem.set_i32(char_data + 0x34, x);
            let width = e
                .get(this, TextLine::iWidth)
                .wrapping_add(e.mem.i32(char_data + 0x24));
            e.set(this, TextLine::iWidth, width);
        }
        if font_change {
            let value = e.mem.i32(char_data + 0x28);
            keep_max(e, this, TextLine::iRise, value);
        }
        let value = e.mem.i32(char_data + 0x2c);
        keep_max(e, this, TextLine::iDrop, value);
    } else {
        if at_head != 0 {
            e.mem.set_i32(char_data + 0x34, 0);
            e.set(this, TextLine::iWidth, e.mem.i32(char_data + 0x24));
            relayout_line(e, this);
        } else {
            let x = e.get(this, TextLine::iWidth);
            e.mem.set_i32(char_data + 0x34, x);
            let width = x.wrapping_add(e.mem.i32(char_data + 0x24));
            e.set(this, TextLine::iWidth, width);
        }
        let value = e.mem.i32(char_data + 0x28);
        keep_max(e, this, TextLine::iRise, value);
        let value = e.mem.i32(char_data + 0x2c);
        keep_max(e, this, TextLine::iDrop, value);
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), char_data);
        if at_head != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_c9f0,
                crate::dispatch::tile_graph::prepend(e, crate::word_as(list), local)
            );
        } else {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ae_8bf0,
                crate::bs_audio::bsaudiomanager::fn_00ae8bf0(e, list, local.addr())
            );
        }
    });
    let page = e.get(this, TextLine::pPage);
    let line_width = e.get(this, TextLine::iWidth);
    let page_width = e.mem.i32(page + 0x0c);
    e.mem.set_i32(
        page + 0x0c,
        if page_width > line_width {
            page_width
        } else {
            line_width
        },
    );
    0
}

// Typed from 00a1a800
#[allow(clippy::too_many_arguments)]
pub fn manager_make_image(
    e: &mut Engine,
    _this: Ptr<FontManager>,
    text: u32,
    text_lengths: u32,
    x: f32,
    y: f32,
    z: f32,
    width: i32,
    height: i32,
) -> u32 {
    e.with_stack(0x10, |e, locals| {
        let argument: Ptr<BSStringT> = locals.cast();
        e.mem.set_u32(argument.addr(), text);
        e.mem.set_u32(argument.addr() + 4, text_lengths);
        let scale_at = locals.addr() + 8;
        let texture_at = locals.addr() + 12;
        let vertices = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x30u32]).u32();
        let uvs = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x20u32]).u32();
        let triangles = typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_1070,
            crate::dispatch::runtime_objects::allocate_bytes(e, 0x0c)
        )
        .addr();
        let top = crate::native::to_float(f64::from(height) + f64::from(z));
        let right = crate::native::to_float(f64::from(width) + f64::from(x));
        store_point(e, vertices, [x, y, top]);
        store_point(e, vertices + 0x0c, [x, y, z]);
        store_point(e, vertices + 0x18, [right, y, top]);
        store_point(e, vertices + 0x24, [right, y, z]);
        for (k, v) in (0u32..).zip([0.0f32, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0].iter()) {
            e.mem.set_f32(uvs + 4 * k, *v);
        }
        let mut i: u32 = 0;
        while i < string_length(e, argument) {
            let at = guarded_at(e, argument, i);
            if e.mem.u8(at) == b'/' {
                e.mem.set_u8(at, b'\\');
            }
            i += 1;
        }
        e.mem.set_f32(scale_at, 1.0);
        let mut texture: u32 = 0;
        let path = e.get(argument, BSStringT::pString);
        if path != 0 && e.mem.u8(path) != 0 {
            e.mem.set_u32(texture_at, 0);
            let held = e.mem.u32(texture_at);
            if held != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![held + 4]);
            }

            let path = e.get(argument, BSStringT::pString);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_fa20,
                crate::dispatch::tile_image::register_texture(
                    e,
                    crate::word_as(path),
                    crate::word_as(scale_at),
                    crate::word_as(texture_at),
                    crate::word_as(0.0f32),
                    Ptr::new(0)
                )
            );
            texture = e.mem.u32(texture_at);
            release_reference(e, texture);
        }
        if texture != 0 {
            let scale = e.mem.f32(scale_at);
            e.mem.set_f32(uvs, 0.0);
            e.mem.set_f32(uvs + 4, 0.0);
            let h = e.vcall(texture, 0x98, &args![]).u32();
            e.mem.set_f32(uvs + 8, 0.0);
            e.mem.set_f32(uvs + 0x0c, scaled_uv(scale, height, h));
            let w = e.vcall(texture, 0x94, &args![]).u32();
            e.mem.set_f32(uvs + 0x10, scaled_uv(scale, width, w));
            e.mem.set_f32(uvs + 0x14, 0.0);
            let w = e.vcall(texture, 0x94, &args![]).u32();
            let u = scaled_uv(scale, width, w);
            let h = e.vcall(texture, 0x98, &args![]).u32();
            let v = scaled_uv(scale, height, h);
            e.mem.set_f32(uvs + 0x18, u);
            e.mem.set_f32(uvs + 0x1c, v);
        }
        for (k, v) in (0u32..).zip([0u16, 1, 2, 2, 1, 3].iter()) {
            e.mem.set_u16(triangles + 2 * k, *v);
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0xd4)
        );
        let shape = if block != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY, 0x00c5_cf30,
                crate::scene::bsscissortrishape::bs_scissor_tri_shape_bs_scissor_tri_shape(e,
                    crate::word_as(block),
                    crate::word_as(4u32),
                    crate::word_as(vertices),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(uvs),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(2u32),
                    crate::word_as(triangles),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                ); registers block, 4u32, vertices, 0u32, 0u32, uvs, 1u32, 0u32, 2u32, triangles, 0u32, 0u32, 0u32, 0u32
            )
            .u32()
        } else {
            0
        };
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0xb0)
        );
        let property = if block != 0 {
            engine_core::typed_call!(crate::shader::FAMILY, 0x00bb_7c30, crate::shader::tile_property::construct(e, crate::word_as(block), crate::word_as(0u32)); words block, 0u32).addr()
        } else {
            0
        };
        engine_core::typed_call!(crate::shader::FAMILY, 0x00bb_7a10, crate::shader::tile_property::set_texture(e, crate::word_as(property), crate::word_as(texture)));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9410,
            crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                e,
                crate::word_as(shape),
                crate::word_as(property)
            )
        );
        let shader = engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_5560, crate::shader::manager::get_shader(e, 0x20)).addr();
        e.mem.set_u32(shape + 0xc0, shader);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(shape))
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(argument),
                Ptr::new(0),
                0
            )
        );
        shape
    })
}

// Typed from 00a1aee0
pub fn add_text_icon(e: &mut Engine, this: Ptr<Font>, name: u32) {
    e.with_stack(0x24, |e, locals| {
        let short = locals.addr();
        let icon = short + 4;
        let rect = icon + 0x10;
        for k in 0..4 {
            e.mem.set_f32(rect + 4 * k, 0.0);
        }
        let manager: u32 = e.global(TEXTURE_ATLAS_MANAGER);
        let atlas_name = this.addr() + 0x3c;
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_6dd0,
            crate::dispatch::tile_graph::get_texture_atlas_info(
                e,
                crate::word_as(manager),
                crate::word_as(name),
                crate::word_as(atlas_name),
                crate::word_as(rect)
            )
        );
        let mut k = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(name))
        )
        .wrapping_sub(1);
        while e.mem.u8(name.wrapping_add(k)) != b'_' {
            k = k.wrapping_sub(1);
        }
        let mut j: u32 = 0;
        while j < 3 {
            let c = e
                .mem
                .u8(name.wrapping_add(k).wrapping_add(j).wrapping_add(1));
            if c == b'.' {
                break;
            }
            e.mem.set_u8(short + j, c);
            j += 1;
        }
        e.mem.set_u8(short + j, 0);
        typed_call!(
            FAMILY,
            0x00a1_4170,
            measure_icon(e, this, Ptr::new(icon), short)
        );
        let array = this.addr() + 0x44;
        let index = typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_c130,
            crate::dispatch::menu_arrays::reserve_icon(e, crate::word_as(array))
        );
        let element = e.mem.u32(array + 4).wrapping_add(index.wrapping_shl(5));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_c1f0,
            crate::dispatch::menu_arrays::reset_icons(
                e,
                crate::word_as(array),
                crate::word_as(element),
                1
            )
        );
        let element = e.mem.u32(array + 4).wrapping_add(index.wrapping_shl(5));
        let bytes = e.mem.bytes(icon, 0x20);
        e.mem.write(element, &bytes);
    });
}

// Typed from 00a1b020
pub fn manager_calculate_string_dimensions(
    e: &mut Engine,
    this: Ptr<FontManager>,
    result: Ptr,
    text: u32,
    font: i32,
    max_width: f32,
    start: i32,
) -> Ptr {
    let out = result.addr();

    let last = e
        .site(
            0x00a1_b032,
            &[u32::from_ne_bytes(font.to_ne_bytes()), this.addr()],
        )
        .map_or(8, |n| i32::from_ne_bytes(n.to_ne_bytes()));
    if !(1..=last).contains(&font) || text == 0 {
        for k in 0..3 {
            let v: u32 = e.global(DIMENSIONS_START + 4 * k);
            e.mem.set_u32(out + 4 * k, v);
        }
        return result;
    }
    let start_point = |e: &Engine, k: u32| e.global::<f32>(DIMENSIONS_START + 4 * k);
    let mut widest = start_point(e, 0);

    let len = i32::from_ne_bytes(
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(text))
        )
        .to_ne_bytes(),
    );
    let font_ptr = |e: &Engine| {
        e.mem.u32(
            this.addr()
                .wrapping_add((u32::from_ne_bytes(font.to_ne_bytes())).wrapping_mul(4))
                .wrapping_sub(4),
        )
    };
    let letters = e.mem.u32(font_ptr(e) + 0x38).wrapping_add(FONT_LETTERS);
    let mut break_x = 0.0f32;
    let mut x = 0.0f32;
    let padding = typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_b3a0,
        crate::dispatch::font::line_padding(e, crate::word_as(this), crate::word_as(font))
    );
    let mut previous = 0.0f32;
    let mut hyphen = false;
    let mut lines: i32 = 1;
    let mut height = x87_quiet(e.mem.f32(letters + 0x728));
    let mut i = start;
    while i < len {
        let c = e.with_stack(4, |e, p| {
            e.mem.set_u8(
                p.addr(),
                e.mem
                    .u8(text.wrapping_add(u32::from_ne_bytes(i.to_ne_bytes()))),
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_22b0,
                crate::dispatch::font::convert_quote(e, crate::word_as(p))
            );
            e.mem.u8(p.addr())
        });
        let mut advance = letter_extent(e, letters.wrapping_add(u32::from(c) * FONT_LETTER_SIZE));
        match c {
            b'\t' => {
                let tab = f64::from(e.global::<f32>(TAB_WIDTH_FLOAT));
                let rem = crate::native::to_float(typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_9130,
                    crate::crt::crt_d::fmod(e, f64::from(x), tab)
                ));
                let tab_double: f64 = e.global(TAB_WIDTH_DOUBLE);
                advance = (x87_step(tab_double) - f64::from(rem)).single();
            }
            b'\n' | b' ' => {
                break_x = x87_quiet(x);
                hyphen = false;
            }
            b'~' => {
                break_x = crate::native::to_float(add_dash_extent(e, letters, f64::from(x)));
                hyphen = true;
            }
            _ => {}
        }
        if c != b'~' {
            x = crate::native::to_float(f64::from(x) + f64::from(advance));
        }

        if (f64::from(max_width)) < f64::from(x) || c == b'\n' {
            if break_x <= 0.0 || break_x.is_nan() {
                let without = x87_sub(
                    x87_sub(f64::from(x), f64::from(advance)),
                    f64::from(previous),
                );
                break_x = crate::native::to_float(add_dash_extent(e, letters, without));
                x = crate::native::to_float(f64::from(advance) + f64::from(previous));
            } else {
                x = crate::native::to_float(f64::from(x) - f64::from(break_x));
                if !hyphen {
                    if c == b'\n' {
                        x = 0.0;
                    } else {
                        let width = x87_add(
                            f64::from(e.mem.f32(letters + 0x72c)),
                            f64::from(e.mem.f32(letters + 0x724)),
                        );
                        let space = x87_add(width, f64::from(e.mem.f32(letters + 0x730)));
                        x = crate::native::to_float(x87_sub(f64::from(x), space));
                    }
                }
            }
            widest = x87_keep_larger(widest, break_x);
            let base = f64::from(e.mem.f32(e.mem.u32(font_ptr(e) + 0x38)));
            height = crate::native::to_float(x87_add(
                x87_add(f64::from(padding), base),
                f64::from(height),
            ));
            break_x = 0.0;
            lines = lines.wrapping_add(1);
        }
        previous = x87_quiet(advance);
        i = i.wrapping_add(1);
    }
    widest = x87_keep_larger(widest, x);
    e.mem.set_f32(out, widest);
    e.mem.set_f32(out + 4, height);
    e.mem
        .set_f32(out + 8, crate::native::to_float(f64::from(lines)));
    result
}

// Typed from 00a1b450
#[allow(clippy::too_many_arguments)]
pub fn construct_char(
    e: &mut Engine,
    this: Ptr<CharData>,
    font: i32,
    c: u8,
    red: u32,
    green: u32,
    blue: u32,
    alpha: u32,
    justification: i32,
) -> Ptr<CharData> {
    let color = this.addr() + 8;
    for k in 0..4 {
        e.mem.set_f32(color + 4 * k, 0.0);
    }
    let name = this.at(CharData::xFilename);
    e.set(name, BSStringT::pString, 0);
    e.set(name, BSStringT::sLen, 0);
    e.set(name, BSStringT::sMaxLen, 0);
    let clamped = if font < 8 { font } else { 8 };
    e.set(
        this,
        CharData::iFontIndex,
        if clamped < 0 { 0 } else { clamped },
    );
    e.set(this, CharData::cChar, c);
    for (k, v) in (0u32..).zip([red, green, blue, alpha].iter()) {
        e.mem.set_u32(color + 4 * k, *v);
    }
    e.set(this, CharData::iJustification, justification);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(e, crate::word_as(name), Ptr::new(0), 0)
    );
    let index = e.get(this, CharData::iFontIndex);
    let font_data = e.mem.u32(manager_font(e, index) + 0x38);
    let l = letter(font_data, e.get(this, CharData::cChar));
    let width = f64::from(e.mem.f32(l + 0x24));
    let advance = if width == 0.0 {
        0.0
    } else {
        x87_add(
            f64::from(e.mem.f32(l + 0x2c)),
            f64::from(e.mem.f32(l + 0x30)),
        )
    };
    let w = super::tile_text::truncate(e, advance);
    e.set(this, CharData::iWidth, w);
    let index = e.get(this, CharData::iFontIndex);
    let font_data = e.mem.u32(manager_font(e, index) + 0x38);
    let base = f64::from(e.mem.f32(font_data));
    let rise = super::tile_text::truncate(e, base);
    e.set(this, CharData::iRise, rise);
    let drop = x87_sub(
        f64::from(e.mem.f32(l + 0x28)),
        f64::from(e.mem.f32(l + 0x34)),
    );
    let drop = super::tile_text::truncate(e, drop);
    e.set(this, CharData::iDrop, drop);
    e.set(this, CharData::iLeadingEdge, 0);
    e.set(this, CharData::iX, 0);
    this
}

// Typed from 00a1b660
pub fn copy_char(e: &mut Engine, this: Ptr<CharData>) -> Ptr<CharData> {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x38u32]).u32();
    let copy: Ptr<CharData> = if block != 0 {
        let color = this.addr() + 8;
        let words = [
            e.mem.u32(color),
            e.mem.u32(color + 4),
            e.mem.u32(color + 8),
            e.mem.u32(color + 12),
        ];
        let font = e.get(this, CharData::iFontIndex);
        let c = e.get(this, CharData::cChar);
        let justification = e.get(this, CharData::iJustification);
        typed_call!(
            FAMILY,
            0x00a1_b450,
            construct_char(
                e,
                Ptr::new(block),
                font,
                c,
                words[0],
                words[1],
                words[2],
                words[3],
                justification
            )
        )
    } else {
        Ptr::NULL
    };
    typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8470,
        crate::extra_data::object_templates::bs_string_t_set(
            e,
            crate::word_as(copy.addr() + 0x1c),
            crate::word_as(this.addr() + 0x1c)
        )
    );
    for f in [
        CharData::iWidth,
        CharData::iRise,
        CharData::iDrop,
        CharData::iX,
    ] {
        let v = e.get(this, f);
        e.set(copy, f, v);
    }
    e.set(copy, CharData::iLeadingEdge, 0);
    copy
}

// Typed from 00a1b7f0
pub fn set_char(e: &mut Engine, this: Ptr<CharData>, c: u8) {
    e.set(this, CharData::cChar, c);
    let file = e.mem.u32(this.addr() + 0x1c);
    let no_file = file == 0 || e.mem.u8(file) == 0;
    if no_file {
        let index = e.get(this, CharData::iFontIndex);
        let font_data = e.mem.u32(manager_font(e, index) + 0x38);
        let l = letter(font_data, e.get(this, CharData::cChar));
        let extra = if e.mem.f32(l + 0x24) == 0.0 {
            0.0
        } else {
            x87_add(
                f64::from(e.mem.f32(l + 0x30)),
                f64::from(e.mem.f32(l + 0x2c)),
            )
        };
        let width = x87_add(f64::from(e.mem.f32(l + 0x24)), extra);
        let width = super::tile_text::truncate(e, width);
        e.set(this, CharData::iWidth, width);
        let index = e.get(this, CharData::iFontIndex);
        let font_data = e.mem.u32(manager_font(e, index) + 0x38);
        let base = f64::from(e.mem.f32(font_data));
        let rise = super::tile_text::truncate(e, base);
        e.set(this, CharData::iRise, rise);
        let index = e.get(this, CharData::iFontIndex);
        let font = manager_font(e, index);
        let drop = x87_quiet(e.mem.f32(font + 0x30));
        let drop = super::tile_text::truncate(e, -(f64::from(drop)));
        e.set(this, CharData::iDrop, drop);
        e.set(this, CharData::iLeadingEdge, 0);
    }
    e.set(this, CharData::iX, 0);
}

// Typed from 00a1be10
pub fn split_page(
    e: &mut Engine,
    this: Ptr<TextPage>,
    doc: Ptr<TextDoc>,
    line: Ptr<TextLine>,
    page_width: i32,
    page_height: i32,
) -> Ptr<TextPage> {
    super::templates::reset_list(e, this.addr());
    let height = e
        .get(line, TextLine::iDrop)
        .wrapping_add(e.get(line, TextLine::iRise));
    e.set(this, TextPage::iHeight, height);
    e.set(this, TextPage::iPageWidth, page_width);
    e.set(this, TextPage::iPageHeight, page_height);
    e.set(this, TextPage::pDoc, doc.addr());
    let line_at = e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), line.addr());
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ae_8bf0,
            crate::bs_audio::bsaudiomanager::fn_00ae8bf0(
                e,
                crate::word_as(this),
                crate::word_as(local)
            )
        );
        e.mem.u32(local.addr())
    });
    e.set(this, TextPage::iLastFontHeight, 0x23);
    e.mem.set_u32(line_at + 0x2c, this.addr());
    for i in 0..8 {
        e.mem.set_u32(this.addr() + 0x20 + 4 * i, 0);
    }
    this
}
