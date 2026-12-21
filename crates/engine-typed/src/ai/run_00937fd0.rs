use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `0066e920` (`cdecl`, one word): the actor value's info record (0 outside
/// `0..0x4d`).
const ACTOR_VALUE_INFO: u32 = 0x0066_e920;
/// The slot table (0x4D words, one per actor value), its slot count and the
/// byte that says it is built.
const FAST_SLOT_INDEX: u32 = 0x011e_0618;
const FAST_SLOT_COUNT: u32 = 0x011e_0750;
const FAST_SLOTS_BUILT: u32 = 0x011e_074c;
/// The number of actor values.
const ACTOR_VALUE_COUNT: i32 = 0x4d;

// Typed from 00937fd0
/// Unnamed in the engine map (no arguments): builds, once, the table at
/// `011e0618` that gives each of the 0x4D actor values whose info record
/// (`0066e920`) has bit 0 of its word at +0x44 set the next slot number
/// (0, 1, ...), and every other value 0x4D; the slot count goes to
/// `011e0750` and the built flag at `011e074c` is set.
pub fn fn_00937fd0(e: &mut Engine) {
    if e.mem.u8(FAST_SLOTS_BUILT) != 0 {
        return;
    }
    let mut slots = 0i32;
    for index in 0..ACTOR_VALUE_COUNT {
        let info = typed_call!(
            crate::forms::FAMILY,
            0x0066_e920,
            crate::forms::component_queries::actor_value_info_by_index(e, crate::word_as(index))
        )
        .into_ret()
        .u32();
        let at = FAST_SLOT_INDEX.wrapping_add((index as u32).wrapping_mul(4));
        if info != 0 && e.mem.u32(info + 0x44) & 1 != 0 {
            e.mem.set_u32(at, slots as u32);
            slots += 1;
        } else {
            e.mem.set_u32(at, ACTOR_VALUE_COUNT as u32);
        }
    }
    e.mem.set_u32(FAST_SLOT_COUNT, slots as u32);
    e.mem.set_u8(FAST_SLOTS_BUILT, 1);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0093_7fd0, fn_00937fd0())]
}
