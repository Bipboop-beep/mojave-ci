use crate::havok::physics_context::hkpphysicscontext_listener::find_word;
use crate::havok::physics_context::hkpphysicscontext_listener::remove_word_swap_last;
use engine_core::prelude::*;

// Typed from 00cd2210
pub fn a_listener_is_removed_by_moving_the_last_one_into_its_place(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    let array = this.addr() + 0x84;
    if let Some(index) = find_word(e, array, listener) {
        remove_word_swap_last(e, array, index);
    }
}
