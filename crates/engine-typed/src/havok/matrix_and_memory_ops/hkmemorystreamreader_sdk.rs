use engine_core::prelude::*;
const POSITION: u32 = 0x0c;

const SIZE: u32 = 0x10;

const BUFFER: u32 = 0x08;

fn stream_is_ok(e: &mut Engine, this: Ptr) -> bool {
    e.with_stack(4, |e, local| {
        let answer = e.vcall(this.addr(), 0xc, &args![local.addr() + 3]).u32();
        e.mem.u8(answer) != 0
    })
}

// Typed from 00e05a80
pub fn hk_memory_stream_reader_read(e: &mut Engine, this: Ptr, buffer: Ptr, count: i32) -> i32 {
    if !stream_is_ok(e, this) {
        return 0;
    }
    let position = e.mem.u32(this.addr() + POSITION);
    let left = e.mem.i32(this.addr() + SIZE).wrapping_sub(position as i32);
    let amount = count.min(left);
    let source = e.mem.u32(this.addr() + BUFFER).wrapping_add(position);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1260,
        crate::dispatch::forward::hk_string_mem_cpy(
            e,
            crate::word_as(buffer),
            crate::word_as(source),
            crate::word_as(amount)
        )
    );
    let advanced = e
        .mem
        .u32(this.addr() + POSITION)
        .wrapping_add(amount as u32);
    e.mem.set_u32(this.addr() + POSITION, advanced);
    if amount == 0 && count != 0 {
        let past_the_end = e.mem.u32(this.addr() + SIZE).wrapping_add(1);
        e.mem.set_u32(this.addr() + POSITION, past_the_end);
    }
    amount
}
