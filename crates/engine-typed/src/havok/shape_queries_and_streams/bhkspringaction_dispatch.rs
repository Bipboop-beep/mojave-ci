use engine_core::prelude::*;
const DEFAULT_FLOATS: [u32; 2] = [0x0101_3974, 0x0101_e2bc];

// Typed from 00cc2f40
pub fn writes_the_default_cinfo(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    for offset in [0, 4, 8, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c] {
        e.mem.set_u32(me + offset, 0);
    }
    e.mem.set_f32(me + 0x30, 1.0);
    for (offset, global) in [(0x34, DEFAULT_FLOATS[0]), (0x38, DEFAULT_FLOATS[1])] {
        let bits = x87_quiet_bits(e.mem.u32(global));
        e.mem.set_u32(me + offset, bits);
    }
    e.mem.set_u8(me + 0x3c, 1);
    e.mem.set_u8(me + 0x3d, 1);
    this
}
