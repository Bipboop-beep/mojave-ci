use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e51070
pub fn interleave_takes_the_halves_alternately_and_puts_the_router_back(
    e: &mut Engine,
    source: u32,
    target: u32,
    count: i32,
) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let block = e.mem.u32(router);
    let rounded = ((count as u32).wrapping_mul(4).wrapping_add(0x7f)) & 0xffff_ff80;
    e.mem.set_u32(router, rounded.wrapping_add(block));
    if count > 0 {
        for word in 0..count as u32 {
            let value = e.mem.u32(source.wrapping_add(4 * word));
            e.mem.set_u32(block.wrapping_add(4 * word), value);
        }
    }
    let half = count >> 1;
    for i in 0..half.max(0) as u32 {
        let low = e.mem.u32(block.wrapping_add(4 * i));
        e.mem
            .set_u32(target.wrapping_add(8 * i), x87_quiet_bits(low));
        let high = e.mem.u32(block.wrapping_add(4 * (half as u32 + i)));
        e.mem
            .set_u32(target.wrapping_add(8 * i + 4), x87_quiet_bits(high));
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, block);
}
