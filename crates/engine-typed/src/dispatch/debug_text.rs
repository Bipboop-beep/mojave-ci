//! Debug text columns and the variadic adapters to VAPrintX and VAPrintLine.
use super::{fields::line_address, templates::clear_text};
use crate::animation::frustum_fov::is_kind_of;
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

const NODE: u32 = 0x011f_4428;
const TEXT_EXTRA: u32 = 0x011f_33d4;

fn owning_node(e: &mut Engine, object: Ptr) -> u32 {
    let object = object.addr();
    if object == 0 || is_kind_of(e, object, NODE) {
        return object;
    }
    let parent = e.mem.u32(object + 0x18);
    if is_kind_of(e, parent, NODE) {
        parent
    } else {
        0
    }
}

// Typed from 00a11470
pub fn attach_text(e: &mut Engine, object: Ptr, text: u32, height: i32, die: f32) -> bool {
    let node = owning_node(e, object);
    node != 0 && e.call(0x00a1_0c00, &args![node, text, height, die]).bool()
}

// Typed from 00a11560
pub fn detach_text(e: &mut Engine, object: Ptr, height: i32) {
    let node = owning_node(e, object);
    if node != 0 {
        typed_call!(
            super::FAMILY,
            0x00a1_1640,
            remove_billboards(e, Ptr::new(node), height)
        );
    }
}

fn visit_text(e: &mut Engine, node: u32, mut visit: impl FnMut(&mut Engine, u32) -> bool) -> Ptr {
    let count = e.mem.u16(node + 0x14);
    for index in 0..u32::from(count) {
        let items = e.mem.u32(node + 0x10);
        let extra = e.mem.u32(items + 4 * index);
        if is_kind_of(e, extra, TEXT_EXTRA) && visit(e, extra) {
            return Ptr::new(extra);
        }
    }
    Ptr::NULL
}

// Typed from 00a11640
pub fn remove_billboards(e: &mut Engine, node: Ptr, height: i32) {
    visit_text(e, node.addr(), |e, extra| {
        if height >= 0 && height != e.mem.i32(extra + 0x18) {
            return false;
        }
        let billboard = e.mem.u32(extra + 12);
        e.vcall(node.addr(), 0xe8, &args![billboard]);
        height >= 0
    });
}

// Typed from 00a11740
pub fn text_at_height(e: &mut Engine, node: Ptr, _unused: u32, height: i32, center: Ptr) -> Ptr {
    if node.is_null() {
        return Ptr::NULL;
    }
    visit_text(e, node.addr(), |e, extra| {
        e.mem.set_u32(center.addr(), e.mem.u32(extra + 0x1c));
        height == e.mem.i32(extra + 0x18)
    })
}

fn init_label(e: &mut Engine, base: u32) {
    e.mem.set_u32(base + 16, 0);
    e.mem.set_u16(base + 20, 0);
    e.mem.set_u16(base + 22, 0);
}

// Typed from 00a11880
pub fn init_debug_entry(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 12, 0);
    init_label(e, base);
    for offset in [28, 32, 36, 40, 0, 4, 8] {
        e.mem.set_u32(base + offset, 0);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, Ptr::new(base + 12), Ptr::NULL)
    );
    clear_text(e, base + 16);
    e.mem.set_u32(base + 24, e.mem.u32(NEVER));
    this
}

// Typed from 00a119d0
pub fn destroy_debug_entry(e: &mut Engine, this: Ptr) {
    let string = this.addr() + 16;
    clear_text(e, string);
    clear_text(e, string);
    let node = e.mem.u32(this.addr() + 12);
    crate::nimain::helpers::release_ref(e, node);
}

// Typed from 00a11a80
pub fn init_text_extra(
    e: &mut Engine,
    this: Ptr,
    billboard: Ptr,
    text: u32,
    height: i32,
    center: i32,
) -> Ptr {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2e0,
        crate::nimain::extra_data::construct(e, this)
    );
    let base = this.addr();
    e.mem.set_u32(base, 0x0109_4fb4);
    init_label(e, base);
    e.mem.set_u32(base + 12, billboard.addr());
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            Ptr::new(base + 16),
            Ptr::new(text),
            0u32
        )
    );
    e.mem.set_i32(base + 24, height);
    e.mem.set_i32(base + 28, center);
    this
}

// Typed from 00a11b80
pub fn delete_text_extra(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    clear_text(e, this.addr() + 16);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b300,
        crate::nimain::extra_data::destruct(e, this)
    );
    crate::shader::program_factory::free_sized_if_deleting(e, this, flags, 32)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a1_1470, attach_text(Ptr, u32, i32, f32) -> bool),
        entry!(0x00a1_1560, detach_text(Ptr, i32)),
        entry!(0x00a1_1640, remove_billboards(Ptr, i32)),
        entry!(0x00a1_1740, text_at_height(Ptr, u32, i32, Ptr) -> Ptr),
        entry!(0x00a1_1880, init_debug_entry(Ptr) -> Ptr),
        entry!(0x00a1_19d0, destroy_debug_entry(Ptr)),
        entry!(0x00a1_1a80, init_text_extra(Ptr, Ptr, u32, i32, i32) -> Ptr),
        entry!(0x00a1_1b80, delete_text_extra(Ptr, u32) -> Ptr),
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
