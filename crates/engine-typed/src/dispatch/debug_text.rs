//! Debug text columns and the variadic adapters to VAPrintX and VAPrintLine.
use super::fields::line_address;
use crate::{native::to_float, save::history::with_va_list};
use engine_core::prelude::*;

const FONT_HEIGHT: u32 = 0x2280;
const NEVER: u32 = 0x0101_2054;

fn critical_section(e: &mut Engine, operation: u32) {
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_2fc0,
        crate::interface::interface_cpp::interface_is_debug_text_visible(e)
    ) {
        e.call(operation, &args![0x011f_33dcu32]);
    }
}

// Typed from 00a11820
pub fn lock_text(e: &mut Engine) {
    critical_section(e, 0x00fd_f05c);
}

// Typed from 00a11840
pub fn unlock_text(e: &mut Engine) {
    critical_section(e, 0x00fd_f100);
}

// Typed from 00a0e430
pub fn skip_lines(e: &mut Engine, this: Ptr, column: i32, count: i32) {
    let step = e.mem.i32(this.addr() + FONT_HEIGHT).wrapping_mul(count);
    let at = line_address(this, column);
    e.mem.set_i32(at, e.mem.i32(at).wrapping_add(step));
}

fn formatted(
    e: &mut Engine,
    this: Ptr,
    xy: [i32; 2],
    justify: i32,
    format: u32,
    list: u32,
    color: u32,
) -> u32 {
    let [x, y] = xy.map(|v| to_float(f64::from(v)));
    let buffer = e.mem.alloc(200);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_ddf1,
        crate::crt::stdio::vsnprintf(e, Ptr::new(buffer), 200u32, Ptr::new(format), list)
    );
    let never = e.mem.u32(NEVER);
    let result = e
        .call(
            0x00a0_f8b0,
            &args![this, buffer, x, y, justify, -1i32, never, 0u32, color],
        )
        .u32();
    e.mem.free(buffer);
    result
}

// Typed from 00a0e4f0
pub fn va_print_x(
    e: &mut Engine,
    this: Ptr,
    x: i32,
    column: i32,
    justify: i32,
    format: u32,
    list: u32,
    color: u32,
) -> u32 {
    let y = e.mem.i32(line_address(this, column));
    formatted(e, this, [x, y], justify, format, list, color)
}

// Typed from 00a0e5c0
pub fn va_print_line(
    e: &mut Engine,
    this: Ptr,
    column: i32,
    justify: i32,
    format: u32,
    list: u32,
    color: u32,
) -> u32 {
    let line = line_address(this, column);
    let x = e.mem.i32(line.wrapping_add(12));
    let y = e.mem.i32(line);
    let result = formatted(e, this, [x, y], justify, format, list, color);
    let next = e
        .mem
        .i32(line)
        .wrapping_add(e.mem.i32(this.addr() + FONT_HEIGHT));
    e.mem.set_i32(line, next);
    result
}

// Typed from 00a0e470
pub fn print_x(e: &mut Engine, w: &[u32]) -> Ret {
    with_va_list(e, &w[3..], |e, list| {
        e.vcall(w[0], 16, &args![w[1], 0u32, 1u32, w[2], list, 0u32])
            .u32()
            .into_ret()
    })
}

// Typed from 00a0e4b0
pub fn print_column_x(e: &mut Engine, w: &[u32]) -> Ret {
    with_va_list(e, &w[5..], |e, list| {
        e.vcall(w[0], 16, &args![w[1], w[2], w[3], w[4], list, 0u32])
            .u32()
            .into_ret()
    })
}

// Typed from 00a0e580
pub fn print_line(e: &mut Engine, w: &[u32]) -> Ret {
    with_va_list(e, &w[4..], |e, list| {
        e.vcall(w[0], 24, &args![w[1], w[2], w[3], list, 0u32])
            .u32()
            .into_ret()
    })
}

// Typed from 00a0e690
pub fn print_color_x(e: &mut Engine, w: &[u32]) -> Ret {
    with_va_list(e, &w[4..], |e, list| {
        e.vcall(w[0], 16, &args![w[1], 0u32, 1u32, w[3], list, w[2]])
            .u32()
            .into_ret()
    })
}

// Typed from 00a0e6d0
pub fn print_color_column_x(e: &mut Engine, w: &[u32]) -> Ret {
    with_va_list(e, &w[6..], |e, list| {
        e.vcall(w[0], 16, &args![w[1], w[3], w[4], w[5], list, w[2]])
            .u32()
            .into_ret()
    })
}

// Typed from 00a0e710
pub fn print_color_line(e: &mut Engine, w: &[u32]) -> Ret {
    with_va_list(e, &w[5..], |e, list| {
        e.vcall(w[0], 24, &args![w[2], w[3], w[4], list, w[1]])
            .u32()
            .into_ret()
    })
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a1_1820, lock_text()),
        entry!(0x00a1_1840, unlock_text()),
        entry!(0x00a0_e430, skip_lines(Ptr, i32, i32)),
        entry!(0x00a0_e4f0, va_print_x(Ptr, i32, i32, i32, u32, u32, u32) -> u32),
        entry!(0x00a0_e5c0, va_print_line(Ptr, i32, i32, u32, u32, u32) -> u32),
        (0x00a0_e470, print_x as AbiFn),
        (0x00a0_e4b0, print_column_x as AbiFn),
        (0x00a0_e580, print_line as AbiFn),
        (0x00a0_e690, print_color_x as AbiFn),
        (0x00a0_e6d0, print_color_column_x as AbiFn),
        (0x00a0_e710, print_color_line as AbiFn),
    ]
}
