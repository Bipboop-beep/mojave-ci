//! BSShader: lighting slots.
use super::FAMILY;
use engine_core::prelude::*;

const ZERO: u32 = 0x0101_2060;

// Typed from 00b664f0
pub fn delete_accumulator(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00b6_56e0,
        super::accumulator_passes::destroy(e, this.cast())
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x280)
        );
    }
    this
}

// Typed from 00b665a0
pub fn draw_default(e: &mut Engine, accumulator: u32) {
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_5ae0,
        crate::draw::drivers::first_half(e, Ptr::new(accumulator))
    );
    typed_call!(
        crate::draw::FAMILY,
        0x00b6_5c60,
        crate::draw::drivers::second_half(e, Ptr::new(accumulator))
    );
}

// Typed from 00b665c0
pub fn equal(e: &mut Engine, this: Ptr, other: u32) -> bool {
    typed_call!(
        FAMILY,
        0x00b7_0270,
        crate::shader::lod_stream::equal(e, crate::word_as(this), crate::word_as(other))
    );
    false
}

// Typed from 00b665d0
pub fn copy_and_apply(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    typed_call!(
        crate::shader::FAMILY,
        0x00b7_02b0,
        crate::shader::lod_stream::copy(e, this, first, second)
    );
    e.vcall(this.addr(), 0xd0, &[first]);
}

// Typed from 00b66600
pub fn load(e: &mut Engine, this: Ptr, value: u32) {
    typed_call!(
        crate::shader::FAMILY,
        0x00b7_0290,
        crate::shader::lod_stream::apply(e, this, value)
    );
    e.vcall(this.addr(), 0xd0, &[value]);
}

// Typed from 00b66620
pub fn reset_texture(e: &mut Engine, this: Ptr, mode: u32) {
    let value: u32 = if mode.wrapping_sub(3) != 0 { 3 } else { 0 };
    e.mem.set_u32(this.addr().wrapping_add(0xd8), value);
}

// Typed from 00b66640
#[allow(clippy::too_many_arguments)]
pub fn set_channels(
    e: &mut Engine,
    this: Ptr,
    byte0: u8,
    byte1: u8,
    byte2: u8,
    byte3: u8,
    byte4: u8,
    byte5: u8,
    byte6: u8,
    byte7: u8,
    byte8: u8,
    _unused_9: u32,
) {
    let base = this.addr();
    if e.mem.u16(base + 0xa8) != 9 {
        return;
    }
    let bytes = [
        byte0, byte1, byte2, byte3, byte4, byte5, byte6, byte7, byte8,
    ];
    for (offset, value) in (0u32..).zip(bytes) {
        let target = e.mem.u32(base + 0xc4);
        e.mem.set_u8(target.wrapping_add(offset), value);
    }
}

// Typed from 00b666d0
pub fn visit_textures(e: &mut Engine, this: Ptr, target: u32) {
    let mut index = 0u32;
    let mut slot = this.addr().wrapping_add(0xac);
    loop {
        let value = e.mem.u32(slot);
        e.vcall(target, 0x90, &args![index, value]);
        index += 1;
        slot = slot.wrapping_add(4);
        if index >= 6 {
            break;
        }
    }
}

// Typed from 00b66700
pub fn set_strength(e: &mut Engine, this: Ptr, value: f32) {
    store_strength(e, this, value.to_bits());
}

pub(super) fn store_strength(e: &mut Engine, this: Ptr, bits: u32) {
    let value = x87_load32(bits);
    let zero = e.mem.f64(ZERO);
    let stored = if value < zero {
        x87_store32(0.0)
    } else if 1.0 > value {
        x87_store32(value)
    } else {
        x87_store32(1.0)
    };
    e.mem.set_u32(this.addr() + 0xe0, stored);
}
