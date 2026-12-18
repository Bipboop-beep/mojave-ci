//! `NiGetViewerString` overloads: measure the label, allocate a formatted buffer through the
//! Ni allocator (`00aa1070`) and format into it via `NiSprintf` (`00a305b0`).

use super::helpers::{ni_alloc, NI_SPRINTF};
use super::plane::widen;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, AbiFn, Engine};

/// Format strings in `.rdata` for each `NiGetViewerString` overload.
const FORMAT_HEADING: u32 = 0x0109_dca0;
const FORMAT_TRUE: u32 = 0x0109_dcb8;
const FORMAT_FALSE: u32 = 0x0109_dcac;
const FORMAT_CHAR: u32 = 0x0109_dcc4;
const FORMAT_UNSIGNED: u32 = 0x0109_dccc;
const FORMAT_SHORT: u32 = 0x0109_dcd4;
const FORMAT_UNSIGNED_SHORT: u32 = 0x0109_dce0;
const FORMAT_INT: u32 = 0x0103_ab04;
const FORMAT_FLOAT: u32 = 0x0109_dcec;
const FORMAT_POINTER: u32 = 0x0109_dcf4;
const FORMAT_TEXT: u32 = 0x0109_655c;
const FORMAT_NULL: u32 = 0x0109_dcfc;

/// Padding bytes added to `strlen(name)` for each overload's buffer allocation.
const PAD_HEADING: u32 = 9;
const PAD_BOOL: u32 = 9;
const PAD_CHAR: u32 = 5;
const PAD_U8: u32 = 7;
const PAD_I16: u32 = 10;
const PAD_U16: u32 = 9;
const PAD_I32: u32 = 15;
const PAD_U32: u32 = 14;
const PAD_F32: u32 = 20;
const PAD_PTR: u32 = 16;
const PAD_NULL: u32 = 8;
const PAD_TEXT: u32 = 4;

fn cstr_len(e: &Engine, text: Ptr) -> u32 {
    u32::try_from(e.mem.cstr(text.addr()).len()).unwrap_or(u32::MAX)
}

fn format_allocated(e: &mut Engine, size: u32, format: u32, values: &[u32]) -> Ptr {
    let text = ni_alloc(e, size);
    let mut words = Vec::with_capacity(3 + values.len());
    words.push(text);
    words.push(size);
    words.push(format);
    words.extend_from_slice(values);
    e.call(NI_SPRINTF, &words);
    Ptr::new(text)
}

// Typed from 00a7d330
pub fn class_name(e: &mut Engine, name: Ptr) -> Ptr {
    let size = cstr_len(e, name).wrapping_add(PAD_HEADING);
    format_allocated(e, size, FORMAT_HEADING, &args![name])
}

// Typed from 00a7d370
pub fn bool_value(e: &mut Engine, name: Ptr, value: bool) -> Ptr {
    let size = cstr_len(e, name).wrapping_add(PAD_BOOL);
    let format = if value { FORMAT_TRUE } else { FORMAT_FALSE };
    format_allocated(e, size, format, &args![name])
}

// Typed from 00a7d3d0
pub fn char_value(e: &mut Engine, name: Ptr, value: i8) -> Ptr {
    let size = cstr_len(e, name).wrapping_add(PAD_CHAR);
    format_allocated(e, size, FORMAT_CHAR, &args![name, i32::from(value)])
}

// Typed from 00a7d410
pub fn u8_value(e: &mut Engine, name: Ptr, value: u8) -> Ptr {
    let size = cstr_len(e, name).wrapping_add(PAD_U8);
    format_allocated(e, size, FORMAT_UNSIGNED, &args![name, u32::from(value)])
}

// Typed from 00a7d450
pub fn i16_value(e: &mut Engine, name: Ptr, value: i16) -> Ptr {
    let size = cstr_len(e, name).wrapping_add(PAD_I16);
    format_allocated(e, size, FORMAT_SHORT, &args![name, i32::from(value)])
}

// Typed from 00a7d490
pub fn u16_value(e: &mut Engine, name: Ptr, value: u16) -> Ptr {
    let size = cstr_len(e, name).wrapping_add(PAD_U16);
    format_allocated(
        e,
        size,
        FORMAT_UNSIGNED_SHORT,
        &args![name, u32::from(value)],
    )
}

// Typed from 00a7d4d0
pub fn i32_value(e: &mut Engine, name: Ptr, value: i32) -> Ptr {
    let size = cstr_len(e, name).wrapping_add(PAD_I32);
    format_allocated(e, size, FORMAT_INT, &args![name, value])
}

// Typed from 00a7d510
pub fn u32_value(e: &mut Engine, name: Ptr, value: u32) -> Ptr {
    let size = cstr_len(e, name).wrapping_add(PAD_U32);
    format_allocated(e, size, FORMAT_UNSIGNED, &args![name, value])
}

// Typed from 00a7d550
pub fn f32_value(e: &mut Engine, name: Ptr, value: f32) -> Ptr {
    let size = cstr_len(e, name).wrapping_add(PAD_F32);
    // Widens through x87 (`FLD dword` / `FSTP qword`), quieting signalling NaNs.
    let widened = widen(value.to_bits());
    format_allocated(e, size, FORMAT_FLOAT, &args![name, widened])
}

// Typed from 00a7d5a0
pub fn ptr_value(e: &mut Engine, name: Ptr, value: u32) -> Ptr {
    let size = cstr_len(e, name).wrapping_add(PAD_PTR);
    format_allocated(e, size, FORMAT_POINTER, &args![name, value])
}

// Typed from 00a7d5e0
pub fn str_value(e: &mut Engine, name: Ptr, value: Ptr) -> Ptr {
    if value.is_null() {
        let size = cstr_len(e, name).wrapping_add(PAD_NULL);
        return format_allocated(e, size, FORMAT_NULL, &args![name]);
    }
    let value_len = cstr_len(e, value);
    let size = cstr_len(e, name)
        .wrapping_add(value_len)
        .wrapping_add(PAD_TEXT);
    format_allocated(e, size, FORMAT_TEXT, &args![name, value])
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a7_d330, class_name(Ptr) -> Ptr),
        entry!(0x00a7_d370, bool_value(Ptr, bool) -> Ptr),
        entry!(0x00a7_d3d0, char_value(Ptr, i8) -> Ptr),
        entry!(0x00a7_d410, u8_value(Ptr, u8) -> Ptr),
        entry!(0x00a7_d450, i16_value(Ptr, i16) -> Ptr),
        entry!(0x00a7_d490, u16_value(Ptr, u16) -> Ptr),
        entry!(0x00a7_d4d0, i32_value(Ptr, i32) -> Ptr),
        entry!(0x00a7_d510, u32_value(Ptr, u32) -> Ptr),
        entry!(0x00a7_d550, f32_value(Ptr, f32) -> Ptr),
        entry!(0x00a7_d5a0, ptr_value(Ptr, u32) -> Ptr),
        entry!(0x00a7_d5e0, str_value(Ptr, Ptr) -> Ptr),
    ]
}
