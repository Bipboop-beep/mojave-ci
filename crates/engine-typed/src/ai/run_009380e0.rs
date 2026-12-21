use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `0043b480` (unnamed in the engine map): `thiscall`; the number of children of a container.
const CONTAINER_COUNT: u32 = 0x0043_b480;
/// `0043b4a0` (unnamed in the engine map): `thiscall`, `RET 4`; the child at an index.
const CONTAINER_ITEM: u32 = 0x0043_b4a0;
/// The virtual slot (byte offset) that answers the object's container, or null.
const SLOT_CONTAINER: u32 = 0x0c;

// Typed from 009380e0
/// Unnamed in the engine map. `cdecl`, one stack word: for a non-null object, sets the mask
/// `0x8000000` on it (`00938160` with 1) and then does the same, recursively, to every non-null
/// child of the container its virtual slot +0xc answers (the count is read again on every
/// iteration, and the slot is called a second time to get the container, as the exe does).
pub fn fn_009380e0(e: &mut Engine, object: Ptr) {
    if object.is_null() {
        return;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0093_8160,
        crate::dispatch::forward::forward_set_or_clear_flag_mask(
            e,
            crate::word_as(object),
            crate::word_as(1u8)
        )
    );
    if e.vcall(object.addr(), SLOT_CONTAINER, &args![]).u32() == 0 {
        return;
    }
    let container = e.vcall(object.addr(), SLOT_CONTAINER, &args![]).u32();
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, crate::word_as(container))
        )
        .into_ret()
        .u32()
    {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(container), crate::word_as(index))
        )
        .addr();
        if child != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0093_80e0,
                crate::ai::run_009380e0::fn_009380e0(e, crate::word_as(Ptr::<()>::new(child)))
            );
        }
        index = index.wrapping_add(1);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0093_80e0, fn_009380e0(Ptr))]
}
