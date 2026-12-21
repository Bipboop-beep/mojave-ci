use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{text_layout, DISPATCH};

use engine_core::types::BSStringT;
use text_layout::CharData;
use text_layout::FontManager;
use text_layout::TextData;
use text_layout::TextDoc;
use text_layout::TextLine;
use text_layout::TextPage;
use text_layout::{Font, ManagerTextData};
pub(crate) const REALLOCATE: u32 = 0x00aa_4150;

pub(crate) const STRLEN: u32 = 0x00ec_6130;

pub(crate) const STRCPY_S: u32 = 0x00ec_65a6;

pub(crate) const FMOD: u32 = 0x00ec_9130;

pub(crate) const FTOL: u32 = 0x00ec_62c0;

pub(crate) const BS_STRING_SET: u32 = 0x0040_37f0;

pub(crate) const NI_BOUND_COMPUTE_FROM_DATA: u32 = 0x00a7_ee30;

pub(crate) const NI_GEOMETRY_DATA_SET_CONSISTENCY: u32 = 0x00a6_7050;

pub(crate) const NI_TLIST_ADD_NODE_TAIL: u32 = 0x00a1_1db0;

pub(crate) const TEXT_DATA_CONSTRUCTOR: u32 = 0x0075_9330;

pub(crate) const TEXT_DATA_DESTRUCTOR: u32 = 0x0075_93e0;

pub(crate) const FONT_MANAGER_INSTANCE: u32 = 0x011f_33f8;

pub(crate) const ZERO_DOUBLE: u32 = 0x0101_2060;

pub(crate) const FLOAT_MAX: u32 = 0x0101_6970;

pub(crate) const TWO_DOUBLE: u32 = 0x0101_1590;

pub(crate) const TAB_WIDTH_FLOAT: u32 = 0x0102_f0f8;

pub(crate) const TAB_WIDTH_DOUBLE: u32 = 0x0107_31a8;

pub(crate) const MEMSET: u32 = 0x00ec_61c0;

pub(crate) const SPRINTF: u32 = 0x00ec_623a;

pub(crate) const STRCPY: u32 = 0x00ec_6370;

pub(crate) const MEMMOVE: u32 = 0x00ec_7230;

pub(crate) const FORMAT_S: u32 = 0x0040_6d00;

pub(crate) const FIND_TEXT_REPLACEMENT_STRING: u32 = 0x0070_70c0;

pub(crate) const TEST_CONSTANT_FOR_GAME_SETTINGS: u32 = 0x0070_73d0;

pub(crate) const SIMPLE_LIST_ADD_TAIL: u32 = 0x00af_25b0;

pub(crate) const PERCENT_S: u32 = 0x0101_9f08;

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

pub(crate) const NI_TRI_SHAPE_DATA_GET_TRI_LIST: u32 = 0x00a7_b850;

pub(crate) const NI_ALLOC: u32 = 0x00aa_1070;

pub(crate) const NI_NEW: u32 = 0x00aa_13e0;

pub(crate) const BS_SCISSOR_TRI_SHAPE_CONSTRUCTOR: u32 = 0x00c5_cf30;

pub(crate) const NI_FIXED_STRING_CREATE: u32 = 0x00a5_b690;

pub(crate) const NI_OBJECT_NET_SET_NAME: u32 = 0x00a5_b950;

pub(crate) const NI_FIXED_STRING_EMPTY: u32 = 0x0109_b220;

pub(crate) const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

pub(crate) const TILE_SHADER_PROPERTY_CONSTRUCTOR: u32 = 0x00bb_7c30;

pub(crate) const NI_AV_OBJECT_ATTACH_PROPERTY: u32 = 0x0043_9410;

pub(crate) const BS_SHADER_MANAGER_PREPARE_OBJECT: u32 = 0x00b5_7e30;

pub(crate) const TILE_SHADER_PROPERTY_SET_TILE_TEXTURE: u32 = 0x00bb_7a10;

pub(crate) const NI_AV_OBJECT_UPDATE_PROPERTIES: u32 = 0x00a5_a040;

pub(crate) const INTERFACE_ATTACH_DEFAULT_ALPHA_PROPERTY: u32 = 0x0070_6d50;

pub(crate) const INTERFACE_TEXT_ICONS_NAME: u32 = 0x0109_50c4;

pub(crate) const ICON_SHADER_COLOR: u32 = 0x011a_9be0;

pub(crate) const STRNCPY_S: u32 = 0x00ec_8d5f;

pub(crate) const TEXTURES_PATH_FORMAT: u32 = 0x0104_a64c;

pub(crate) const NI_SOURCE_TEXTURE_CREATE: u32 = 0x00a5_fd70;

pub(crate) const FILE_FINDER_GET_FILE: u32 = 0x00af_df20;

pub(crate) const PRINT_MESSAGE: u32 = 0x005b_5e40;

pub(crate) const SPACE_STRING: u32 = 0x0102_0770;

pub(crate) const BS_STRING_APPEND: u32 = 0x0040_4820;

pub(crate) const MEMCPY_S: u32 = 0x00ec_7c66;

pub(crate) const BS_STRING_ASSIGN: u32 = 0x0040_47f0;

pub(crate) const POINTER_LIST_ADD_TAIL: u32 = 0x00ae_8bf0;

pub(crate) const TILE_GET_TEXTURE_ATLAS_INFO: u32 = 0x00a0_6dd0;

pub(crate) const BUTTON_ICONS_NEW_INDEX: u32 = 0x00a1_c130;

pub(crate) const BUTTON_ICONS_CONSTRUCT: u32 = 0x00a1_c1f0;

pub(crate) const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

pub(crate) const BS_STRING_ASSIGN_FROM: u32 = 0x0043_8470;

pub(crate) const DEFAULT_RED: u32 = 0x0109_5268;

pub(crate) const DEFAULT_GREEN: u32 = 0x0109_5264;

pub(crate) const DEFAULT_BLUE: u32 = 0x0109_5260;

pub(crate) const POINTER_LIST_REMOVE_HEAD: u32 = 0x00ae_7f90;

pub(crate) const POINTER_LIST_DESTRUCTOR: u32 = 0x00ae_8370;

pub(crate) const POINTER_LIST_REMOVE_ALL: u32 = 0x00a1_c2d0;

pub(crate) const DIMENSIONS_START: u32 = 0x011f_426c;

pub(crate) const TOUPPER: u32 = 0x00ec_a7f4;

pub(crate) const STRICMP: u32 = 0x00ec_68e4;

pub(crate) const ATOL: u32 = 0x00ec_a6d3;

pub(crate) const SSCANF: u32 = 0x00ec_a4a6;

pub(crate) const BS_STRING_STR_CMP: u32 = 0x0040_8a80;

pub(crate) const BS_STRING_APPEND_STRING: u32 = 0x007e_0d80;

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

pub(crate) const POINTER_LIST_REMOVE_TAIL: u32 = 0x00ae_8010;

pub(crate) const POINTER_LIST_ADD_HEAD: u32 = 0x00a0_c9f0;

pub(crate) const TILE_IMAGE_ADD_TO_TES_TEXTURES: u32 = 0x00a1_fa20;

pub(crate) const BS_SHADER_MANAGER_GET_SHADER: u32 = 0x00b5_5560;

pub(crate) const RENDER_RED: u32 = 0x0109_5274;

pub(crate) const RENDER_GREEN: u32 = 0x0109_5270;

pub(crate) const RENDER_BLUE: u32 = 0x0109_526c;

pub(crate) const NI_AV_OBJECT_UPDATE: u32 = 0x00a5_9c60;

pub(crate) const POINTER_LIST_ADD_NODE_HEAD: u32 = 0x00a1_c270;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn first_arg(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a[0])
}

fn alloc_arg0(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.alloc(a[0]))
}

fn f64_arg(a: &[u32], i: usize) -> f64 {
    f64::from_bits(a[i] as u64 | (a[i + 1] as u64) << 32)
}

fn c_len(e: &Engine, s: u32) -> u32 {
    e.mem.cstr(s).len() as u32
}

fn strlen_double(e: &mut Engine, a: &[u32]) -> Ret {
    ret(c_len(e, a[0]))
}

fn memset_double(e: &mut Engine, a: &[u32]) -> Ret {
    for k in 0..a[2] {
        e.mem.set_u8(a[0] + k, a[1] as u8);
    }
    ret(a[0])
}

fn strcpy_double(e: &mut Engine, a: &[u32]) -> Ret {
    let s = e.mem.cstr(a[1]);
    e.mem.set_cstr(a[0], &s);
    ret(a[0])
}

fn strcpy_s_double(e: &mut Engine, a: &[u32]) -> Ret {
    let s = e.mem.cstr(a[2]);
    e.mem.set_cstr(a[0], &s);
    ret(0)
}

fn strncpy_s_double(e: &mut Engine, a: &[u32]) -> Ret {
    let mut s = e.mem.cstr(a[2]);
    s.truncate(a[3] as usize);
    e.mem.set_cstr(a[0], &s);
    ret(0)
}

fn memmove_double(e: &mut Engine, a: &[u32]) -> Ret {
    let bytes = e.mem.bytes(a[1], a[2]);
    e.mem.write(a[0], &bytes);
    ret(a[0])
}

fn memcpy_s_double(e: &mut Engine, a: &[u32]) -> Ret {
    let bytes = e.mem.bytes(a[2], a[3]);
    e.mem.write(a[0], &bytes);
    ret(0)
}

fn format(e: &Engine, fmt: u32, args: &[u32]) -> Vec<u8> {
    let f = e.mem.cstr(fmt);
    let mut out = Vec::new();
    let mut next = 0;
    let mut i = 0;
    while i < f.len() {
        if f[i] == b'%' && i + 1 < f.len() && f[i + 1] == b's' {
            out.extend(e.mem.cstr(args[next]));
            next += 1;
            i += 2;
        } else {
            out.push(f[i]);
            i += 1;
        }
    }
    out
}

fn sprintf_double(e: &mut Engine, a: &[u32]) -> Ret {
    let s = format(e, a[1], &a[2..]);
    e.mem.set_cstr(a[0], &s);
    ret(s.len() as u32)
}

fn format_s_double(e: &mut Engine, a: &[u32]) -> Ret {
    let s = format(e, a[2], &a[3..]);
    e.mem.set_cstr(a[0], &s);
    ret(s.len() as u32)
}

fn toupper_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret((a[0] as u8).to_ascii_uppercase() as u32)
}

fn stricmp_double(e: &mut Engine, a: &[u32]) -> Ret {
    let x = e.mem.cstr(a[0]).to_ascii_uppercase();
    let y = e.mem.cstr(a[1]).to_ascii_uppercase();
    ret((x != y) as u32)
}

fn parse_int(s: &[u8]) -> i32 {
    std::str::from_utf8(s)
        .ok()
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(0)
}

fn atol_double(e: &mut Engine, a: &[u32]) -> Ret {
    let s = e.mem.cstr(a[0]);
    ret(parse_int(&s) as u32)
}

fn sscanf_double(e: &mut Engine, a: &[u32]) -> Ret {
    let s = e.mem.cstr(a[0]);
    e.mem.set_i32(a[2], parse_int(&s));
    ret(1)
}

fn fmod_double(_: &mut Engine, a: &[u32]) -> Ret {
    Ret {
        st0: f64_arg(a, 0) % f64_arg(a, 2),
        ..Ret::default()
    }
}

fn ftol_double(_: &mut Engine, a: &[u32]) -> Ret {
    ret(u32::from_ne_bytes(
        engine_core::x87::fistp_chop(f64_arg(a, 0)).to_ne_bytes(),
    ))
}

fn realloc_double(e: &mut Engine, a: &[u32]) -> Ret {
    let block = e.mem.alloc(a[2]);
    if a[1] != 0 {
        let old = e.mem.block_size(a[1]).unwrap_or(0).min(a[2]);
        let bytes = e.mem.bytes(a[1], old);
        e.mem.write(block, &bytes);
        e.mem.free(a[1]);
    }
    ret(block)
}

fn string_set(e: &mut Engine, this: u32, text: u32, len: u32) {
    if text == 0 {
        e.mem.set_u32(this, 0);
        e.mem.set_u16(this + 4, 0);
        e.mem.set_u16(this + 6, 0);
        return;
    }
    let n = if len != 0 { len } else { c_len(e, text) };
    let bytes = e.mem.bytes(text, n);
    let p = e.mem.alloc(n + 1);
    e.mem.set_cstr(p, &bytes);
    e.mem.set_u32(this, p);
    e.mem.set_u16(this + 4, n as u16);
    e.mem.set_u16(this + 6, n as u16);
}

fn bs_set_double(e: &mut Engine, a: &[u32]) -> Ret {
    string_set(e, a[0], a[1], a[2]);
    ret(a[0])
}

fn bs_assign_double(e: &mut Engine, a: &[u32]) -> Ret {
    let text = e.mem.u32(a[1]);
    string_set(e, a[0], text, 0);
    ret(a[0])
}

fn bs_append_text(e: &mut Engine, this: u32, more: Vec<u8>) {
    let old = e.mem.u32(this);
    let mut s = if old != 0 { e.mem.cstr(old) } else { vec![] };
    s.extend(more);
    let p = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(p, &s);
    string_set(e, this, p, 0);
}

fn bs_append_double(e: &mut Engine, a: &[u32]) -> Ret {
    let more = e.mem.cstr(a[1]);
    bs_append_text(e, a[0], more);
    ret(a[0])
}

fn bs_append_string_double(e: &mut Engine, a: &[u32]) -> Ret {
    let p = e.mem.u32(a[1]);
    if p != 0 {
        let more = e.mem.cstr(p);
        bs_append_text(e, a[0], more);
    }
    ret(a[0])
}

fn bs_str_cmp_double(e: &mut Engine, a: &[u32]) -> Ret {
    let p = e.mem.u32(a[0]);
    let x = if p != 0 { e.mem.cstr(p) } else { vec![] };
    let y = e.mem.cstr(a[1]);
    ret((!x.eq_ignore_ascii_case(&y)) as u32)
}

fn link_tail(e: &mut Engine, list: u32, node: u32) {
    let tail = e.mem.u32(list + 4);
    e.mem.set_u32(node, 0);
    e.mem.set_u32(node + 4, tail);
    if tail != 0 {
        e.mem.set_u32(tail, node);
    } else {
        e.mem.set_u32(list, node);
    }
    e.mem.set_u32(list + 4, node);
    let n = e.mem.u32(list + 8) + 1;
    e.mem.set_u32(list + 8, n);
}

fn link_head(e: &mut Engine, list: u32, node: u32) {
    let head = e.mem.u32(list);
    e.mem.set_u32(node, head);
    e.mem.set_u32(node + 4, 0);
    if head != 0 {
        e.mem.set_u32(head + 4, node);
    } else {
        e.mem.set_u32(list + 4, node);
    }
    e.mem.set_u32(list, node);
    let n = e.mem.u32(list + 8) + 1;
    e.mem.set_u32(list + 8, n);
}

fn list_add_tail_double(e: &mut Engine, a: &[u32]) -> Ret {
    let node = e.mem.alloc(12);
    let item = e.mem.u32(a[1]);
    e.mem.set_u32(node + 8, item);
    link_tail(e, a[0], node);
    ret(node)
}

fn list_add_head_double(e: &mut Engine, a: &[u32]) -> Ret {
    let node = e.mem.alloc(12);
    let item = e.mem.u32(a[1]);
    e.mem.set_u32(node + 8, item);
    link_head(e, a[0], node);
    ret(node)
}

fn list_add_node_tail_double(e: &mut Engine, a: &[u32]) -> Ret {
    link_tail(e, a[0], a[1]);
    ret(0)
}

fn list_add_node_head_double(e: &mut Engine, a: &[u32]) -> Ret {
    link_head(e, a[0], a[1]);
    ret(0)
}

fn list_remove_head_double(e: &mut Engine, a: &[u32]) -> Ret {
    let list = a[0];
    let node = e.mem.u32(list);
    let next = e.mem.u32(node);
    e.mem.set_u32(list, next);
    if next != 0 {
        e.mem.set_u32(next + 4, 0);
    } else {
        e.mem.set_u32(list + 4, 0);
    }
    let n = e.mem.u32(list + 8) - 1;
    e.mem.set_u32(list + 8, n);
    let element = e.mem.u32(node + 8);
    e.mem.free(node);
    ret(element)
}

fn list_remove_tail_double(e: &mut Engine, a: &[u32]) -> Ret {
    let list = a[0];
    let node = e.mem.u32(list + 4);
    let previous = e.mem.u32(node + 4);
    e.mem.set_u32(list + 4, previous);
    if previous != 0 {
        e.mem.set_u32(previous, 0);
    } else {
        e.mem.set_u32(list, 0);
    }
    let n = e.mem.u32(list + 8) - 1;
    e.mem.set_u32(list + 8, n);
    let element = e.mem.u32(node + 8);
    e.mem.free(node);
    ret(element)
}

fn list_clear_double(e: &mut Engine, a: &[u32]) -> Ret {
    while e.mem.u32(a[0] + 8) != 0 {
        list_remove_head_double(e, a);
    }
    ret(0)
}

fn simple_list_add_tail_double(e: &mut Engine, a: &[u32]) -> Ret {
    let value = e.mem.u32(a[1]);
    if value != 0 {
        let mut node = a[0];
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
        if e.mem.u32(node) == 0 {
            e.mem.set_u32(node, value);
        } else {
            let n = e.mem.alloc(8);
            e.mem.set_u32(n, value);
            e.mem.set_u32(node + 4, n);
        }
    }
    ret(0)
}

fn text_data_constructor_double(e: &mut Engine, a: &[u32]) -> Ret {
    let this = a[0];
    for k in 0..0x28 {
        e.mem.set_u8(this + k, 0);
    }
    e.mem.set_u32(this + 8, a[1]);
    e.mem.set_u32(this + 0x0c, a[2]);
    e.mem.set_u32(this + 0x10, a[3]);
    e.mem.set_u32(this + 0x14, a[4]);
    e.mem.set_u8(this + 0x1c, a[5] as u8);
    ret(this)
}

fn scissor_constructor_double(e: &mut Engine, a: &[u32]) -> Ret {
    let shape = a[0];
    let data = e.mem.alloc(0x40);
    e.mem.set_u16(data + 8, a[1] as u16);
    e.mem.set_u32(data + 0x20, a[2]);
    e.mem.set_u32(data + 0x2c, a[5]);
    e.mem.set_u32(data + 0x30, a[9]);
    e.mem.set_u32(shape + 0xb8, data);
    ret(shape)
}

fn tri_list_double(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + 0x30))
}

fn map_page(e: &mut Engine, addr: u32) {
    if !e.mem.is_mapped(addr) {
        e.map(addr & !0xfff, 0x1000);
    }
}

fn set_f32_at(e: &mut Engine, addr: u32, v: f32) {
    map_page(e, addr);
    e.mem.set_f32(addr, v);
}

fn set_f64_at(e: &mut Engine, addr: u32, v: f64) {
    map_page(e, addr);
    e.mem.set_f64(addr, v);
}

fn set_u32_at(e: &mut Engine, addr: u32, v: u32) {
    map_page(e, addr);
    e.mem.set_u32(addr, v);
}

fn set_text_at(e: &mut Engine, addr: u32, s: &[u8]) {
    map_page(e, addr);
    e.mem.set_cstr(addr, s);
}

fn cstr(e: &mut Engine, s: &[u8]) -> u32 {
    let p = e.mem.alloc(s.len() as u32 + 1);
    e.mem.set_cstr(p, s);
    p
}

fn bs_string(e: &mut Engine, s: &[u8]) -> Ptr<BSStringT> {
    let p: Ptr<BSStringT> = e.new_object();
    let text = cstr(e, s);
    e.set(p, BSStringT::pString, text);
    e.set(p, BSStringT::sLen, s.len() as u16);
    e.set(p, BSStringT::sMaxLen, s.len() as u16);
    p
}

fn engine(e: &mut Engine) {
    let doubles: [(u32, AbiFn); 38] = [
        (STRLEN, strlen_double),
        (MEMSET, memset_double),
        (STRCPY, strcpy_double),
        (STRCPY_S, strcpy_s_double),
        (STRNCPY_S, strncpy_s_double),
        (MEMMOVE, memmove_double),
        (MEMCPY_S, memcpy_s_double),
        (SPRINTF, sprintf_double),
        (FORMAT_S, format_s_double),
        (TOUPPER, toupper_double),
        (STRICMP, stricmp_double),
        (ATOL, atol_double),
        (SSCANF, sscanf_double),
        (FMOD, fmod_double),
        (FTOL, ftol_double),
        (REALLOCATE, realloc_double),
        (NI_ALLOC, alloc_arg0),
        (NI_NEW, alloc_arg0),
        (BS_STRING_SET, bs_set_double),
        (BS_STRING_ASSIGN, bs_assign_double),
        (BS_STRING_ASSIGN_FROM, bs_assign_double),
        (BS_STRING_APPEND, bs_append_double),
        (BS_STRING_APPEND_STRING, bs_append_string_double),
        (BS_STRING_STR_CMP, bs_str_cmp_double),
        (POINTER_LIST_ADD_TAIL, list_add_tail_double),
        (POINTER_LIST_ADD_HEAD, list_add_head_double),
        (NI_TLIST_ADD_NODE_TAIL, list_add_node_tail_double),
        (POINTER_LIST_ADD_NODE_HEAD, list_add_node_head_double),
        (POINTER_LIST_REMOVE_HEAD, list_remove_head_double),
        (POINTER_LIST_REMOVE_TAIL, list_remove_tail_double),
        (POINTER_LIST_DESTRUCTOR, list_clear_double),
        (POINTER_LIST_REMOVE_ALL, list_clear_double),
        (SIMPLE_LIST_ADD_TAIL, simple_list_add_tail_double),
        (TEXT_DATA_CONSTRUCTOR, text_data_constructor_double),
        (TEXT_DATA_DESTRUCTOR, nothing),
        (INTERLOCKED_DECREMENT, nothing),
        (INTERLOCKED_INCREMENT, nothing),
        (PRINT_MESSAGE, nothing),
    ];
    for (addr, f) in doubles {
        e.register(addr, f);
    }
    e.map(0x011f_3000, 0x2000);
    set_f64_at(e, ZERO_DOUBLE, 0.0);
    set_f32_at(e, FLOAT_MAX, f32::MAX);
    set_f64_at(e, TWO_DOUBLE, 2.0);
    set_f32_at(e, TAB_WIDTH_FLOAT, 75.0);
    set_f64_at(e, TAB_WIDTH_DOUBLE, 75.0);
    set_text_at(e, SPACE_STRING, b" ");
    set_text_at(e, EMPTY_TEXT, b"");
    set_text_at(e, PERCENT_S, b"%s");
    set_u32_at(e, NI_FIXED_STRING_EMPTY, 0);
}

fn geometry(e: &mut Engine) {
    let doubles: [(u32, AbiFn); 14] = [
        (BS_SCISSOR_TRI_SHAPE_CONSTRUCTOR, scissor_constructor_double),
        (NI_TRI_SHAPE_DATA_GET_TRI_LIST, tri_list_double),
        (NI_FIXED_STRING_CREATE, |_, _| ret(0x0000_1234)),
        (NI_OBJECT_NET_SET_NAME, nothing),
        (NI_GEOMETRY_DATA_SET_CONSISTENCY, nothing),
        (TILE_SHADER_PROPERTY_CONSTRUCTOR, first_arg),
        (NI_AV_OBJECT_ATTACH_PROPERTY, nothing),
        (BS_SHADER_MANAGER_PREPARE_OBJECT, nothing),
        (TILE_SHADER_PROPERTY_SET_TILE_TEXTURE, nothing),
        (NI_AV_OBJECT_UPDATE_PROPERTIES, nothing),
        (INTERFACE_ATTACH_DEFAULT_ALPHA_PROPERTY, nothing),
        (NI_BOUND_COMPUTE_FROM_DATA, nothing),
        (NI_SOURCE_TEXTURE_CREATE, |_, _| ret(0x0000_5678)),
        (NI_AV_OBJECT_UPDATE, nothing),
    ];
    for (addr, f) in doubles {
        e.register(addr, f);
    }
    map_page(e, ICON_SHADER_COLOR);
}

fn set_letter(e: &mut Engine, data: u32, c: u8, metrics: [f32; 5]) {
    let l = data + 0x128 + u32::from(c) * 0x38;
    for (off, v) in [0x24u32, 0x28, 0x2c, 0x30, 0x34].iter().zip(metrics) {
        e.mem.set_f32(l + off, v);
    }
}

fn font(e: &mut Engine) -> Ptr<Font> {
    let font: Ptr<Font> = e.new_object();
    let data = e.mem.alloc(0x3928);
    e.mem.set_f32(data, 10.0);
    for c in 0x20..0x80u8 {
        set_letter(e, data, c, [10.0, 12.0, 0.0, 0.0, 2.0]);
    }
    e.set(font, Font::pFontData, data);
    e.set(font, Font::iFontNum, 1);
    let property = e.mem.alloc(0x30);
    let maps = e.mem.alloc(4);
    let map = e.mem.alloc(0x0c);
    e.mem.set_u32(map + 8, 0x9000);
    e.mem.set_u32(maps, map);
    e.mem.set_u32(property + 0x20, maps);
    e.mem.set_u32(font.addr() + 0x0c, property);
    font
}

fn manager(e: &mut Engine, font: Ptr<Font>) -> Ptr<FontManager> {
    let manager: Ptr<FontManager> = e.new_object();
    for i in 0..8 {
        e.mem.set_u32(manager.addr() + 4 * i, font.addr());
    }
    e.set_global(FONT_MANAGER_INSTANCE, manager.addr());
    manager
}

fn manager_constants(e: &mut Engine) {
    for (addr, s) in [
        (TAG_IMG, &b"IMG"[..]),
        (ATTR_SRC, b"SRC"),
        (ATTR_WIDTH, b"WIDTH"),
        (ATTR_HEIGHT, b"HEIGHT"),
        (TAG_DIV, b"DIV"),
        (ATTR_ALIGN, b"ALIGN"),
        (VALUE_LEFT, b"LEFT"),
        (VALUE_CENTER, b"CENTER"),
        (VALUE_RIGHT, b"RIGHT"),
        (TAG_FONT, b"FONT"),
        (ATTR_FACE, b"FACE"),
        (ATTR_COLOR, b"COLOR"),
        (TAG_BR, b"BR"),
        (TAG_P, b"P"),
        (TAG_HR, b"HR"),
        (TAG_END_FONT, b"/FONT"),
        (TRUE_TEXT, b"true"),
        (PERCENT_I, b"%i"),
    ] {
        set_text_at(e, addr, s);
    }
    for (addr, v) in [
        (DEFAULT_RED, 0.5f32),
        (DEFAULT_GREEN, 0.25),
        (DEFAULT_BLUE, 0.125),
        (RENDER_RED, 0.75),
        (RENDER_GREEN, 0.5),
        (RENDER_BLUE, 0.25),
    ] {
        set_f32_at(e, addr, v);
    }
    set_f64_at(e, COLOR_SCALE, 255.0);
    for i in 0..9 {
        set_u32_at(e, FONT_LINE_RISES + 4 * i, 9);
    }
}

fn text_setup(e: &mut Engine) -> (Ptr<Font>, Ptr<FontManager>) {
    engine(e);
    geometry(e);
    manager_constants(e);
    let f = font(e);
    let m = manager(e, f);
    (f, m)
}

fn fractional_metrics(e: &mut Engine, font: Ptr<Font>) {
    let data = e.get(font, Font::pFontData);
    e.mem.set_f32(data, 15.7);
    e.set(font, Font::iFontNum, 2);
    set_f32_at(e, 0x0101_e570, 3.0);
    for c in b"ABab -" {
        set_letter(e, data, *c, [10.7, 18.7, 0.1, 1.3, 2.3]);
    }
}

fn manager_info(e: &mut Engine) -> Ptr<ManagerTextData> {
    let info: Ptr<ManagerTextData> = e.new_object();
    e.set(info, ManagerTextData::iWidth, 1000);
    e.set(info, ManagerTextData::iHeight, 1000);
    e.set(info, ManagerTextData::iLines, 5);
    e.set(info, ManagerTextData::cLineSep, b'\n');
    info
}

fn quad_shape(e: &mut Engine, quads: u32) -> u32 {
    let shape = e.mem.alloc(0xd4);
    let vertices = e.mem.alloc(quads * 0x30);
    let uvs = e.mem.alloc(quads * 0x20);
    let triangles = e.mem.alloc(quads * 12);
    scissor_constructor_double(
        e,
        &[
            shape,
            quads * 4,
            vertices,
            0,
            0,
            uvs,
            1,
            0,
            quads * 2,
            triangles,
        ],
    );
    shape
}

fn char_data(e: &mut Engine, font: i32, c: u8) -> u32 {
    let data: Ptr<CharData> = e.new_object();
    e.call(
        0x00a1_b450,
        &args![data, font, c, 0u32, 0u32, 0u32, 0u32, 1u32],
    )
    .ptr::<CharData>();
    e.call(0x00a1_b7f0, &args![data, c]);
    data.addr()
}

fn find_replacement_double(e: &mut Engine, a: &[u32]) -> Ret {
    let name = e.mem.cstr(a[0]);
    if name == b"n" || name == b"&n;" {
        e.mem.set_cstr(a[1], b"Q");
        ret(1)
    } else {
        ret(0)
    }
}

fn icon_constants(e: &mut Engine) {
    for (addr, v) in [
        (ICON_FIRST, 60.0f32),
        (ICON_FACE_SECOND, -15.0),
        (ICON_FACE_FOURTH, -30.0),
        (ICON_SHOULDER_SECOND, -12.5),
        (ICON_SHOULDER_FOURTH, -25.0),
        (ICON_OTHER_SECOND, -10.0),
        (ICON_OTHER_FOURTH, -20.0),
    ] {
        set_f32_at(e, addr, v);
    }
    for (addr, v) in [
        (ICON_ADJUST_SECOND, 2.5f64),
        (ICON_ADJUST_THIRD_FONT_1, 3.0),
        (ICON_ADJUST_FOURTH, 5.0),
        (ICON_ADJUST_THIRD_FONT_7, 10.0),
    ] {
        set_f64_at(e, addr, v);
    }
}

fn font_file(e: &mut Engine, content: u32, size: u32) -> u32 {
    const READ: u32 = 0x7000_0008;
    const SIZE: u32 = 0x7000_0028;
    const DELETE: u32 = 0x7000_0000;
    let file = e.mem.alloc(0x30);
    let vtable = e.mem.alloc(0x30);
    e.mem.set_u32(vtable, DELETE);
    e.mem.set_u32(vtable + 0x28, SIZE);
    e.mem.set_u32(file, vtable);
    e.mem.set_u32(file + 8, READ);
    e.mem.set_u8(file + 0x2c, 1);
    e.register(DELETE, nothing);
    e.register_double(SIZE, move |_, _| ret(size));
    e.register_double(READ, move |e, a| {
        let bytes = e.mem.bytes(content, a[2]);
        e.mem.write(a[1], &bytes);
        ret(a[2])
    });
    file
}

fn out_node(e: &mut Engine) -> u32 {
    const ATTACH: u32 = 0x7000_00dc;
    let node = e.mem.alloc(8);
    let vtable = e.mem.alloc(0xe0);
    e.mem.set_u32(vtable + 0xdc, ATTACH);
    e.mem.set_u32(node, vtable);
    e.register(ATTACH, nothing);
    node
}

fn line_on_page(e: &mut Engine, width: i32) -> (Ptr<TextPage>, Ptr<TextLine>) {
    let page: Ptr<TextPage> = e.new_object();
    let line: Ptr<TextLine> = e.new_object();
    e.set(line, TextLine::iPageWidth, width);
    e.set(line, TextLine::pPage, page.addr());
    (page, line)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::archives::ARCHIVES)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::extra_data::EXTRA_DATA)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::geometry::GEOMETRY)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
        .family_with_doubles(&engine_typed::magic::MAGIC)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::shader::SHADER)
}
#[test]
fn get_line_offsets() {
    Diff::new(entry!(
        0x00a1_2370,
        text_layout::get_line_offsets(Ptr<Font>, u32, Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let font: Ptr<Font> = e.new_object();
        manager(e, font);

        e.mem.set_f32(DIMENSIONS_START, 40.0);
        let offset = e.mem.alloc(4);
        let text = cstr(e, b"abc");
        e.mem.set_f32(offset, 0.0);
        args![font, text, offset, 0u32, 0x12u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn make_string() {
    Diff::new(entry!(
        0x00a1_2460,
        text_layout::make_string(
            Ptr<Font>,
            f32,
            f32,
            f32,
            Ptr<BSStringT>,
            Ptr,
            u32,
            u32,
            u8,
            u8,
        ) -> u32
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (font, _) = text_setup(e);
        let raise = c.word(0);
        let text = if raise == 0 {
            bs_string(e, b"AB")
        } else {
            fractional_metrics(e, font);
            let data = e.get(font, Font::pFontData);
            e.mem.set_f32(data, 2.3);
            e.mem.set_f32(data + 0x850, 15.7);
            set_letter(e, data, b'A', [8.7, 12.1, 0.1, 1.3, 0.0]);
            e.register(NI_BOUND_COMPUTE_FROM_DATA, |e, a| {
                let expected = match engine_core::x87::control_word() {
                    0x007f | 0x087f => 0x4292_999a,
                    0x027f | 0x047f | 0x0c7f => 0x4292_9999,
                    word => panic!("unexpected control word {word:x}"),
                };
                assert_eq!(e.mem.u32(a[2] + 8), expected);
                ret(0)
            });
            bs_string(e, b"A\tB\nA")
        };
        let width = e.mem.alloc(4);
        let color = e.mem.alloc(16);
        args![font, 5.0f32, 100.1f32, 1.0f32, text, width, 0u32, color, raise, 1u8].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn create_text() {
    Diff::new(entry!(
        0x00a1_2880,
        text_layout::create_text(Ptr<Font>, Ptr, Ptr, Ptr, i32, i32, i32, u8, u32, Ptr, Ptr)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 2, 4])])
    .setup(|e, c| {
        let (font, _) = text_setup(e);
        let alignment = c.word(0);
        let source = if alignment == 0 {
            cstr(e, b"AB")
        } else {
            fractional_metrics(e, font);
            cstr(e, b"A\tB\nA")
        };
        let text = e.mem.alloc(4);
        e.mem.set_u32(text, source);
        let width = e.mem.alloc(4);
        let height = e.mem.alloc(4);
        let shape_out = e.mem.alloc(4);
        let icons_out = e.mem.alloc(4);
        let color = e.mem.alloc(16);
        args![font, text, width, height, 0i32, 0i32, alignment, b'\n', color, shape_out, icons_out]
            .to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn prep_text() {
    Diff::new(entry!(
        0x00a1_2fb0,
        text_layout::prep_text(Ptr<Font>, u32, Ptr<TextData>)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        let (font, _) = text_setup(e);
        e.register(FIND_TEXT_REPLACEMENT_STRING, find_replacement_double);
        e.register(TEST_CONSTANT_FOR_GAME_SETTINGS, |_, _| ret(0));
        let data: Ptr<TextData> = e.new_object();
        e.set(data, TextData::iWidth, 25);
        e.set(data, TextData::cLineSep, b'\n');
        let text = if c.word(0) == 0 {
            cstr(e, b"ab cd")
        } else {
            fractional_metrics(e, font);
            e.set(
                data,
                TextData::iLineEnd,
                i32::from_ne_bytes(c.word(0).to_ne_bytes()),
            );
            cstr(e, b"a\nb~ab ab")
        };
        args![font, text, data].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn measure_icon() {
    Diff::new(entry!(
        0x00a1_4170,
        text_layout::measure_icon(Ptr<Font>, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        icon_constants(e);
        let font: Ptr<Font> = e.new_object();
        e.set(font, Font::fFontHeight, 20.0);
        let out = e.mem.alloc(16);
        e.set(font, Font::iFontNum, 1);
        let name = cstr(e, b"a");
        args![font, out, name].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn add_char() {
    Diff::new(entry!(
        0x00a1_42d0,
        text_layout::add_char(Ptr<Font>, u32, u32, u32, Ptr, u32)
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        engine(e);
        geometry(e);
        let font: Ptr<Font> = e.new_object();
        let shape = quad_shape(e, 2);
        let l = e.mem.alloc(0x38);
        for k in 1..=8u32 {
            e.mem.set_f32(l + 4 * k, k as f32);
        }
        for (off, v) in [
            (0x24u32, 8.0f32),
            (0x28, 12.0),
            (0x2c, 1.0),
            (0x30, 2.0),
            (0x34, 3.0),
        ] {
            e.mem.set_f32(l + off, v);
        }
        let pen = e.mem.alloc(12);
        e.mem.set_f32(pen, 10.0);
        e.mem.set_f32(pen + 4, 5.0);
        e.mem.set_f32(pen + 8, 100.0);
        if c.word(0) != 0 {
            e.mem.set_f32(l + 0x24, 15.7);
            e.mem.set_f32(l + 0x28, 18.7);
            e.mem.set_f32(l + 0x2c, 0.0);
            e.mem.set_f32(l + 0x30, 3.0);
            e.mem.set_f32(pen, -18.7);
            e.mem.set_f32(pen + 8, 15.7);
        }
        args![font, l, 1u32, shape, pen, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn add_icon() {
    Diff::new(entry!(
        0x00a1_4650,
        text_layout::add_icon(Ptr<Font>, u32, u32, Ptr)
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        engine(e);
        geometry(e);
        let font: Ptr<Font> = e.new_object();
        let icons = e.mem.alloc(0x20);
        for (k, v) in [16.0f32, 2.0, 4.0, 3.0, 0.1, 0.2, 0.3, 0.4]
            .iter()
            .enumerate()
        {
            e.mem.set_f32(icons + 4 * k as u32, *v);
        }
        e.mem.set_u32(font.addr() + 0x48, icons);
        let shape = quad_shape(e, 1);
        let pen = e.mem.alloc(12);
        e.mem.set_f32(pen, 10.0);
        e.mem.set_f32(pen + 4, 5.0);
        e.mem.set_f32(pen + 8, 100.0);
        if c.word(0) != 0 {
            e.mem.set_f32(icons, 15.7);
            e.mem.set_f32(pen, -18.7);
        }
        args![font, 0u32, shape, pen].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn make_tri_shape() {
    Diff::new(entry!(
        0x00a1_4a20,
        text_layout::make_tri_shape(Ptr<Font>, u32, u32, u8) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        geometry(e);
        let font = font(e);
        let color = e.mem.alloc(16);
        for k in 0..4 {
            e.mem.set_u32(color + 4 * k, 0x100 + k);
        }
        args![font, 3u32, color, 1u8].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn make_icons_tri_shape() {
    Diff::new(entry!(
        0x00a1_4da0,
        text_layout::make_icons_tri_shape(Ptr<Font>) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        use std::cell::RefCell;
        use std::rc::Rc;
        engine(e);
        geometry(e);
        let names = Rc::new(RefCell::new(Vec::new()));
        let seen = names.clone();
        e.register_double(NI_FIXED_STRING_CREATE, move |e, a| {
            seen.borrow_mut().push(e.mem.cstr(a[0]));
            ret(0x1234)
        });
        set_text_at(e, INTERFACE_TEXT_ICONS_NAME, b"Interface: TextIcons");
        set_text_at(e, TEXTURES_PATH_FORMAT, b"Data\\Textures\\%s");
        for k in 0..4 {
            e.mem.set_u32(ICON_SHADER_COLOR + 4 * k, 0x200 + k);
        }
        let font = font(e);
        e.mem.set_u32(font.addr() + 0x4c, 2);
        let atlas = cstr(e, b"ui\\icons.dds");
        e.mem.set_u32(font.addr() + 0x3c, atlas);
        args![font].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn load() {
    Diff::new(entry!(0x00a1_5320, text_layout::load(Ptr<Font>)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let content = e.mem.alloc(0x3928);
            e.mem.set_f32(content, 10.0);
            let a = content + 0x128 + 0x41 * 0x38;
            e.mem.set_f32(a + 0x28, 20.0);
            e.mem.set_f32(a + 0x34, 15.0);
            e.mem.set_f32(content + 0x84c, 7.0);
            e.mem.set_f32(content + 0x858, 1.0);
            let file = font_file(e, content, 0x3928);
            e.register_double(FILE_FINDER_GET_FILE, move |_, _| ret(file));
            let font: Ptr<Font> = e.new_object();
            let name = cstr(e, b"a.fnt");
            e.set(font, Font::pFontFile, name);
            let tls = e.tls() + 0x2b4;
            e.mem.set_u32(tls, 3);
            args![font].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_5320, text_layout::load(Ptr<Font>)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            e.register(FILE_FINDER_GET_FILE, |_, _| ret(0));
            let font: Ptr<Font> = e.new_object();
            let name = cstr(e, b"a.fnt");
            e.set(font, Font::pFontFile, name);
            args![font].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn keep_line() {
    Diff::new(entry!(
        0x00a1_5ee0,
        text_layout::keep_line(u32, Ptr<BSStringT>, i32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let text = bs_string(e, b"one\ntwo\nthree");
        args![0u32, text, 2i32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn line_break_text() {
    Diff::new(entry!(
        0x00a1_60c0,
        text_layout::line_break_text(Ptr<Font>, Ptr<BSStringT>, Ptr, Ptr, u32, u8) -> i32
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        engine(e);
        let font = font(e);
        let text = if c.word(0) == 0 {
            bs_string(e, b"aa aa")
        } else {
            fractional_metrics(e, font);
            e.register(FTOL, |e, a| {
                let result = ftol_double(e, a);
                if f64_arg(a, 0) < 15.0 {
                    let expected = match engine_core::x87::control_word() {
                        0x007f | 0x087f => 12,
                        0x027f | 0x047f | 0x0c7f => 11,
                        word => panic!("unexpected control word {word:x}"),
                    };
                    assert_eq!(result.i32(), expected);
                }
                result
            });
            bs_string(e, b"aa a")
        };
        let width = e.mem.alloc(4);
        e.mem.set_i32(width, if c.word(0) == 0 { 25 } else { 35 });
        let lines = e.mem.alloc(4);
        args![font, text, width, lines, 0u32, b'\n'].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn manager_collect_to() {
    Diff::new(entry!(
        0x00a1_6ea0,
        text_layout::manager_collect_to(
            Ptr<FontManager>,
            Ptr<BSStringT>,
            u32,
            Ptr,
            u32,
            u32,
            Ptr,
            Ptr,
            u8,
        ) -> Ptr<BSStringT>
    ))
    .with(check)
    .setup(|e, _| {
        let (_, m) = text_setup(e);
        e.register(FIND_TEXT_REPLACEMENT_STRING, find_replacement_double);
        let buffers = e.mem.alloc(16);
        let pos = buffers;
        let kind = buffers + 4;
        let character = buffers + 8;
        let result: Ptr<BSStringT> = e.new_object();
        let text = cstr(e, b"ab<c");
        args![m, result, text, pos, 1u32, 0u32, kind, character, 1u8].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn manager_prep_hypertext() {
    Diff::new(entry!(
        0x00a1_7390,
        text_layout::manager_prep_hypertext(
            Ptr<FontManager>,
            Ptr<BSStringT>,
            Ptr<ManagerTextData>,
        ) -> Ptr<TextDoc>
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (font, m) = text_setup(e);
        let info = manager_info(e);
        let text = if c.word(0) == 0 {
            bs_string(e, b"<BR>ab")
        } else {
            let icon = e.mem.alloc(0x20);
            e.mem.set_f32(icon, 10.7);
            e.mem.set_f32(icon + 0x0c, 1.3);
            e.mem.set_u32(font.addr() + 0x48, icon);
            bs_string(e, b"<BR>a\x01b")
        };
        args![m, text, info].to_vec()
    })
    .goes_by_address(&[0x00ae_8bf0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a1_7390,
        text_layout::manager_prep_hypertext(
            Ptr<FontManager>,
            Ptr<BSStringT>,
            Ptr<ManagerTextData>,
        ) -> Ptr<TextDoc>
    ))
    .with(check)
    .setup(|e, _| {
        let (_, m) = text_setup(e);
        let info = manager_info(e);
        let text = bs_string(e, b"<FONT COLOR=\"FF0080\">a</FONT><IMG SRC=x WIDTH=7>b");
        args![m, text, info].to_vec()
    })
    .goes_by_address(&[0x00ae_8bf0])
    .run()
    .assert_same();
}
#[test]
fn manager_prep_text() {
    Diff::new(entry!(
        0x00a1_8a30,
        text_layout::manager_prep_text(Ptr<FontManager>, Ptr<BSStringT>, u32) -> Ptr<TextDoc>
    ))
    .with(check)
    .setup(|e, _| {
        let (_, m) = text_setup(e);
        let info = manager_info(e);
        let text = bs_string(e, b"a\nb");
        args![m, text, info.addr()].to_vec()
    })
    .goes_by_address(&[0x00ae_8bf0])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a1_8a30,
        text_layout::manager_prep_text(Ptr<FontManager>, Ptr<BSStringT>, u32) -> Ptr<TextDoc>
    ))
    .with(check)
    .setup(|e, _| {
        let (_, m) = text_setup(e);
        let info = manager_info(e);
        let text = bs_string(e, b"ab");
        args![m, text, info.addr()].to_vec()
    })
    .goes_by_address(&[0x00ae_8bf0])
    .run()
    .assert_same();
}
#[test]
fn manager_create_text() {
    Diff::new(entry!(
        0x00a1_8f00,
        text_layout::manager_create_text(Ptr<FontManager>, u32, u32, u32, u32) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        let (_, m) = text_setup(e);
        let info = manager_info(e);
        let out = out_node(e);
        let source = cstr(e, b"a");
        args![m, source, 1 | 1 << 16, info.addr(), out].to_vec()
    })
    .goes_by_address(&[0x00ae_8bf0, 0x00ae_8370])
    .run()
    .assert_same();
}
#[test]
fn manager_text_doc_render() {
    Diff::new(entry!(
        0x00a1_9060,
        text_layout::manager_text_doc_render(Ptr<TextDoc>, u32, u32)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (_, m) = text_setup(e);
        let info = manager_info(e);
        let text = bs_string(e, b"ab");
        let doc = e
            .call(0x00a1_8a30, &args![m, text, info.addr()])
            .ptr::<TextDoc>();
        if c.word(0) == 1 {
            e.mem.set_u32(doc.addr() + 8, 0);
        } else if c.word(0) == 2 {
            e.set(doc, TextDoc::iPageNum, 1);
        }
        e.register(0x00a1_8ff0, |_, _| {
            panic!("render walks the page list directly")
        });
        let out = out_node(e);
        args![doc, out, info.addr()].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn manager_text_doc_add_char() {
    Diff::new(entry!(
        0x00a1_9a10,
        text_layout::manager_text_doc_add_char(Ptr<TextDoc>, u32, u32, u8)
    ))
    .with(check)
    .setup(|e, _| {
        let (_, _) = text_setup(e);
        let doc: Ptr<TextDoc> = e.new_object();
        e.set(doc, TextDoc::iPageWidth, 100);
        e.set(doc, TextDoc::iPageHeight, 100);
        let a = char_data(e, 0, b'a');
        args![doc, a, 0u32, 0u8].to_vec()
    })
    .goes_by_address(&[0x00ae_8bf0])
    .run()
    .assert_same();
}
#[test]
fn manager_text_page_get_char_count_for_font() {
    Diff::new(entry!(
        0x00a1_9b00,
        text_layout::manager_text_page_get_char_count_for_font(Ptr<TextPage>, i32) -> i32
    ))
    .with(check)
    .setup(|e, _| {
        let (_, _) = text_setup(e);
        let page: Ptr<TextPage> = e.new_object();
        let line = e.mem.alloc(0x30);
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, line);
        list_add_tail_double(e, &[page.addr(), slot]);
        let image = char_data(e, 0, b'i');
        let file = cstr(e, b"x.dds");
        e.mem.set_u32(image + 0x1c, file);
        for data in [char_data(e, 0, b'a'), char_data(e, 1, b'b'), image] {
            e.mem.set_u32(slot, data);
            list_add_tail_double(e, &[line, slot]);
        }
        args![page, 0i32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn page_add_char() {
    Diff::new(entry!(
        0x00a1_9c00,
        text_layout::page_add_char(Ptr<TextPage>, u32, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        let (_, _) = text_setup(e);
        let doc: Ptr<TextDoc> = e.new_object();
        let page: Ptr<TextPage> = e.new_object();
        let a = char_data(e, 0, b'a');
        e.call(0x00a1_bc70, &args![page, doc, a, 100i32, 60i32]);
        let b = char_data(e, 0, b'b');
        args![page, b, 0u32].to_vec()
    })
    .goes_by_address(&[0x00ae_8bf0])
    .run()
    .assert_same();
}
#[test]
fn line_add_char() {
    Diff::new(entry!(
        0x00a1_9f70,
        text_layout::line_add_char(Ptr<TextLine>, u32, u8) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0x20, 0x63])])
    .setup(|e, c| {
        text_setup(e);
        let (width, prefix) = match c.word(0) {
            0 => (25, &b"ab"[..]),
            1 => (35, &b"a b"[..]),
            _ => (35, &b""[..]),
        };
        let (_, line) = line_on_page(e, width);
        for &letter in prefix {
            let data = char_data(e, 0, letter);
            e.call(0x00a1_9f70, &args![line, data, 0u32]);
        }
        vec![line.addr(), char_data(e, 0, c.word(1).to_le_bytes()[0]), 0]
    })
    .goes_by_address(&[0x00ae_8bf0])
    .run()
    .assert_same();
}
#[test]
fn manager_make_image() {
    Diff::new(entry!(
        0x00a1_a800,
        text_layout::manager_make_image(Ptr<FontManager>, u32, u32, f32, f32, f32, i32, i32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        use std::cell::RefCell;
        use std::rc::Rc;
        engine(e);
        geometry(e);
        e.register(INTERLOCKED_DECREMENT, |_, _| ret(1));
        e.register(BS_SHADER_MANAGER_GET_SHADER, |_, _| ret(0x4444));
        let texture = e.mem.alloc(8);
        let vtable = e.mem.alloc(0xa0);
        e.mem.set_u32(vtable + 0x94, 0x7000_0094);
        e.mem.set_u32(vtable + 0x98, 0x7000_0098);
        e.mem.set_u32(texture, vtable);
        let fractional = c.word(0) != 0;
        if fractional {
            e.register(0x7000_0094, |_, _| ret(100));
            e.register(BS_SCISSOR_TRI_SHAPE_CONSTRUCTOR, |e, a| {
                let expected = match engine_core::x87::control_word() {
                    0x007f | 0x047f | 0x0c7f => 0x3efc_9606,
                    0x027f => 0x3efc_9607,
                    0x087f => 0x3efc_9608,
                    word => panic!("unexpected control word {word:x}"),
                };
                assert_eq!(e.mem.u32(a[5] + 0x10), expected);
                assert_eq!(e.mem.u32(a[5] + 0x18), expected);
                scissor_constructor_double(e, a)
            });
        } else {
            e.register(0x7000_0094, |_, _| ret(64));
        }
        e.register(0x7000_0098, |_, _| ret(32));
        let paths = Rc::new(RefCell::new(Vec::new()));
        let seen = paths.clone();
        e.register_double(TILE_IMAGE_ADD_TO_TES_TEXTURES, move |e, a| {
            seen.borrow_mut().push(e.mem.cstr(a[0]));
            e.mem.set_f32(a[1], if fractional { 1.33333 } else { 2.0 });
            e.mem.set_u32(a[2], texture);
            ret(0)
        });
        let name = cstr(e, b"a/b.dds");
        let width = if fractional { 37i32 } else { 16 };
        args![0u32, name, 7 | 7 << 16, 1.0f32, 2.0f32, 3.0f32, width, 8i32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn add_text_icon() {
    Diff::new(entry!(
        0x00a1_aee0,
        text_layout::add_text_icon(Ptr<Font>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        icon_constants(e);
        e.register(TILE_GET_TEXTURE_ATLAS_INFO, |e, a| {
            for (k, v) in [0.1f32, 0.2, 0.3, 0.4].iter().enumerate() {
                e.mem.set_f32(a[3] + 4 * k as u32, *v);
            }
            ret(1)
        });
        e.register(BUTTON_ICONS_NEW_INDEX, |_, _| ret(1));
        e.register(BUTTON_ICONS_CONSTRUCT, nothing);
        let font: Ptr<Font> = e.new_object();
        e.set(font, Font::iFontNum, 2);
        e.set(font, Font::fFontHeight, 20.0);
        let buffer = e.mem.alloc(0x40);
        e.mem.set_u32(font.addr() + 0x48, buffer);
        let name = cstr(e, b"xbox_a.dds");
        args![font, name].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn manager_calculate_string_dimensions() {
    Diff::new(entry!(
        0x00a1_b020,
        text_layout::manager_calculate_string_dimensions(
            Ptr<FontManager>,
            Ptr,
            u32,
            i32,
            f32,
            i32,
        ) -> Ptr
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let (font, m) = text_setup(e);
        let result = e.mem.alloc(12);
        let source: &[u8] = match c.word(0) {
            0 => b"aaa a",
            1 => b"a\tb\na",
            2 => b"a~bb",
            3 => b"a ab",
            _ => b"aaaa",
        };
        if c.word(0) != 0 {
            fractional_metrics(e, font);
        }
        let number = e.get(font, Font::iFontNum);
        let text = cstr(e, source);
        args![m, result, text, number, 25.0f32, 0i32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn construct_char() {
    Diff::new(entry!(
        0x00a1_b450,
        text_layout::construct_char(
            Ptr<CharData>,
            i32,
            u8,
            u32,
            u32,
            u32,
            u32,
            i32,
        ) -> Ptr<CharData>
    ))
    .with(check)
    .setup(|e, _| {
        let (f, _) = text_setup(e);
        let data = e.get(f, Font::pFontData);
        set_letter(e, data, b'a', [10.0, 12.0, 1.0, 2.0, 2.0]);
        let c: Ptr<CharData> = e.new_object();
        args![c, -3i32, b'a', 1u32, 2u32, 3u32, 4u32, 5i32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn copy_char() {
    Diff::new(entry!(
        0x00a1_b660,
        text_layout::copy_char(Ptr<CharData>) -> Ptr<CharData>
    ))
    .with(check)
    .setup(|e, _| {
        let (_, _) = text_setup(e);
        let source: Ptr<CharData> = Ptr::new(char_data(e, 2, b'q'));
        let file = cstr(e, b"x.dds");
        e.mem.set_u32(source.addr() + 0x1c, file);
        e.set(source, CharData::iWidth, 31);
        e.set(source, CharData::iX, 7);
        e.set(source, CharData::iLeadingEdge, 4);
        args![source].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_char() {
    Diff::new(entry!(
        0x00a1_b7f0,
        text_layout::set_char(Ptr<CharData>, u8)
    ))
    .with(check)
    .setup(|e, _| {
        let (f, _) = text_setup(e);
        e.set(f, Font::fMaxDrop, -5.0);
        let data = e.get(f, Font::pFontData);
        set_letter(e, data, b'w', [8.0, 12.0, 1.0, 2.0, 2.0]);
        let c: Ptr<CharData> = e.new_object();
        e.set(c, CharData::iX, 9);
        args![c, b'w'].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn split_page() {
    Diff::new(entry!(
        0x00a1_be10,
        text_layout::split_page(
            Ptr<TextPage>,
            Ptr<TextDoc>,
            Ptr<TextLine>,
            i32,
            i32,
        ) -> Ptr<TextPage>
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let doc: Ptr<TextDoc> = e.new_object();
        let page: Ptr<TextPage> = e.new_object();
        let line: Ptr<TextLine> = e.new_object();
        e.set(line, TextLine::iRise, 9);
        e.set(line, TextLine::iDrop, 4);
        args![page, doc, line, 50i32, 60i32].to_vec()
    })
    .goes_by_address(&[0x00ae_8bf0])
    .run()
    .assert_same();
}
