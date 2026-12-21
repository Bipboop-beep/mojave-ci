use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `004a4460` (`thiscall`, no stack word): the emptiness test of the list at +4 of the entry
/// (low byte of `EAX`).
const LIST_IS_EMPTY: u32 = 0x004a_4460;
/// `004ee8a0` (`thiscall`, no stack word; engine map
/// `BSSimpleList<NiPointer<BSTempEffect>>::RemoveHead`).
const LIST_REMOVE_HEAD: u32 = 0x004e_e8a0;
/// `00905330` (`thiscall`, `RET 4`; unit `fallout/ai/highprocess.cpp`): given the address of
/// the found entry.
const HAND_OVER_ENTRY: u32 = 0x0090_5330;
/// `004b08e0` (`thiscall`, `RET 4`).
const ENTRY_FINISH: u32 = 0x004b_08e0;

// Typed from 004b0aa0
/// Unnamed in the engine map (`thiscall`, `RET 8`): for a nonzero `key`, walks from `this`
/// (`00726070` gives the next object) while the object is not null, nothing is found yet and
/// `008256d0` says go on; an object whose entry (the word at the address `006815c0` gives)
/// is set and starts with `key` is the found entry. With an entry found, removes up to
/// `count` heads of its list at +4 (`004ee8a0`) while that list is not empty (`004a4460`);
/// when the list is then empty, passes the address of the found entry to `00905330` on
/// `this`, and if the entry (as `00905330` left it) is not null calls `004b08e0(1)` on it.
pub fn fn_004b0aa0(e: &mut Engine, this: Ptr, key: u32, count: u32) {
    if key == 0 {
        return;
    }
    e.with_stack(4, |e, found| {
        e.mem.set_u32(found.addr(), 0);
        let mut current = this.addr();
        while current != 0
            && e.mem.u32(found.addr()) == 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, current))
        {
            let holder = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
            let entry = e.mem.u32(holder);
            if entry != 0 && e.mem.u32(entry) == key {
                e.mem.set_u32(found.addr(), entry);
            }
            current = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, current));
        }
        let entry = e.mem.u32(found.addr());
        if entry == 0 {
            return;
        }
        let list = entry.wrapping_add(4);
        let mut removed = 0u32;
        while removed < count
            && !typed_call!(
                crate::scene::FAMILY,
                0x004a_4460,
                crate::scene::frame::list_is_empty(e, crate::word_as(list))
            )
            .into_ret()
            .bool()
        {
            typed_call!(
                crate::dispatch::FAMILY,
                0x004e_e8a0,
                crate::dispatch::decal_node::remove_head(e, crate::word_as(list))
            );
            removed = removed.wrapping_add(1);
        }
        if typed_call!(
            crate::scene::FAMILY,
            0x004a_4460,
            crate::scene::frame::list_is_empty(e, crate::word_as(list))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(this),
                    crate::word_as(found)
                )
            );
            let entry = e.mem.u32(found.addr());
            if entry != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x004b_08e0,
                    crate::forms::destroy::scalar_deleting_destructor_15(
                        e,
                        crate::word_as(entry),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    });
}

// Typed from 004b0ba0
/// Finds an object for `key` (`thiscall`, `RET 4`; `this` is the first
/// node of a list; the engine map gives it no name). The list is walked
/// (`008256d0` stops it, `006815c0` the node's entry, `00726070` the next
/// node) for the first entry whose first word is `key`. In that entry's
/// list at +4 the walk answers the first item (`00559450` of the node's
/// entry address) that is non-null and whose `00726070` answers 1; it
/// answers 0 at once when it reaches a node for which `004a4460` answers
/// true, and 0 when nothing matched.
pub fn fn_004b0ba0(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let mut found = 0u32;
    let mut node = this.addr();
    while node != 0
        && found == 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
    {
        let entry_at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(entry_at);
        if entry != 0 && e.mem.u32(entry) == key {
            found = entry;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let mut result = 0u32;
    if found == 0 {
        return result;
    }
    let mut node = found.wrapping_add(4);
    while result == 0 && node != 0 {
        if typed_call!(
            crate::scene::FAMILY,
            0x004a_4460,
            crate::scene::frame::list_is_empty(e, crate::word_as(node))
        )
        .into_ret()
        .bool()
        {
            break;
        }
        let item_at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item_at));
        if item != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item)) == 1 {
            result = item;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    result
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004b_0aa0, fn_004b0aa0(Ptr, u32, u32)),
        entry!(0x004b_0ba0, fn_004b0ba0(Ptr, u32) -> u32),
    ]
}
