//! NiShadeProperty and BSShaderProperty share the shade flags. Cloning also
//! copies the float fields through x87 and invalidates the cached pass state.
use super::{
    bs_shader::release_reference,
    program_factory::free_sized_if_deleting,
    sky_property::{stream_read_word, stream_write},
    unlit::set_flag,
    FAMILY,
};
use crate::{
    dispatch,
    nimain::{
        self,
        helpers::{add_ref, ni_new},
        object_net,
    },
};
use engine_core::{prelude::*, x87::x87_quiet_bits};

fn copy_fields(e: &mut Engine, src: u32, dest: u32) {
    for offset in [0x20, 0x24] {
        e.mem.set_u32(dest + offset, e.mem.u32(src + offset));
    }
    e.mem
        .set_u32(dest + 0x28, x87_quiet_bits(e.mem.u32(src + 0x28)));
    let fade = x87_quiet_bits(e.mem.u32(src + 0x2c));
    e.mem.set_u32(dest + 0x38, 0);
    e.mem.set_u32(dest + 0x2c, fade);
    e.mem.set_u32(dest + 0x58, e.mem.u32(src + 0x58));
    e.mem
        .set_u32(dest + 0x5c, x87_quiet_bits(e.mem.u32(src + 0x5c)));
}

fn copy(e: &mut Engine, this: Ptr, dest: u32, process: u32) {
    typed_call!(FAMILY, 0x00a8_1430, copy_shade(e, this, dest, process));
    copy_fields(e, this.addr(), dest);
}
fn new_property(e: &mut Engine) -> u32 {
    let block = ni_new(e, 0x60);
    if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x00ba_8e50, construct(e, Ptr::new(block))).addr()
    }
}
pub(super) fn read(e: &mut Engine, stream: u32, dest: u32) {
    e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 4);
        stream_read_word(e, stream, dest, count.addr());
    });
}

// Typed from 00a81430
pub fn copy_shade(e: &mut Engine, this: Ptr, dest: u32, process: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a5_d7a0,
        dispatch::forward::forward_29(e, this, Ptr::new(dest), Ptr::new(process))
    );
    e.mem.set_u16(dest + 0x18, e.mem.u16(this.addr() + 0x18));
}

// Typed from 00a81460
pub fn delete_shade(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        nimain::FAMILY,
        0x00a5_c240,
        object_net::destruct(e, this.cast())
    );
    free_sized_if_deleting(e, this, flags, 0x20)
}

// Typed from 00ba8b10
pub fn copy_members(e: &mut Engine, this: Ptr, dest: u32, process: u32) {
    copy(e, this, dest, process);
}

// Typed from 00ba8b60
pub fn set_player_mode(e: &mut Engine, value: u32) {
    e.mem.set_u8(0x0120_045c, super::low8(value));
}

// Typed from 00ba8b70
pub fn toggle_console(e: &mut Engine) -> u8 {
    let next = u8::from(e.mem.u8(0x0120_045d) == 0);
    e.mem.set_u8(0x0120_045d, next);
    next
}

// Typed from 00ba8be0
pub fn post_link(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        nimain::FAMILY,
        0x00a5_c6a0,
        object_net::post_link_object(e, this.cast(), Ptr::new(stream))
    );
    if e.mem.u32(this.addr() + 0x20) & 0x0400_0000 != 0 {
        e.mem.set_f32(this.addr() + 0x5c, 1.0);
    }
}

// Typed from 00ba8d00
pub fn motion_blur(e: &mut Engine, this: Ptr, on: u8) {
    let base = this.addr();
    if on != 0 {
        set_flag(e, base, 0x20, 0x10);
    } else {
        if e.mem.u32(base + 0x20) & 0x10 != 0 {
            e.mem.set_u32(base + 0x38, 0);
        }
        e.mem.set_u32(base + 0x20, e.mem.u32(base + 0x20) & !0x10);
    }
}

// Typed from 00ba8e50
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        nimain::FAMILY,
        0x00a5_c200,
        object_net::construct(e, this.cast())
    );
    let base = this.addr();
    e.mem.set_u16(base + 0x18, 1);
    e.mem.set_u32(base + 0x1c, u32::MAX);
    e.mem.set_u32(base, 0x010b_8488);
    e.mem.set_u32(base + 0x20, 0);
    e.mem.set_u32(base + 0x24, 0);
    e.mem.set_f32(base + 0x28, 1.0);
    e.mem.set_f32(base + 0x2c, 1.0);
    e.mem.set_u32(base + 0x38, 0);
    e.mem.set_f32(base + 0x30, 1.0);
    // The constructor leaves the silhouette list at +0x54 alone.
    for offset in [0x3c, 0x40, 0x5c, 0x48, 0x4c, 0x34, 0x44, 0x50, 0x58] {
        e.mem.set_u32(base + offset, 0);
    }
    this
}

// Typed from 00ba8f60
pub fn copy_to(e: &mut Engine, this: Ptr, dest: u32) {
    copy_fields(e, this.addr(), dest);
    let slot = this.addr() + 12;
    let controller = e.mem.u32(slot);
    if controller == 0 {
        return;
    }
    let old = e.mem.u32(dest + 12);
    if controller != old {
        if old != 0 {
            release_reference(e, old);
        }
        let new = e.mem.u32(slot);
        e.mem.set_u32(dest + 12, new);
        if new != 0 {
            add_ref(e, new);
        }
    }
    let controller = e.mem.u32(dest + 12);
    e.vcall(controller, 0x98, &args![dest]);
}

// Typed from 00ba8ff0
pub fn create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let dest = new_property(e);
    copy(e, this, dest, process);
    dest
}

// Typed from 00ba9250
pub fn create(e: &mut Engine) -> u32 {
    new_property(e)
}

// Typed from 00ba92c0
pub fn load(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        nimain::FAMILY,
        0x00a9_5190,
        nimain::dither_property::load_binary(e, this, Ptr::new(stream))
    );
    let base = this.addr();
    for offset in [0x58, 0x20, 0x24] {
        read(e, stream, base + offset);
    }
    if e.mem.u32(base + 0x24) & 0x2000 != 0 {
        set_flag(e, base, 0x24, 0x8000);
    }
    read(e, stream, base + 0x30);
}

// Typed from 00ba9380
pub fn save(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        nimain::FAMILY,
        0x00a8_15c0,
        nimain::culling_property::save_binary(e, this, Ptr::new(stream))
    );
    for offset in [0x58, 0x20, 0x24, 0x30] {
        stream_write(e, stream, this.addr() + offset, 4);
    }
}

// Typed from 00ba9420
pub fn capture_transforms(e: &mut Engine, this: Ptr) {
    if e.mem.u8(0x0120_045c) != 0 || e.mem.u8(0x0120_045d) != 0 {
        return;
    }
    let source = e.mem.u32(0x011f_9508);
    for i in 0..32 {
        let word = e.mem.u32(source.wrapping_add(0x980 + 4 * i));
        e.mem.set_u32(0x0120_0470 + 4 * i, word);
    }
    e.mem.set_u8(0x0120_045e, 1);
    e.mem.set_u8(0x011a_dcdc, 0);
    for i in 0..3 {
        let value = e.mem.u32(this.addr() + 0x68 + 12 * i);
        e.mem.set_u32(0x0120_04f0 + 4 * i, x87_quiet_bits(value));
    }
}

// The child count is a snapshot. A visitor may replace the backing array.
fn visit(
    e: &mut Engine,
    object: u32,
    kind: u32,
    visit_property: impl FnOnce(&mut Engine, Ptr),
    mut recurse: impl FnMut(&mut Engine, u32),
) {
    if object == 0 {
        return;
    }
    if e.vcall(object, kind, &args![]).u32() != 0 {
        let property = typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(e, object, 3i32)
        );
        if property != 0 {
            visit_property(e, Ptr::new(property));
        }
        return;
    }
    let node = e.vcall(object, 0xc, &args![]).u32();
    if node == 0 {
        return;
    }
    let count = u32::from(e.mem.u16(node + 0xa6));
    for index in 0..count {
        let buffer = e.mem.u32(node + 0xa0);
        let child = e.mem.u32(buffer.wrapping_add(4 * index));
        if child != 0 {
            recurse(e, child);
        }
    }
}

// Typed from 00ba90a0
pub fn toggle_motion(e: &mut Engine, object: u32) {
    visit(
        e,
        object,
        0x1c,
        |e, property| {
            let next = u8::from(e.mem.u8(property.addr() + 0x20) & 0x10 == 0);
            typed_call!(FAMILY, 0x00ba_8d00, motion_blur(e, property, next));
        },
        |e, child| typed_call!(FAMILY, 0x00ba_90a0, toggle_motion(e, child)),
    );
}

// Typed from 00ba9120
pub fn set_motion(e: &mut Engine, object: u32, value: u32) {
    visit(
        e,
        object,
        0x1c,
        |e, property| {
            typed_call!(
                FAMILY,
                0x00ba_8d00,
                motion_blur(e, property, super::low8(value))
            )
        },
        |e, child| typed_call!(FAMILY, 0x00ba_9120, set_motion(e, child, value)),
    );
}

// Typed from 00ba91a0
pub fn set_tree_flag(e: &mut Engine, object: u32, flag: u32, value: u32) {
    visit(
        e,
        object,
        0x18,
        |e, property| {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_1130,
                crate::cell_refs::model_requests::bs_shader_property_set_flag(
                    e, property, flag, crate::word_as(value)
                ); words property, flag, value
            );
        },
        |e, child| typed_call!(FAMILY, 0x00ba_91a0, set_tree_flag(e, child, flag, value)),
    );
}
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ba_90a0, toggle_motion(u32)),
        entry!(0x00ba_9120, set_motion(u32, u32)),
        entry!(0x00ba_91a0, set_tree_flag(u32, u32, u32)),
        entry!(0x00ba_9890, viewer_strings(Ptr, u32)),
        entry!(0x00a8_1430, copy_shade(Ptr, u32, u32)),
        entry!(0x00a8_1460, delete_shade(Ptr,u32)->Ptr),
        entry!(0x00ba_8b10, copy_members(Ptr, u32, u32)),
        entry!(0x00ba_8b60, set_player_mode(u32)),
        entry!(0x00ba_8b70, toggle_console()->u8),
        entry!(0x00ba_8be0, post_link(Ptr, u32)),
        entry!(0x00ba_8d00, motion_blur(Ptr, u8)),
        entry!(0x00ba_8e50, construct(Ptr)->Ptr),
        entry!(0x00ba_8f60, copy_to(Ptr, u32)),
        entry!(0x00ba_8ff0, create_clone(Ptr,u32)->u32),
        entry!(0x00ba_9250, create()->u32),
        entry!(0x00ba_92c0, load(Ptr, u32)),
        entry!(0x00ba_9380, save(Ptr, u32)),
        entry!(0x00ba_9420, capture_transforms(Ptr)),
    ]
}

const FLAG_NAMES: [u32; 56] = [
    0x010b_8950,
    0x010b_8948,
    0x010b_893c,
    0x010b_892c,
    0x010b_8920,
    0x010b_8914,
    0x010b_890c,
    0x010b_88f8,
    0x010b_88e8,
    0x010b_88dc,
    0x010b_88d4,
    0x010b_88c8,
    0x010b_88b4,
    0x010b_889c,
    0x010b_8890,
    0x010b_8884,
    0x010b_8874,
    0x010b_885c,
    0x010b_8854,
    0x010b_8844,
    0x010b_882c,
    0x010b_8810,
    0x010b_8800,
    0x010b_87f0,
    0x010b_87dc,
    0x010b_87c8,
    0x010b_87c0,
    0x010b_87b0,
    0x010b_879c,
    0x010b_8788,
    0x010b_877c,
    0x010b_876c,
    0x010b_875c,
    0x010b_874c,
    0x010b_873c,
    0x010b_8734,
    0x010b_8724,
    0x010b_8714,
    0x010b_8708,
    0x010b_86ec,
    0x010b_86e0,
    0x010b_86d4,
    0x010b_86c4,
    0x010b_86b4,
    0x010b_86a8,
    0x010b_869c,
    0x010b_8688,
    0x010b_8674,
    0x010b_8668,
    0x010b_8658,
    0x010b_8644,
    0x010b_8634,
    0x010b_8620,
    0x010b_8614,
    0x010b_85f4,
    0x010b_85e4,
];

// Typed from 00ba9890
pub fn viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    use super::property::add_viewer_string as append;
    use nimain::helpers::{
        store_viewer_string_inline as store, viewer_bool, viewer_class_name, viewer_f32_bits,
        viewer_i32_word, viewer_str, viewer_u32,
    };
    typed_call!(
        nimain::FAMILY,
        0x00a8_1600,
        nimain::shade_property::get_viewer_strings(e, this, Ptr::new(strings))
    );
    let base = this.addr();
    let class = e.mem.u32(0x0120_0464);
    let title = viewer_class_name(e, Ptr::new(class));
    append(e, strings, title);
    for (i, &name) in (0u32..).zip(&FLAG_NAMES) {
        let flags = e.mem.u32(base + 0x20 + 4 * (i / 32));
        if flags & (1 << (i % 32)) != 0 && name != 0 {
            let text = viewer_bool(e, name, true);
            append(e, strings, text);
        }
    }
    for (offset, label) in [
        (0x28, 0x010b_85dc),
        (0x2c, 0x010b_85d0),
        (0x5c, 0x010b_85c4),
    ] {
        let value = e.mem.f32(base + offset);
        if if offset == 0x5c {
            value > 0.0
        } else {
            value < 1.0
        } {
            let text = viewer_f32_bits(e, label, x87_quiet_bits(value.to_bits()));
            append(e, strings, text);
        }
    }
    if e.mem.u32(base + 0x20) & 0x80 != 0 {
        let scale = x87_quiet_bits(e.mem.u32(base + 0x30));
        let text = viewer_f32_bits(e, 0x010b_85b4, scale);
        append(e, strings, text);
    }
    for (offset, label) in [(0x58, 0x010b_85a4), (0x38, 0x010b_858c)] {
        let v = e.mem.u32(base + offset);
        let text = viewer_i32_word(e, label, v);
        store(e, strings, text);
    }
    let list = e.mem.u32(base + 0x3c);
    if list == 0 {
        let text = viewer_class_name(e, Ptr::new(0x010b_8570));
        append(e, strings, text);
        return;
    }
    let count = e.mem.u32(list + 16);
    let text = viewer_u32(e, 0x010b_855c, count);
    append(e, strings, text);
    for i in 0..count {
        let list = e.mem.u32(base + 0x3c);
        let items = e.mem.u32(list + 4);
        let pass = e.mem.u32(items.wrapping_add(i.wrapping_mul(4)));
        let kind = e.mem.u16(pass + 4);
        if kind < 0x2f7 {
            let label = if e.mem.u8(pass + 7) != 0 {
                0x010b_8554
            } else {
                0x010b_854c
            };
            let name = engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b4_f9d0,
                crate::shader::manager::pass_name(e, crate::word_as(u32::from(kind)))
            );
            let text = viewer_str(e, label, Ptr::new(name));
            store(e, strings, text);
        }
    }
}
