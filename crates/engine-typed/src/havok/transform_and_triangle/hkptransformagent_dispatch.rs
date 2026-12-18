use engine_core::prelude::*;
// Typed from 00d431b0
pub fn hkp_motion_state_copy_constructor(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let from = source.addr();
    let to = this.addr();
    let head = e.mem.bytes(from, 0x40);
    e.mem.write(to, &head);
    let body = e.mem.bytes(from + 0x40, 0x50);
    e.mem.write(to + 0x40, &body);
    for offset in [0x90, 0x94, 0x98, 0x9c] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    for offset in [0xa0, 0xa4, 0xa8] {
        let value = x87_quiet(e.mem.f32(from + offset));
        e.mem.set_f32(to + offset, value);
    }
    for offset in [0xac, 0xad, 0xae] {
        let byte = e.mem.u8(from + offset);
        e.mem.set_u8(to + offset, byte);
    }
    this
}
