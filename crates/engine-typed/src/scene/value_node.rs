//! BSValueNode stores a value from the node name and can pin its world rotation.
use super::{bsninode, FAMILY};
use crate::{
    ai,
    anim_keys::{self, key_ops},
    animation::frustum_fov::is_kind_of,
    crt, culling,
    nimain::{
        self,
        helpers::{
            binary_stream_io_one, copy_words, ni_new, ni_sized_delete, viewer_class_name,
            viewer_i32_word, viewer_str,
        },
        node,
    },
};
use engine_core::prelude::*;

const VTABLE: u32 = 0x010c_195c;
const SIZE: u32 = 0xb8;
const FLAGS: u32 = 0xac;
const VALUE: u32 = 0xb0;
const BILLBOARD_RTTI: u32 = 0x011f_4aa0;
const ROTATION: u32 = 0x011a_9448;

// Typed from 00a29550
pub fn write_byte(e: &mut Engine, stream: Ptr, source: Ptr) {
    e.with_stack(4, |e, count| {
        key_ops::stream_write(e, stream, source.addr(), 1, count.addr())
    });
}

// Typed from 00a643b0
pub fn read_byte(e: &mut Engine, stream: Ptr, destination: Ptr) {
    let input = e.mem.u32(stream.addr() + 0x24c);
    e.with_stack(4, |e, count| {
        binary_stream_io_one(e, input, false, destination.addr(), 1, count.addr(), 1)
    });
}

// Typed from 00c43660
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00c5_f570, bsninode::construct(e, this.cast()));
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + VALUE, 0);
    e.mem.set_u32(this.addr() + 0xb4, 0);
    this
}

// Typed from 00c436a0
pub fn from_source(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c5_f680,
        bsninode::build_from_source(e, this.cast(), source, false)
    );
    e.mem.set_u32(this.addr(), VTABLE);
    if is_kind_of(e, source.addr(), BILLBOARD_RTTI) && e.mem.u16(source.addr() + 0xac) & 7 == 5 {
        let flags = this.addr() + FLAGS;
        e.mem.set_u8(flags, e.mem.u8(flags) | 1);
    }
    this
}

fn allocate(e: &mut Engine) -> Ptr {
    let block = ni_new(e, SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00c4_3660, construct(e, Ptr::new(block)))
}

// Typed from 00c437c0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let target = allocate(e);
    typed_call!(FAMILY, 0x00c4_3850, copy_members(e, this, target, cloning));
    target
}

// Typed from 00c43850
pub fn copy_members(e: &mut Engine, this: Ptr, target: Ptr, cloning: u32) {
    typed_call!(
        FAMILY,
        0x00c5_fb60,
        bsninode::copy_members(e, this.cast(), target.cast(), cloning)
    );
    e.mem
        .set_u32(target.addr() + VALUE, e.mem.u32(this.addr() + VALUE));
    e.mem
        .set_u8(target.addr() + FLAGS, e.mem.u8(this.addr() + FLAGS));
}

// Typed from 00c438a0
pub fn load(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a5_dd40,
        node::load_binary(e, this, stream.addr())
    );
    let value = e.with_stack(4, |e, slot| {
        typed_call!(
            anim_keys::FAMILY,
            0x00a2_6df0,
            key_ops::stream_read_u32(e, stream, slot.cast())
        );
        e.mem.u32(slot.addr())
    });
    e.mem.set_u32(this.addr() + VALUE, value);
    if e.mem.u32(stream.addr() + 4) > 0x18 {
        typed_call!(
            FAMILY,
            0x00a6_43b0,
            read_byte(e, stream, Ptr::new(this.addr() + FLAGS))
        );
    }
}

// Typed from 00c43900
pub fn link(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a5_e9d0,
        node::link_object(e, this, stream.addr())
    );
}

// Typed from 00c43920
pub fn register(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        nimain::FAMILY,
        0x00a5_e5b0,
        node::register_streamables(e, this, stream.addr())
    )
}

// Typed from 00c43950
pub fn save(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a5_e880,
        node::save_binary(e, this, stream.addr())
    );
    let value = e.mem.u32(this.addr() + VALUE);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        typed_call!(
            anim_keys::FAMILY,
            0x00a3_da50,
            key_ops::stream_write_u32(e, stream, slot.cast())
        );
    });
    typed_call!(
        FAMILY,
        0x00a2_9550,
        write_byte(e, stream, Ptr::new(this.addr() + FLAGS))
    );
}

// Typed from 00c439b0
pub fn equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(
        nimain::FAMILY,
        0x00a5_e600,
        node::is_equal(e, this, other.addr())
    ) && e.mem.u32(this.addr() + VALUE) == e.mem.u32(other.addr() + VALUE)
        && e.mem.u8(this.addr() + FLAGS) == e.mem.u8(other.addr() + FLAGS)
}

// Typed from 00c43a30
pub fn create(e: &mut Engine) -> Ptr {
    allocate(e)
}

fn append(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    e.mem.set_u32(slot, text);
    typed_call!(
        ai::FAMILY,
        0x0096_a610,
        ai::playercharacter_p4::fn_0096a610(e, strings, slot)
    );
}

// Typed from 00c43ab0
pub fn viewer(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a5_ea70,
        node::get_viewer_strings(e, this, strings.addr())
    );
    e.with_stack(12, |e, slots| {
        let name = e.global::<u32>(0x0120_2de8);
        let heading = viewer_class_name(e, Ptr::new(name));
        append(e, strings, slots.addr() + 8, heading);
        let value = e.mem.u32(this.addr() + VALUE);
        let text = viewer_i32_word(e, 0x0104_4adc, value);
        append(e, strings, slots.addr() + 4, text);
        let flags = this.addr() + FLAGS;
        if e.mem.u8(flags) & 1 != 0 {
            let state = if e.mem.u8(flags) & 1 != 0 {
                0x0102_fd2c
            } else {
                0x0102_fd24
            };
            let text = viewer_str(e, 0x010c_1a64, Ptr::new(state));
            append(e, strings, slots.addr(), text);
        }
    });
}

// Typed from 00c43b90
pub fn update_world_data(e: &mut Engine, this: Ptr, update: u32) {
    typed_call!(
        culling::FAMILY,
        0x00a6_8c60,
        culling::update::update_world_data(e, this.cast(), update)
    );
    if e.mem.u8(this.addr() + FLAGS) & 1 != 0 {
        copy_words(e, this.addr() + 0x68, ROTATION, 9);
    }
}

// Typed from 00c43be0
pub fn parse_name(e: &mut Engine, this: Ptr) -> bool {
    let name = e.mem.u32(this.addr() + 8);
    let length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, name));
    let mut suffix = name.wrapping_add(length);
    loop {
        let before = suffix.wrapping_sub(1);
        if !matches!(e.mem.u8(before), b'0'..=b'9' | b'#' | b'@') || suffix == name {
            break;
        }
        suffix = before;
    }
    let found = e.mem.u8(suffix) != 0;
    let value = typed_call!(
        crt::FAMILY,
        0x00ec_a6d3,
        crt::str2::atol(e, Ptr::new(suffix))
    );
    e.mem
        .set_u32(this.addr() + VALUE, u32::from_ne_bytes(value.to_ne_bytes()));
    found
}

// Typed from 00c43cb0
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c5_faa0, bsninode::destruct(e, this.cast()));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), SIZE);
    }
    this
}
