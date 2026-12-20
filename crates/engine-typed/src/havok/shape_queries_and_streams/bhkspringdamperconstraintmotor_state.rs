use super::BhkSpringDamperConstraintMotor;
use engine_core::prelude::*;
pub(in crate::havok) fn transfer_word(
    e: &mut Engine,
    stream: u32,
    io_pointer: u32,
    function_slot: u32,
    address: u32,
) {
    let io = e.mem.u32(stream + io_pointer);
    let function = e.mem.u32(io + function_slot);
    let transferred = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        e.call(function, &args![io, address, 4u32, size, 1u32])
            .u32()
    });
    let total = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, total.wrapping_add(transferred));
}

// Typed from 00cf4600
pub fn reads_the_two_words_through_the_input_object(
    e: &mut Engine,
    this: Ptr<BhkSpringDamperConstraintMotor>,
    stream: Ptr,
) {
    e.call(0x00d8_6100, &args![stream.addr(), this.addr()])
        .u32();
    for offset in [0x14u32, 0x18] {
        transfer_word(e, stream.addr(), 0x24c, 8, this.addr() + offset);
    }
}

// Typed from 00cf4670
pub fn writes_the_two_words_through_the_output_object(
    e: &mut Engine,
    this: Ptr<BhkSpringDamperConstraintMotor>,
    stream: Ptr,
) {
    e.call(0x00d8_6160, &args![stream.addr(), this.addr()])
        .u32();
    for offset in [0x14u32, 0x18] {
        transfer_word(e, stream.addr(), 0x250, 0xc, this.addr() + offset);
    }
}
