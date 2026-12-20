//! Debug text columns and the variadic adapters to VAPrintX and VAPrintLine.
use super::{
    fields::line_address,
    menu_arrays,
    templates::{self, clear_text},
    tile::{allocate, deallocate},
    FAMILY,
};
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
    let result = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_f8b0,
        crate::dispatch::debug_queue::print(
            e,
            crate::word_as(this),
            crate::word_as(buffer),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(justify),
            crate::word_as(-1i32),
            crate::word_as(never),
            crate::word_as(0u32),
            crate::word_as(color)
        )
    );
    e.mem.free(buffer);
    result
}

// Typed from 00a0e4f0
#[allow(clippy::too_many_arguments)]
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
    let die = engine_core::x87::x87_quiet(die);
    node != 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_0c00,
            crate::dispatch::debug_queue::update_floating(
                e,
                crate::word_as(node),
                crate::word_as(text),
                crate::word_as(height),
                crate::word_as(die)
            )
        )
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
    for offset in [28, 32, 36, 40] {
        e.mem.set_u32(base + offset, 0);
    }
    reset_entry(e, base);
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

const INSTANCE: u32 = 0x011f_33a8;
const VTABLE: u32 = 0x0109_4efc;
const COUNT: u32 = 200;
const STRIDE: u32 = 44;
const FLOATING: u32 = 0x2264;
const PRINTS: u32 = 0x2270;

fn drop_node(e: &mut Engine, entry: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, Ptr::new(entry + 12), Ptr::NULL)
    );
}

fn reset_entry(e: &mut Engine, entry: u32) {
    for offset in [0, 4, 8] {
        e.mem.set_u32(entry + offset, 0);
    }
    drop_node(e, entry);
    clear_label(e, entry);
}

fn clear_label(e: &mut Engine, entry: u32) {
    clear_text(e, entry + 16);
    e.mem.set_u32(entry + 24, e.mem.u32(NEVER));
}

// Typed from 00a0d9e0
pub fn instance(e: &mut Engine, create: u8) -> Ptr {
    if e.mem.u32(INSTANCE) == 0 && create != 0 {
        let text = crate::scene::helpers::in_context(e, 13, |e| {
            let block = allocate(e, 0x229c);
            if block == 0 {
                Ptr::NULL
            } else {
                typed_call!(FAMILY, 0x00a0_db40, construct(e, Ptr::new(block)))
            }
        });
        e.mem.set_u32(INSTANCE, text.addr());
    }
    Ptr::new(e.mem.u32(INSTANCE))
}

// Typed from 00a0dae0
pub fn shutdown(e: &mut Engine) {
    let text = e.mem.u32(INSTANCE);
    if text != 0 {
        typed_call!(FAMILY, 0x00a0_dcc0, destroy(e, Ptr::new(text)));
        deallocate(e, text);
        e.mem.set_u32(INSTANCE, 0);
    }
}

// Typed from 00a0db40
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0x0109_4f30);
    e.mem.set_u32(base, VTABLE);
    e.call(
        0x00ec_782f,
        &args![base + 4, STRIDE, COUNT, 0x00a1_1880u32, 0x00a1_19d0u32],
    );
    templates::reset_list(e, base + FLOATING);
    typed_call!(
        FAMILY,
        0x00a1_1cd0,
        menu_arrays::init_prints(e, Ptr::new(base + PRINTS))
    );
    for i in 0..COUNT {
        reset_entry(e, base + 4 + i * STRIDE);
    }
    e.mem.set_u32(base + FONT_HEIGHT, 0);
    for column in [0x2284, 0x2290] {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, base + column, 0u32, 12u32)
        );
    }
    this
}

// Typed from 00a0dcc0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    typed_call!(FAMILY, 0x00a0_de80, clear_entries(e, this));
    let list = Ptr::new(base + FLOATING);
    let mut current = e.mem.u32(list.addr());
    typed_call!(FAMILY, 0x00a1_1820, lock_text(e));
    while current != 0 {
        let slot = current + 8;
        current = e.mem.u32(current);
        let entry = e.mem.u32(slot);
        let node = e.mem.u32(entry + 12);
        if e.mem.u32(node + 4) > 2 {
            let parent = e.mem.u32(node + 24);
            e.vcall(parent, 0xe8, &args![node]);
            drop_node(e, entry);
        }
        let removed = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), entry);
            typed_call!(
                FAMILY,
                0x00a1_1c40,
                templates::remove_text_item(e, list, slot)
            )
        });
        if removed != 0 {
            typed_call!(
                FAMILY,
                0x00a1_19d0,
                destroy_debug_entry(e, Ptr::new(removed))
            );
            deallocate(e, removed);
        }
    }
    typed_call!(FAMILY, 0x00a1_1840, unlock_text(e));
    typed_call!(
        FAMILY,
        0x00a1_1d00,
        menu_arrays::destroy_prints(e, Ptr::new(base + PRINTS))
    );
    typed_call!(FAMILY, 0x00a1_c2d0, templates::clear_text_nodes(e, list));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            Ptr::new(base + 4),
            STRIDE,
            200i32,
            0x00a1_19d0u32
        )
    );
}

// Typed from 00a0de80
pub fn clear_entries(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00a1_1820, lock_text(e));
    for i in 0..COUNT {
        let entry = this.addr() + 4 + i * STRIDE;
        if e.mem.u32(entry + 12) != 0 {
            let root = typed_call!(
                crate::interface::FAMILY,
                0x0070_6d10,
                crate::interface::interface_cpp_p2::interface_get_debug_text_root(e)
            );
            let node = e.mem.u32(entry + 12);
            e.vcall(root, 0xe8, &args![node]);
            drop_node(e, entry);
            for offset in [8, 0, 4] {
                e.mem.set_u32(entry + offset, 0);
            }
            clear_label(e, entry);
        }
    }
    typed_call!(FAMILY, 0x00a1_1840, unlock_text(e));
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a0_d9e0, instance(u8) -> Ptr),
        entry!(0x00a0_dae0, shutdown()),
        entry!(0x00a0_db40, construct(Ptr) -> Ptr),
        entry!(0x00a0_dcc0, destroy(Ptr)),
        entry!(0x00a0_de80, clear_entries(Ptr)),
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
