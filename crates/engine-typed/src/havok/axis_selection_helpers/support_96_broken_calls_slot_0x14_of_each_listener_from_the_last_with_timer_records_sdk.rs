use engine_core::prelude::*;
fn transfer_two_fields(
    e: &mut Engine,
    context: u32,
    data: u32,
    stream_offset: u32,
    callback_offset: u32,
) -> u32 {
    e.with_stack(4, |e, count| {
        let count = count.addr();
        let mut result = 0;
        for field in [0xcu32, 0x10] {
            let stream = e.mem.u32(context.wrapping_add(stream_offset));
            let callback = e.mem.u32(stream.wrapping_add(callback_offset));
            e.mem.set_u32(count, 4);
            result = e
                .call(
                    callback,
                    &args![stream, data.wrapping_add(field), 4u32, count, 1u32],
                )
                .u32();
            let total = e.mem.u32(stream.wrapping_add(4));
            e.mem
                .set_u32(stream.wrapping_add(4), total.wrapping_add(result));
        }
        result
    })
}

// Typed from 00d86100
pub fn stream_transfers_hand_both_fields_to_the_streams_function(
    e: &mut Engine,
    context: u32,
    data: u32,
) -> u32 {
    transfer_two_fields(e, context, data, 0x24c, 8)
}

// Typed from 00d86160
pub fn the_second_transfer_uses_the_other_stream_slot(
    e: &mut Engine,
    context: u32,
    data: u32,
) -> u32 {
    transfer_two_fields(e, context, data, 0x250, 0xc)
}
