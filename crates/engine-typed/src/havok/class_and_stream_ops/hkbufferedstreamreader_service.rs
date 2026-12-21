use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d2b990
pub fn hk_buffered_stream_reader_refill_buffer(e: &mut Engine, this: Ptr) -> bool {
    let t = this.addr();
    let stream = e.mem.u32(t + 8);
    // The local byte is at +3 of the exe's one-word frame.
    let ok = e.with_stack(4, |e, local| {
        let result = e.vcall(stream, 0xc, &args![local.addr() + 3]).u32();
        e.mem.u8(result)
    });
    if ok == 0 {
        return true;
    }
    typed_call!(FAMILY,0x00d2_b900, crate::havok::class_and_stream_ops::hkbufferedstreamreader_dispatch::hk_buffered_stream_reader_prepare_buffer_for_refill(e, this));
    let space = (e.mem.u32(t + 0x18) as i32).wrapping_sub(e.mem.u32(t + 0x14) as i32);
    let mut total: i32 = 0;
    if space > 0 {
        loop {
            let destination = e.mem.u32(t + 0xc).wrapping_add(e.mem.u32(t + 0x10));
            let stream = e.mem.u32(t + 8);
            let count = e
                .vcall(stream, 0x10, &args![destination, space as u32])
                .u32();
            let end = e.mem.u32(t + 0x14).wrapping_add(count);
            e.mem.set_u32(t + 0x14, end);
            total = total.wrapping_add(count as i32);
            if count != space as u32 {
                return total == 0;
            }
            if total >= space {
                break;
            }
        }
    }
    false
}
