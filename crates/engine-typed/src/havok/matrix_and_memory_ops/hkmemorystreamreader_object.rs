use engine_core::prelude::*;
const POSITION: u32 = 0x0c;

const SIZE: u32 = 0x10;

pub(in crate::havok) fn stream_is_ok(e: &mut Engine, this: Ptr) -> bool {
    e.with_stack(4, |e, local| {
        let answer = e.vcall(this.addr(), 0xc, &args![local.addr() + 3]).u32();
        e.mem.u8(answer) != 0
    })
}

// Typed from 00e05af0
pub fn hk_memory_stream_reader_skip(e: &mut Engine, this: Ptr, count: i32) -> i32 {
    if !stream_is_ok(e, this) {
        return 0;
    }
    let size = e.mem.u32(this.addr() + SIZE);
    let position = e.mem.u32(this.addr() + POSITION);
    let left = size.wrapping_sub(position) as i32;
    let amount = count.min(left);
    e.mem
        .set_u32(this.addr() + POSITION, position.wrapping_add(amount as u32));
    if amount == 0 && count != 0 {
        e.mem.set_u32(this.addr() + POSITION, size.wrapping_add(1));
    }
    amount
}
