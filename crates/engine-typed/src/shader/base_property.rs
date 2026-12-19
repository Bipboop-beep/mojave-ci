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
fn read(e: &mut Engine, stream: u32, dest: u32) {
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
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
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
