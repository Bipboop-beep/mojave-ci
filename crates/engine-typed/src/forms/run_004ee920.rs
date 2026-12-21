use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The node's scalar deleting destructor (`004ee360`; `thiscall`: flags).
const NODE_DELETING_DESTRUCTOR: u32 = 0x004e_e360;
/// The `NiPointer` temporary's constructor (`00633c90`; `thiscall`: object) and destructor
/// (`0045cec0`; `thiscall`).
const POINTER_CONSTRUCTOR: u32 = 0x0063_3c90;
const POINTER_DESTRUCTOR: u32 = 0x0045_cec0;
/// The assignment `004ee920` ends with (`006e5cc0`; `thiscall` on `this`: the temporary's
/// address as the constructor answers it).
const POINTER_STORE: u32 = 0x006e_5cc0;

// Typed from 004ee920
/// Unnamed in the engine map (`thiscall`, plain `RET`): deletes the singly linked chain
/// that starts at `this + 4` (each node unlinked by clearing its next word at `+4`, then
/// its scalar deleting destructor `004ee360` with flags 1), then constructs a null
/// `NiPointer` temporary (`00633c90`), passes it to `006e5cc0` on `this` and destroys it
/// (`0045cec0`).
pub fn fn_004ee920(e: &mut Engine, this: Ptr) {
    let head = this.addr() + 4;
    while e.mem.u32(head) != 0 {
        let node = e.mem.u32(head);
        let next = e.mem.u32(node + 4);
        e.mem.set_u32(node + 4, 0);
        let node = e.mem.u32(head);
        if node != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x004e_e360,
                crate::dispatch::decal_node::free_list(
                    e,
                    crate::word_as(node),
                    crate::word_as(1u32)
                )
            );
        }
        e.mem.set_u32(head, next);
    }
    e.with_stack(4, |e, temporary| {
        let built = typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(temporary),
                crate::word_as(0u32)
            )
        )
        .addr();
        typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(e, crate::word_as(this), crate::word_as(built))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(temporary))
        );
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x004e_e920, fn_004ee920(Ptr))]
}
