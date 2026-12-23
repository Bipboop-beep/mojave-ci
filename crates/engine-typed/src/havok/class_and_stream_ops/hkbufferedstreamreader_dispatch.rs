use engine_core::prelude::*;

// Typed from 00d2b900
pub fn hk_buffered_stream_reader_prepare_buffer_for_refill(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let mark = e.mem.u32(t + 0x1c) as i32;
    if mark < 0 {
        e.mem.set_u32(t + 0x10, 0);
        e.mem.set_u32(t + 0x14, 0);
        return;
    }
    let since_mark = (e.mem.u32(t + 0x10) as i32).wrapping_sub(mark);
    if since_mark > e.mem.u32(t + 0x20) as i32 {
        e.mem.set_u32(t + 0x10, 0);
        e.mem.set_u32(t + 0x14, 0);
        e.mem.set_u32(t + 0x1c, 0xffff_ffff);
        e.mem.set_u32(t + 0x20, 0xffff_ffff);
        return;
    }
    if mark > 0 {
        let remainder = since_mark % 0x200;
        let padding = if remainder != 0 { 0x200 - remainder } else { 0 };
        let buffer = e.mem.u32(t + 0xc);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_1270,
            crate::dispatch::forward::hk_string_mem_move(
                e,
                crate::word_as(buffer.wrapping_add(padding as u32)),
                crate::word_as((mark as u32).wrapping_add(buffer)),
                crate::word_as(since_mark as u32)
            )
        );
        let blocks = since_mark / 0x200 + i32::from(remainder != 0);
        let end = (blocks << 9) as u32;
        e.mem.set_u32(t + 0x1c, padding as u32);
        e.mem.set_u32(t + 0x10, end);
        e.mem.set_u32(t + 0x14, end);
    }
}
