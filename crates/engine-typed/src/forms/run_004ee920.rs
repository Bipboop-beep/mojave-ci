use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 004ee920
/// Unnamed in the engine map.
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
