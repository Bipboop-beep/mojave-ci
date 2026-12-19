//! `bhkVelocityConstraintMotor`: its RTTI, the two stream functions that move its three fields
//! through the stream's file object, and its viewer strings. The base-class stream functions
//! run first, then each field is transferred, and the file's byte counter grows by what was
//! transferred.

use super::bshavok::{add_viewer_string, enter_scope, leave_scope, stream_transfer};
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The base-class functions the two stream functions run first (cdecl `(stream, motor)`).
/// The viewer string of a type description (`00a7d330`, one word) and the global holding the
/// type description word it is given.
const VIEWER_TYPE: u32 = 0x0126_8738;

// Typed from 00cf43f0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    0x0126_8738
}

// Typed from 00cf4400
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6100, crate::havok::axis_selection_helpers::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records_sdk::stream_transfers_hand_both_fields_to_the_streams_function(e,crate::word_as(stream),crate::word_as(me)));
    for (field, size) in [(0x14, 4), (0x18, 4), (0x1c, 1)] {
        let file = e.mem.u32(stream + 0x24c);
        stream_transfer(e, file, 8, me + field, size, Some(size), 1);
    }
}

// Typed from 00cf4490
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6160, crate::havok::axis_selection_helpers::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records_sdk::the_second_transfer_uses_the_other_stream_slot(e,crate::word_as(stream),crate::word_as(me)));
    for (field, size) in [(0x14, 4), (0x18, 4), (0x1c, 1)] {
        let file = e.mem.u32(stream + 0x250);
        stream_transfer(e, file, 0xc, me + field, size, Some(size), 1);
    }
}

// Typed from 00cf4520
pub fn get_viewer_strings(e: &mut Engine, _this: u32, list: u32) {
    let old = enter_scope(e);
    let description = e.global::<u32>(VIEWER_TYPE);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(description)); registers description).u32();
    add_viewer_string(e, list, text);
    leave_scope(e, old);
}
