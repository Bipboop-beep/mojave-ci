use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00518f00
/// `TESObjectDOOR::CanActorIgnoreLock` (overload 2, Xbox PDB; cdecl, four words: the
/// reference, the actor, two flag bytes): builds a `DoorLock` for the reference on the stack
/// (`00501d20`, 0x18 bytes: the constructor writes +0x14), asks [`tes_object_door_can_actor_ignore_lock`] with it, the
/// actor, the reference and the flags, destroys the lock (`00501e50`) and returns the
/// answer.
pub fn tes_object_door_can_actor_ignore_lock_ov2(
    e: &mut Engine,
    reference: Ptr,
    actor: Ptr,
    first_flag: u8,
    second_flag: u8,
) -> u8 {
    e.with_stack(0x18, |e, lock| {
        typed_call!(
            crate::door_lock::FAMILY,
            0x0050_1d20,
            crate::door_lock::door_lock_door_lock(
                e,
                crate::word_as(lock),
                crate::word_as(reference)
            )
        );
        let answer = typed_call!(
            crate::forms::FAMILY,
            0x0051_8e60,
            crate::forms::methods::tes_object_door_can_actor_ignore_lock(
                e,
                crate::word_as(lock),
                crate::word_as(actor),
                crate::word_as(reference),
                crate::word_as(first_flag),
                crate::word_as(second_flag)
            )
        )
        .into_ret()
        .u8();
        typed_call!(
            crate::door_lock::FAMILY,
            0x0050_1e50,
            crate::door_lock::door_lock_destructor(e, crate::word_as(lock))
        );
        answer
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0051_8f00, tes_object_door_can_actor_ignore_lock_ov2(Ptr, Ptr, u8, u8) -> u8)]
}
