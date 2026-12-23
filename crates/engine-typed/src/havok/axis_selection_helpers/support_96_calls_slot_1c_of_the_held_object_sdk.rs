use engine_core::prelude::*;
// Typed from 00d92300
pub fn the_header_keeps_only_bit_three(e: &mut Engine, input: u32, header: u32, out: u32) -> u32 {
    let first = e.mem.u8(header);
    e.mem.set_u8(header, (first & 8) | 6);
    let fifth = e.mem.u32(input.wrapping_add(0x10));
    let second = e.mem.u32(input.wrapping_add(4));
    let second_shape = e.mem.u32(second);
    let type_b = e.mem.u32(second_shape.wrapping_add(0xc));
    let first_body = e.mem.u32(input);
    let context = e.mem.u32(input.wrapping_add(0xc));
    let nonzero = e.mem.u32(context.wrapping_add(0x14)) != 0;
    let dispatcher = e.mem.u32(context);
    let first_shape = e.mem.u32(first_body);
    let type_a = e.mem.u32(first_shape.wrapping_add(0xc));
    let table = if nonzero {
        dispatcher.wrapping_add(0x5a0)
    } else {
        dispatcher.wrapping_add(0x1a0)
    };
    let row = (type_a << 5).wrapping_add(table);
    let selector = u32::from(e.mem.u8(row.wrapping_add(type_b)));
    let function = e.mem.u32(
        dispatcher
            .wrapping_add(selector.wrapping_mul(5).wrapping_mul(4))
            .wrapping_add(0x9a0),
    );
    let result = e
        .call(function, &args![first_body, second, context, fifth])
        .u32();
    e.mem.set_u32(out, result);
    e.mem.set_u8(header.wrapping_add(2), 0xff);
    out.wrapping_add(0x10)
}
