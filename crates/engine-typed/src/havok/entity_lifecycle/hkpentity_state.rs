use super::hkpentity_dispatch::small_array_remove;
use super::hkpentity_sdk::extended_listeners;
use super::hkpentity_sdk::small_array_add;
use engine_core::prelude::*;
const ENTITY_EXTENDED_LISTENERS: u32 = 0x214;

// Typed from 00c9c0f0
pub fn listener_removal_nulls_the_first_match_or_the_element_before_the_data(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    let block = e.mem.u32(this.addr() + ENTITY_EXTENDED_LISTENERS);
    small_array_remove(e, block, listener);
}

// Typed from 00c9c700
pub fn listener_arrays_reuse_null_entries_and_grow_when_full(
    e: &mut Engine,
    this: Ptr,
    listener: u32,
) {
    let block = extended_listeners(e, this.addr());
    small_array_add(e, block, listener);
}
