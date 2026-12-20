use crate::havok::animation_and_bounds::hkafootplacementiksolver_sdk::copy_vector_global;
use engine_core::prelude::*;
const INPUT_DEFAULT_A: u32 = 0x0101_8238;

const INPUT_DEFAULT_B: u32 = 0x0105_0de4;

const INPUT_DEFAULT_C: u32 = 0x0101_2054;

const INPUT_DEFAULT_D: u32 = 0x0101_6248;

const INPUT_DEFAULT_E: u32 = 0x0103_0ff0;

// Typed from 00cd8920
pub fn the_second_constructor_sets_words_vectors_and_floats(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me, 0);
    e.mem.set_u16(me + 4, 0xffff);
    e.mem.set_u16(me + 6, 0xffff);
    e.mem.set_u16(me + 8, 0xffff);
    for offset in [0x10, 0x20, 0x30, 0x40] {
        copy_vector_global(e, me + offset);
    }
    e.mem.set_f32(me + 0x50, 0.0);
    e.mem.set_f32(me + 0x54, 0.0);
    e.mem.set_f32(me + 0x58, 0.0);
    e.mem.set_u8(me + 0x74, 0);
    let copies = [
        (0x5c, INPUT_DEFAULT_A),
        (0x60, INPUT_DEFAULT_B),
        (0x64, INPUT_DEFAULT_C),
    ];
    for (offset, global) in copies {
        let bits = x87_quiet_bits(e.mem.u32(global));
        e.mem.set_u32(me + offset, bits);
    }
    e.mem.set_f32(me + 0x68, 1.0);
    for (offset, global) in [(0x6c, INPUT_DEFAULT_D), (0x70, INPUT_DEFAULT_E)] {
        let bits = x87_quiet_bits(e.mem.u32(global));
        e.mem.set_u32(me + offset, bits);
    }
    this
}
