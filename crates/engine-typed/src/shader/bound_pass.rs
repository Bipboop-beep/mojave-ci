//! BSShader: bound pass.
use super::FAMILY;
use engine_core::prelude::*;

// Typed from 00b64d60
pub fn update(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut smallest = 0x7fff_ffffu32;
    let mut largest = 0.0f32.to_bits();
    let mut settled = true;
    for index in 0..3u32 {
        let entry = base + 0x4c + 0x14 * index;
        if e.mem.u8(entry) != 0 {
            typed_call!(
                FAMILY,
                0x00b6_3540,
                crate::shader::accumulator_passes::collect_query(
                    e,
                    crate::word_as(base),
                    crate::word_as(index)
                )
            );
            if e.mem.u8(entry) != 0 {
                let counter = e.mem.u32(entry + 0xc).wrapping_add(1);
                e.mem.set_u32(entry + 0xc, counter);
                e.mem.set_u8(base + 0x40, 1);
                settled = false;
            }
        }
        let above_zero = 0.0 < x87_m32(e.mem.u32(entry + 4));
        if above_zero || e.mem.u32(entry + 8) != 0 {
            let count = e.mem.u32(entry + 8);
            if count < smallest {
                smallest = count;
            }
            let value = x87_quiet_bits(e.mem.u32(entry + 4));
            if x87_load32(largest) < x87_load32(value) {
                largest = value;
            }
        }
    }
    if !settled {
        return;
    }
    e.mem.set_u8(base + 0x40, 0);
    e.mem.set_u32(base + 0x44, x87_quiet_bits(largest));
    if smallest < 0xa {
        e.mem.set_u32(base + 0x44, 1.0f32.to_bits());
    }
    e.mem.set_u32(base + 0x3c, smallest);
    for index in 0..3u32 {
        let entry = base + 0x4c + 0x14 * index;
        e.mem.set_u32(entry + 4, 0.0f32.to_bits());
    }
    for index in 0..3u32 {
        let entry = base + 0x4c + 0x14 * index;
        e.mem.set_u32(entry + 8, 0);
    }
}
