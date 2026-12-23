use engine_core::prelude::*;
use crate::havok::axis_selection_helpers::support_96_picks_slot_8_for_a_set_flag_and_slot_4_otherwise_sdk::queue_or_notify;

// Typed from 00d87f60
pub fn queued_operation_or_direct_notification_depends_on_the_worlds_word(
    e: &mut Engine,
    this: Ptr,
    request: u32,
) {
    queue_or_notify(e, this.addr(), request, 0);
}
