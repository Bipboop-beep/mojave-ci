use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00837410
/// Frees the chain of nodes whose first is the word at `+4`: for each node
/// it takes the node's next (`+4`), clears that word, destroys and frees the
/// node (`00837480` with flag 1) and moves on; then the float at `+0`
/// becomes 0.0.
pub fn fn_00837410(e: &mut Engine, this: Ptr) {
    let head = this.addr().wrapping_add(4);
    while e.mem.u32(head) != 0 {
        let node = e.mem.u32(head);
        let next = e.mem.u32(node.wrapping_add(4));
        e.mem.set_u32(node.wrapping_add(4), 0);
        let node = e.mem.u32(head);
        if node != 0 {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0083_7480,
                crate::main_unit::destroy::scalar_deleting_destructor_70(
                    e,
                    crate::word_as(Ptr::<()>::new(node)),
                    crate::word_as(1u32)
                )
            );
        }
        e.mem.set_u32(head, next);
    }
    e.mem.set_u32(this.addr(), 0.0f32.to_bits());
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0083_7410, fn_00837410(Ptr))]
}
