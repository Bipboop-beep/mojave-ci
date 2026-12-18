use super::BhkPositionConstraintMotor;
use crate::havok::shape_queries_and_streams::bhkspringdamperconstraintmotor_state::transfer_word;
use engine_core::prelude::*;

// Typed from 00cf41c0
pub fn the_reader_reads_the_four_words_through_the_input_object(
    e: &mut Engine,
    this: Ptr<BhkPositionConstraintMotor>,
    stream: Ptr,
) {
    e.call(0x00d8_6100, &args![stream.addr(), this.addr()])
        .u32();
    for offset in [0x14u32, 0x18, 0x1c, 0x20] {
        transfer_word(e, stream.addr(), 0x24c, 8, this.addr() + offset);
    }
}

// Typed from 00cf4260
pub fn the_writer_writes_the_four_words_through_the_output_object(
    e: &mut Engine,
    this: Ptr<BhkPositionConstraintMotor>,
    stream: Ptr,
) {
    e.call(0x00d8_6160, &args![stream.addr(), this.addr()])
        .u32();
    for offset in [0x14u32, 0x18, 0x1c, 0x20] {
        transfer_word(e, stream.addr(), 0x250, 0xc, this.addr() + offset);
    }
}
