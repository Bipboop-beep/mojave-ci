use super::copy16;
use engine_core::prelude::*;
fn copy_quiet(e: &mut Engine, from: u32, to: u32) {
    let bits = e.mem.u32(from);
    e.mem.set_u32(to, x87_quiet_bits(bits));
}

const CONSTANT_VECTOR_A: u32 = 0x0126_7e30;

const CONSTANT_VECTOR_B: u32 = 0x0126_83b0;

// Typed from 00c74ed0
pub fn fills_the_record_with_defaults(e: &mut Engine, this: Ptr) -> Ptr {
    let record = this.addr();
    for offset in [0, 2, 4, 6, 8] {
        e.mem.set_u16(record + offset, 0xffff);
    }
    copy16(e, CONSTANT_VECTOR_A, record + 0x10);
    copy_quiet(e, 0x0101_2054, record + 0x20);
    for offset in [0x24, 0x28, 0x2c, 0x30] {
        e.mem.set_f32(record + offset, 1.0);
    }
    copy16(e, CONSTANT_VECTOR_A, record + 0x40);
    copy16(e, CONSTANT_VECTOR_B, record + 0x50);
    copy16(e, CONSTANT_VECTOR_A, record + 0x60);
    copy16(e, CONSTANT_VECTOR_B, record + 0x70);
    e.mem.set_u8(record + 0x80, 1);
    e.mem.set_u8(record + 0x81, 0);
    this
}
