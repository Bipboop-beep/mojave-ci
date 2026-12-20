//! BSShader: water init.
use super::FAMILY;
use engine_core::prelude::*;

const WATER_SHADER_PROPERTY_VTABLE: u32 = 0x010a_e438;

const VALUE_FOR_124: u32 = 0x010a_e4fc;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00b6abb0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_8e50,
        crate::shader::base_property::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, WATER_SHADER_PROPERTY_VTABLE);
    let zero = x87_store32(0.0);
    let one = x87_store32(1.0);
    for offset in (0x88..=0x114u32).step_by(4) {
        e.mem.set_u32(base + offset, zero);
    }
    for offset in [
        0x130u32, 0x128, 0x12c, 0x134, 0x138, 0x13c, 0x140, 0x144, 0x148,
    ] {
        e.mem.set_u32(base + offset, 0);
    }

    let previous = 0u32;
    if previous != 0 {
        let count = e.call(INTERLOCKED_DECREMENT, &args![previous + 4]).u32();
        if count == 0 {
            e.vcall(previous, 4, &args![]);
        }
        e.mem.set_u32(base + 0x148, 0);
    }
    e.mem.set_u32(base + 0x6c, one);
    e.mem.set_u8(base + 0x7f, 1);
    e.mem.set_u8(base + 0x80, 1);
    e.mem.set_u32(base + 0x70, zero);
    e.mem.set_u8(base + 0x81, 1);
    let value = x87_quiet_bits(e.global::<u32>(VALUE_FOR_124));
    e.mem.set_u8(base + 0x60, 0);
    e.mem.set_u32(base + 0x124, value);
    for offset in [0x61u32, 0x62, 0x63] {
        e.mem.set_u8(base + offset, 0);
    }
    e.mem.set_u32(base + 0x11c, one);
    e.mem.set_u32(base + 0x68, 0);
    e.mem.set_u32(base + 0x120, one);
    e.mem.set_u32(base + 0x64, 0);
    for offset in [0x7du32, 0x7e, 0x7c] {
        e.mem.set_u8(base + offset, 0);
    }
    e.mem.set_u32(base + 0x14c, 0);
    e.mem.set_u8(base + 0x82, 0);
    e.mem.set_u8(base + 0x83, 0);
    e.mem.set_u32(base + 0x84, 0);
    e.mem.set_u32(base + 0x58, 0x11);
    e.mem.set_u32(base + 0x1c, 0xe);
    this
}
