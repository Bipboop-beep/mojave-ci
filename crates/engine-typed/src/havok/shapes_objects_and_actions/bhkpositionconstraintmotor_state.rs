use super::BhkPositionConstraintMotor;
use crate::havok::shape_queries_and_streams::bhkspringdamperconstraintmotor_state::transfer_word;
use engine_core::prelude::*;

// Typed from 00cf41c0
pub fn the_reader_reads_the_four_words_through_the_input_object(
    e: &mut Engine,
    this: Ptr<BhkPositionConstraintMotor>,
    stream: Ptr,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6100, crate::havok::axis_selection_helpers::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records_sdk::stream_transfers_hand_both_fields_to_the_streams_function(e,crate::word_as(stream.addr()),crate::word_as(this.addr())); registers stream.addr(), this.addr()).u32();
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
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6160, crate::havok::axis_selection_helpers::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records_sdk::the_second_transfer_uses_the_other_stream_slot(e,crate::word_as(stream.addr()),crate::word_as(this.addr())); registers stream.addr(), this.addr()).u32();
    for offset in [0x14u32, 0x18, 0x1c, 0x20] {
        transfer_word(e, stream.addr(), 0x250, 0xc, this.addr() + offset);
    }
}
