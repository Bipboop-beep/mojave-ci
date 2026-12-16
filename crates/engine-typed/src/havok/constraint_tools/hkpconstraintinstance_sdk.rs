use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

const ADD_MODIFIER: u32 = 0x00d2_7960;

fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

// Typed from 00cf3d00
pub fn set_modifier_vectors(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    let found = e.call(0x00d2_77c0, &args![this, 0x18u32]).u32();
    if found != 0 {
        copy_vector(e, first.addr(), found + 0x20);
        copy_vector(e, second.addr(), found + 0x30);
        return;
    }
    let allocator = memory_allocator(e);
    let record = e.vcall(allocator, 4, &args![0x40u32]).u32();
    if record != 0 {
        e.mem.set_u16(record, 0x18);
        e.mem.set_u16(record + 0x10, 0x40);
    }
    copy_vector(e, first.addr(), record + 0x20);
    copy_vector(e, second.addr(), record + 0x30);
    let owner = e.mem.u32(this.addr() + 8);
    e.call(ADD_MODIFIER, &args![this, owner, record]);
}
