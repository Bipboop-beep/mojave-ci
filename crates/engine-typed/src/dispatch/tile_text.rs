//! Font and hypertext geometry with the UI Organizer scale hook.
use engine_core::prelude::*;
use engine_core::types::{BSSimpleArray, BSStringT};

use super::widget::{
    Tile, TRAIT_ALPHA, TRAIT_BLUE, TRAIT_BRIGHTNESS, TRAIT_CLIPS, TRAIT_DEPTH, TRAIT_FONT,
    TRAIT_GREEN, TRAIT_HEIGHT, TRAIT_IS_HTML, TRAIT_JUSTIFY, TRAIT_LINE_GAP, TRAIT_PAGE_NUM,
    TRAIT_RED, TRAIT_STRING, TRAIT_VISIBLE, TRAIT_WIDTH, TRAIT_WRAP_LIMIT, TRAIT_WRAP_LINES,
    TRAIT_WRAP_WIDTH, TRAIT_X, TRAIT_Y,
};

crate::image! {
    /// `TileText` (Xbox PDB), using PC field offsets.
    pub struct TileText / TileTextImage: 0x4c {
        0x00 bytes_00: [u8; 56],
        0x38 fTextWidth: f32,
        0x3c xOffset: f32,
        0x40 bytes_40: [u8; 8],
        0x48 bIsHyper: bool,
        0x49 bytes_49: [u8; 3],
    }
}

crate::image! {
    /// `Font` (Xbox PDB), using PC field offsets.
    pub struct Font / FontImage: 0x54 {
        0x00 iRefCount: u16,
        0x02 bytes_02: [u8; 2],
        0x04 pFontFile: u32,
        0x08 iFontNum: i32,
        0x0c pTextureData: u32,
        0x10 bytes_10: [u8; 28],
        0x2c fFontHeight: f32,
        0x30 fMaxDrop: f32,
        0x34 iLineOverlap: i32,
        0x38 pFontData: u32,
        0x3c IconAtlasTextureName: Inline<BSStringT> = [u8; 8],
        0x44 ButtonIcons: Inline<BSSimpleArray> = [u8; 16],
    }
}

crate::image! {
    /// `ManagerTextData` (Xbox PDB), using PC field offsets.
    pub struct ManagerTextData / ManagerTextDataImage: 0x40 {
        0x00 iDefaultFont: i32,
        0x04 iJustification: i32,
        0x08 xColor: u32,
        0x0c bytes_0c: [u8; 12],
        0x18 cLineSep: u8,
        0x19 bytes_19: [u8; 3],
        0x1c iWidth: i32,
        0x20 iHeight: i32,
        0x24 iPageNum: i32,
        0x28 iLines: i32,
        0x2c iNumPages: i32,
        0x30 iNumLines: i32,
        0x34 bIsHypertext: u8,
        0x35 bytes_35: [u8; 3],
        0x38 xNewText: Inline<BSStringT> = [u8; 8],
    }
}

pub const UIO_TEXT_SCALE_SITE: u32 = 0x00a2_21f8;
const FONT_MANAGER: u32 = 0x011f_33f8;
const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;
const FULL: u32 = 0x0102_3cd8;
const EMPTY_STRING: u32 = 0x0101_1584;
const SPACE: u32 = 0x0102_0770;
const ZERO: u32 = 0x0101_2060;
const ALPHA_SCALE: u32 = 0x0101_e568;
const DEPTH_STEP: u32 = 0x0106_f290;
const DEFAULT_COLOR: [u32; 3] = [0x0109_5268, 0x0109_5264, 0x0109_5260];
const TRAIT_PAGE_COUNT: i32 = 0xfd5;
const LINE_SEPARATOR: u32 = 10;

pub(super) fn truncate(e: &mut Engine, value: f64) -> i32 {
    typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, value); registers value).i32()
}

fn trait_value(e: &mut Engine, this: Ptr<TileText>, trait_id: i32) -> f64 {
    f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(trait_id))
    ))
}

// Typed from 00a21a10
pub fn init(
    e: &mut Engine,
    this: Ptr<TileText>,
    parent: Ptr<Tile>,
    name: Ptr,
    set_parent_arg: u32,
) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_f600,
        crate::dispatch::tile_graph::init(
            e,
            crate::word_as(this),
            crate::word_as(parent),
            crate::word_as(name),
            crate::word_as(set_parent_arg)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(this),
            crate::word_as(TRAIT_STRING),
            crate::word_as(EMPTY_STRING),
            crate::word_as(1u32)
        );
        words this, TRAIT_STRING, EMPTY_STRING, 1u32
    );
    for trait_id in [
        TRAIT_BRIGHTNESS,
        TRAIT_RED,
        TRAIT_GREEN,
        TRAIT_BLUE,
        TRAIT_ALPHA,
    ] {
        let full = x87_quiet_bits(e.global::<u32>(FULL));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(this),
                crate::word_as(trait_id),
                crate::word_as(full),
                crate::word_as(1u32)
            );
            words this, trait_id, full, 1u32
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(this),
            crate::word_as(TRAIT_VISIBLE),
            crate::word_as(1.0f32),
            crate::word_as(1u32)
        );
        words this, TRAIT_VISIBLE, 1.0f32, 1u32
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_74d0,
        crate::dispatch::tile_graph::set_needs_update(e, crate::word_as(this), 3)
    );
}

fn place_text_shape(e: &mut Engine, this: Ptr<TileText>, shape: u32, x: u32, y: u32) {
    let depth = trait_value(e, this, TRAIT_DEPTH);
    let z = x87_store32(x87_mul(depth, e.global::<f64>(DEPTH_STEP)));
    let translation = [x87_quiet_bits(x), x87_quiet_bits(z), x87_quiet_bits(y)];
    for (i, word) in (0u32..).zip(translation.iter()) {
        e.mem.set_u32(shape + 0x58 + 4 * i, *word);
    }
    let model = e.get(this.cast::<Tile>(), Tile::spModel);
    e.vcall(model.addr(), NODE_ATTACH_CHILD_SLOT, &args![shape, 1u32]);
}

fn clamped_length(length: u32) -> u16 {
    u16::try_from(length).unwrap_or(u16::MAX)
}

// Typed from 00a21af0
pub fn make_node(e: &mut Engine, this: Ptr<TileText>) -> Ptr {
    let tile = this.cast::<Tile>();
    let mut parent = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_89c0,
        crate::dispatch::tile_graph::get_parent_model(e, crate::word_as(this))
    )
    .addr();
    let x = x87_store32(trait_value(e, this, TRAIT_X));
    let y = x87_store32(-trait_value(e, this, TRAIT_Y));
    let value = trait_value(e, this, TRAIT_WRAP_WIDTH);
    let wrap_width = truncate(e, value);
    let value = trait_value(e, this, TRAIT_WRAP_LIMIT);
    let wrap_limit = truncate(e, value);
    let value = trait_value(e, this, TRAIT_WRAP_LINES);
    let mut wrap_lines = truncate(e, value);
    let value = trait_value(e, this, TRAIT_LINE_GAP);
    let line_gap = truncate(e, value);
    let value = trait_value(e, this, TRAIT_JUSTIFY);
    let justify = truncate(e, value);
    let value = trait_value(e, this, TRAIT_FONT);
    let font = truncate(e, value);
    let font_index = (if font > 1 { font } else { 1 }) - 1;
    let manager = Ptr::<()>::new(e.global::<u32>(FONT_MANAGER));
    let font_object = if manager.is_null() {
        Ptr::<Font>::NULL
    } else {
        Ptr::new(
            e.mem.u32(
                manager
                    .addr()
                    .wrapping_add((u32::from_ne_bytes(font_index.to_ne_bytes())).wrapping_mul(4)),
            ),
        )
    };
    let value = trait_value(e, this, TRAIT_PAGE_NUM);
    let page = truncate(e, value);
    let is_html = trait_value(e, this, TRAIT_IS_HTML) > e.global::<f64>(ZERO);
    let alpha = x87_store32(trait_value(e, this, TRAIT_ALPHA));

    // The executable reads brightness and the default colors even though it discards them.
    x87_store32(trait_value(e, this, TRAIT_BRIGHTNESS));
    let scaled_alpha = if x87_load32(alpha) == e.global::<f64>(ZERO) {
        0.0
    } else {
        x87_div(x87_load32(alpha), e.global::<f64>(ALPHA_SCALE))
    };
    let color = [
        1.0f32.to_bits(),
        1.0f32.to_bits(),
        1.0f32.to_bits(),
        x87_store32(scaled_alpha),
    ];
    if font_object.is_null() || e.get(font_object, Font::pFontData) == 0 {
        return Ptr::NULL;
    }

    e.with_stack(0x70, |e, locals| {
        let text = locals.addr();
        let color_at = text + 8;
        let width_at = text + 0x18;
        let limit_at = text + 0x1c;
        let shape_at = text + 0x20;
        let icons_at = text + 0x24;
        let block = Ptr::<ManagerTextData>::new(text + 0x28);
        let argument = text + 0x68;
        for (i, word) in (0u32..).zip(color.iter()) {
            e.mem.set_u32(color_at + 4 * i, *word);
        }
        e.mem.set_i32(width_at, wrap_width);
        e.mem.set_i32(limit_at, wrap_limit);

        typed_call!(
            crate::magic::FAMILY,
            0x0040_c0e0,
            crate::magic::lifecycle::construct(e, crate::word_as(text), crate::word_as(SPACE))
        );
        let string = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11f0,
            crate::dispatch::tile::get_string(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_STRING)
            )
        )
        .addr();
        if string != 0 && e.mem.i8(string) != 0 {
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37f0,
                crate::magic::effect_processing::bs_string_set(
                    e,
                    crate::word_as(text),
                    crate::word_as(string),
                    0
                )
            );
        }
        if e.mem.i32(width_at) < 1 {
            let width = f64::from(typed_call!(
                crate::interface::FAMILY,
                0x0070_6e00,
                crate::interface::interface_cpp_p2::interface_get_screen_width(e)
            ));
            let width = truncate(e, width);
            e.mem.set_i32(width_at, width);
        }
        if wrap_lines < 1 {
            wrap_lines = 0x7fff_ffff;
        }

        let data = e.get(font_object, Font::pFontData);
        let base_line = if data != 0 {
            x87_load32(e.mem.u32(data))
        } else {
            0.0
        };
        let base_line = truncate(e, base_line);
        let data = e.get(font_object, Font::pFontData);
        if data != 0 {
            let raised = x87_store32(f64::from(base_line.wrapping_add(line_gap)));
            e.mem.set_u32(data, raised);
        }

        let new_fonts = e.mem.u8(e.global::<u32>(FONT_MANAGER) + 0x20) != 0;
        if is_html || new_fonts {
            let node_block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0xac)
            );
            let node = if node_block == 0 {
                0
            } else {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_ecb0,
                    crate::scene::node::node_new(e, crate::word_as(node_block), 0)
                )
                .addr()
            };
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(this.byte_add(0x2c)),
                    crate::word_as(node)
                )
            );

            for address in DEFAULT_COLOR {
                x87_quiet_bits(e.global::<u32>(address));
            }
            let colour = block.addr() + ManagerTextData::xColor.off;
            for i in 0..4 {
                e.mem.set_f32(colour + 4 * i, 0.0);
            }
            let new_text = block.addr() + ManagerTextData::xNewText.off;
            e.mem.set_u32(new_text, 0);
            e.mem
                .set_u16(new_text + 4, clamped_length(std::hint::black_box(0)));
            e.mem
                .set_u16(new_text + 6, clamped_length(std::hint::black_box(0)));
            e.set(block, ManagerTextData::iDefaultFont, 0);
            e.set(block, ManagerTextData::iJustification, 1);
            e.set(
                block,
                ManagerTextData::cLineSep,
                LINE_SEPARATOR.to_le_bytes()[0],
            );
            e.set(block, ManagerTextData::iWidth, 0x7fff_ffff);
            e.set(block, ManagerTextData::iHeight, 0x7fff_ffff);
            e.set(block, ManagerTextData::iPageNum, 0);
            e.set(block, ManagerTextData::iNumPages, 0);
            e.set(block, ManagerTextData::iNumLines, 0);
            e.set(block, ManagerTextData::bIsHypertext, 0);

            e.set(block, ManagerTextData::iDefaultFont, font_index);
            let width = e.mem.i32(width_at);
            let width = if width != 0 { width } else { 0x7fff_ffff };
            e.set(block, ManagerTextData::iWidth, width);
            e.set(block, ManagerTextData::iJustification, justify);
            for i in 0..4 {
                let word = e.mem.u32(color_at + 4 * i);
                e.mem.set_u32(colour + 4 * i, word);
            }
            let limit = e.mem.i32(limit_at);
            let limit = if limit != 0 { limit } else { 0x7fff_ffff };
            e.set(block, ManagerTextData::iHeight, limit);
            e.set(block, ManagerTextData::iPageNum, page);
            e.set(block, ManagerTextData::iLines, wrap_lines);
            e.set(block, ManagerTextData::bIsHypertext, u8::from(is_html));

            let model = e.get(tile, Tile::spModel);
            typed_call!(
                crate::magic::FAMILY,
                0x0040_47f0,
                crate::magic::methods::effectitem_query_in_order(
                    e,
                    crate::word_as(argument),
                    crate::word_as(text)
                )
            );
            let words = (e.mem.u32(argument), e.mem.u32(argument + 4));
            let manager = e.global::<u32>(FONT_MANAGER);
            let made = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a1_8f00, crate::dispatch::text_layout::manager_create_text(e, crate::word_as(manager), crate::word_as(words.0), crate::word_as(words.1), crate::word_as(block), crate::word_as(model)));
            if !made {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(new_text),
                        Ptr::new(0),
                        0
                    )
                );
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(text),
                        Ptr::new(0),
                        0
                    )
                );
                return Ptr::NULL;
            }
            let width = e.get(block, ManagerTextData::iWidth);
            e.mem.set_i32(width_at, width);
            let height = e.get(block, ManagerTextData::iHeight);
            e.mem.set_i32(limit_at, height);
            let pages = e.get(block, ManagerTextData::iNumPages);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_12d0,
                crate::dispatch::tile::set_float(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_PAGE_COUNT),
                    crate::word_as(x87_store32(f64::from(pages))),
                    crate::word_as(1u32)
                );
                words this, TRAIT_PAGE_COUNT, x87_store32(f64::from(pages)), 1u32
            );
            let hyper = e.get(block, ManagerTextData::bIsHypertext);
            e.mem.set_u8(this.addr() + TileText::bIsHyper.off, hyper);
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37f0,
                crate::magic::effect_processing::bs_string_set(
                    e,
                    crate::word_as(new_text),
                    Ptr::new(0),
                    0
                )
            );
        } else {
            e.mem.set_u32(shape_at, 0);
            e.mem.set_u32(icons_at, 0);
            let node_block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0xac)
            );
            let node = if node_block == 0 {
                0
            } else {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_ecb0,
                    crate::scene::node::node_new(e, crate::word_as(node_block), 0)
                )
                .addr()
            };
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(this.byte_add(0x2c)),
                    crate::word_as(node)
                )
            );

            let uio = e.uio() && {
                let at = [
                    this.addr(),
                    font_object.addr(),
                    text,
                    width_at,
                    limit_at,
                    u32::from_ne_bytes(wrap_lines.to_ne_bytes()),
                    u32::from_ne_bytes(justify.to_ne_bytes()),
                    color_at,
                    shape_at,
                    icons_at,
                ];
                e.site(UIO_TEXT_SCALE_SITE, &at).is_some()
            };
            if !uio {
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a1_2880, crate::dispatch::text_layout::create_text(e, crate::word_as(font_object), crate::word_as(text), crate::word_as(width_at), crate::word_as(limit_at), crate::word_as(0u32), crate::word_as(wrap_lines), crate::word_as(justify), crate::word_as(LINE_SEPARATOR), crate::word_as(color_at), crate::word_as(shape_at), crate::word_as(icons_at)); words font_object, text, width_at, limit_at, 0u32, wrap_lines, justify, LINE_SEPARATOR, color_at, shape_at, icons_at);
            }
            let shape = e.mem.u32(shape_at);
            for i in 0..3 {
                let word = e.mem.u32(shape + 0x58 + 4 * i);
                e.mem
                    .set_u32(this.addr() + TileText::xOffset.off + 4 * i, word);
            }
            place_text_shape(e, this, shape, x, y);
            let icons = e.mem.u32(icons_at);
            if icons != 0 {
                place_text_shape(e, this, icons, x, y);
            }
        }

        let data = e.get(font_object, Font::pFontData);
        if data != 0 {
            e.mem.set_u32(data, x87_store32(f64::from(base_line)));
        }
        let width = e.mem.i32(width_at);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_WIDTH),
                crate::word_as(x87_store32(f64::from(width))),
                crate::word_as(1u32)
            );
            words this, TRAIT_WIDTH, x87_store32(f64::from(width)), 1u32
        );
        let height = e.mem.i32(limit_at);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_HEIGHT),
                crate::word_as(x87_store32(f64::from(height))),
                crate::word_as(1u32)
            );
            words this, TRAIT_HEIGHT, x87_store32(f64::from(height)), 1u32
        );
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_7530, crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(this), 9));
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(this), crate::word_as(TRAIT_CLIPS))
        ) {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_7530, crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(this), 0x100));
        }
        if parent == 0 {
            parent = typed_call!(
                crate::interface::FAMILY,
                0x0070_6d30,
                crate::interface::interface_cpp_p2::interface_get_interface_root(e)
            );
        }
        let model = e.get(tile, Tile::spModel);
        e.vcall(parent, NODE_ATTACH_CHILD_SLOT, &args![model, 1u32]);

        let model = e.get(tile, Tile::spModel);
        let visible = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(this), crate::word_as(TRAIT_VISIBLE))
        );
        let flags = e.mem.u32(model.addr() + 0x30);
        if !visible {
            e.mem.set_u32(model.addr() + 0x30, flags | 1);
        } else {
            e.mem.set_u32(model.addr() + 0x30, flags & !1);
        }
        let model = e.get(tile, Tile::spModel);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(model))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0070_7930,
            crate::interface::interface_cpp_p2::interface_set_need_to_update(
                e,
                crate::word_as(1u32)
            );
            words 1u32
        );
        let extra_block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x14)
        );
        let extra = if extra_block == 0 {
            0
        } else {
            let model = e.get(tile, Tile::spModel);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_f610,
                super::tile_rect::extra(
                    e,
                    crate::word_as(extra_block),
                    crate::word_as(this),
                    crate::word_as(model)
                )
            )
            .addr()
        };
        let model = e.get(tile, Tile::spModel);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_bca0,
            crate::nimain::object_net::add_extra_data_unnamed(
                e,
                crate::word_as(model),
                crate::word_as(extra)
            )
        );
        let model = e.get(tile, Tile::spModel);
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(e, crate::word_as(text), Ptr::new(0), 0)
        );
        model
    })
}

// Typed from 00a225b0
pub fn post_parse(
    e: &mut Engine,
    this: Ptr<TileText>,
    trait_id: i32,
    value: f32,
    previous: Ptr,
) -> Ptr<TileText> {
    if trait_id == TRAIT_STRING {
        let string = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11f0,
            crate::dispatch::tile::get_string(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_STRING)
            )
        )
        .addr();
        if string == 0
            || u32::from_ne_bytes(
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6da0,
                    crate::crt::string::strcmp(e, crate::word_as(previous), crate::word_as(string))
                )
                .to_ne_bytes(),
            ) == 0
        {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7530,
                crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(this), 2)
            );
            return this;
        }
    } else if trait_id == TRAIT_JUSTIFY {
        let current = trait_value(e, this, TRAIT_JUSTIFY);
        if x87_load32(value.to_bits()) != current {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_7530,
                crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(this), 2)
            );
            return this;
        }
    }
    Ptr::NULL
}
