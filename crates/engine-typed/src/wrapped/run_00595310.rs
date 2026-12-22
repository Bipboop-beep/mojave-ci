use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00595560
/// Picks one entry of a list at random and moves it to the end.
pub fn fn_00595560(e: &mut Engine, _this: Ptr, list: Ptr) -> u32 {
    let mut node = list.addr();
    if node == 0 {
        return 0;
    }
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    if e.mem.u32(slot) == 0 {
        return 0;
    }
    e.with_stack(4, |e, picked| {
        e.mem.set_u32(picked.addr(), 0);
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(slot) == 0 {
                break;
            }
            let roll = typed_call!(
                crate::ai::FAMILY,
                0x0094_4460,
                crate::ai::operations::playercharacter_query_in_order(
                    e,
                    crate::word_as(0u32),
                    crate::word_as(4u32)
                )
            )
            .into_ret()
            .u32();
            if roll == 0 || e.mem.u32(picked.addr()) == 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let item = e.mem.u32(slot);
                e.mem.set_u32(picked.addr(), item);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        if e.mem.u32(picked.addr()) != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(list),
                    crate::word_as(picked)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(
                    e,
                    crate::word_as(list),
                    crate::word_as(picked)
                )
            );
        }
        e.mem.u32(picked.addr())
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0059_5560, fn_00595560(Ptr, Ptr) -> u32)]
}
