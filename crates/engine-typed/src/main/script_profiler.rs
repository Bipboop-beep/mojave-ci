//! The script profiler's list of scripts: `NiTPointerListBase::RemoveAll` (`004ed900`).

use engine_core::prelude::*;
use engine_core::{entry, typed_call, AbiFn};

// Typed from 004ed900
/// Empties a pointer list: each node freed after its next was read, then count, head and tail
/// zeroed.
pub fn ni_t_pointer_list_base_remove_all(e: &mut Engine, this: Ptr) {
    let mut node = e.mem.u32(this.addr());
    while node != 0 {
        let current = node;
        node = e.mem.u32(node);
        typed_call!(
            crate::forms::FAMILY,
            0x004a_49e0,
            crate::forms::methods::update_list_free_node(
                e,
                crate::word_as(this),
                crate::word_as(current)
            )
        );
    }
    e.mem.set_u32(this.addr() + 8, 0);
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + 4, 0);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x004e_d900, ni_t_pointer_list_base_remove_all(Ptr))]
}
