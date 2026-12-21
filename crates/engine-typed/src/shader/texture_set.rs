//! Texture set ownership and the six file names stored in a mesh stream.
use super::{
    bs_shader::release_reference,
    sky_property::{copy_pointer, stream_read_word},
};
use crate::{dispatch, magic, nimain, scene, word_as};
use engine_core::prelude::*;

// Typed from 00ba87f0
pub fn resolve_texture(e: &mut Engine, this: Ptr, slot: u32, result: Ptr) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        let name = e.vcall(this.addr(), 0x8c, &args![slot]).u32();
        if name != 0 {
            engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, crate::word_as(name), crate::word_as(1u32), crate::word_as(local), crate::word_as(1u32), crate::word_as(u32::from(slot == 4))); words name, 1u32, local, 1u32, u32::from(slot == 4));
        }
        copy_pointer(e, local.addr(), result.addr());
        let texture = e.mem.u32(local.addr());
        if texture != 0 {
            release_reference(e, texture);
        }
    });
}

fn set_name(e: &mut Engine, string: u32, text: u32) {
    typed_call!(
        magic::FAMILY,
        0x0040_37f0,
        magic::effect_processing::bs_string_set(e, word_as(string), word_as(text), 0u32)
    );
}

// Typed from 00ba88d0
pub fn load(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a5_d610,
        nimain::object::load_binary(e, this, stream)
    );
    e.with_stack(12, |e, frame| {
        let count = frame.addr();
        let text = count + 8;
        e.mem.set_u32(count, 0);
        e.mem.set_u32(text, 0);
        e.mem.set_u32(count + 4, 4);
        stream_read_word(e, stream.addr(), count, count + 4);
        let mut index = 0;
        let mut name = this.addr() + 8;
        while index < e.mem.i32(count) {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_4ce0,
                crate::nimain::stream::load_c_string(e, stream.cast(), Ptr::new(text))
            );
            let value = e.mem.u32(text);
            set_name(e, name, value);
            let current = e.mem.u32(text);
            typed_call!(
                dispatch::FAMILY,
                0x00aa_10f0,
                dispatch::object_callbacks::release(e, word_as(current))
            );
            index += 1;
            name += 8;
            e.mem.set_u32(text, 0);
        }
    });
}

// Typed from 00ba89e0
pub fn set_filename(e: &mut Engine, this: Ptr, slot: u32, name: u32) {
    let string = this
        .addr()
        .wrapping_add(slot.wrapping_mul(8))
        .wrapping_add(8);
    set_name(e, string, name);
}

// Typed from 00ba8970
pub fn save(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        scene::FAMILY,
        0x00a8_9af0,
        scene::helpers::nothing(e, this, stream)
    );
    let file = e.mem.u32(stream.wrapping_add(0x250));
    e.with_stack(8, |e, frame| {
        let count = frame.addr();
        e.mem.set_u32(count, 6);
        let write = e.mem.u32(file.wrapping_add(0xc));
        e.mem.set_u32(count + 4, 4);
        let done = e
            .call(write, &args![file, count, 4u32, count + 4, 1u32])
            .u32();
        let pos = e.mem.u32(file.wrapping_add(4));
        e.mem.set_u32(file.wrapping_add(4), pos.wrapping_add(done));
    });
    for i in 0..6 {
        let name = e.mem.u32(this.addr() + 8 + 8 * i);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_4160,
            crate::nimain::stream::save_c_string(e, Ptr::new(stream), name)
        );
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ba_87f0, resolve_texture(Ptr, u32, Ptr)),
        entry!(0x00ba_88d0, load(Ptr, Ptr)),
        entry!(0x00ba_89e0, set_filename(Ptr, u32, u32)),
        entry!(0x00ba_8970, save(Ptr, u32)),
    ]
}
