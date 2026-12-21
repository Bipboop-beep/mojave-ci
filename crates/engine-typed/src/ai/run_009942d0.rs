use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `operator new` (`00401000`, `cdecl`, one word: the size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `operator delete` (`00401030`, `cdecl`, one word: the block).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `00401460` (unnamed, `cdecl`: destination, source, size): forwards to `00ec44d0`.
const MOVE_BYTES: u32 = 0x0040_1460;
/// `00994270` (`CombatPlan::GetIndexForStep`, Xbox PDB): `thiscall`, one word (`RET 4`).
const GET_INDEX_FOR_STEP: u32 = 0x0099_4270;
/// `007d6bb0` (unnamed): `thiscall`, returns `this + 0x14` (an action's first list node).
const LIST_AT_0X14: u32 = 0x007d_6bb0;
/// `0048d150` (unnamed): `thiscall`, an action's second list (its first node).
const SECOND_LIST: u32 = 0x0048_d150;
/// `0062d990` (unnamed): `thiscall`, the next list node.
const NODE_NEXT: u32 = 0x0062_d990;
/// `00994250` (unnamed, `run_00993d60`): `thiscall`, one word (`RET 4`); whether an
/// action's word at `+0x28` has a bit of the mask.
const ACTION_HAS_FLAG: u32 = 0x0099_4250;

/// The plan's step `index` (`pPlanSteps[index]`).
fn step(e: &Engine, this: Ptr, index: u32) -> u32 {
    let steps = e.mem.u32(this.addr());
    e.mem.u32(steps.wrapping_add(index.wrapping_mul(4)))
}

/// The address of the plan's step slot `index` (`&pPlanSteps[index]`).
fn slot(e: &Engine, this: Ptr, index: u32) -> u32 {
    e.mem.u32(this.addr()).wrapping_add(index.wrapping_mul(4))
}

/// `count * 4` as the code computes an array size: `0xffffffff` when the product
/// overflows (`MUL`, `SETO`, `NEG`, `OR`).
fn array_bytes(count: u32) -> u32 {
    let (bytes, overflow) = count.overflowing_mul(4);
    if overflow {
        u32::MAX
    } else {
        bytes
    }
}

/// Whether a list node exists and holds an item (`node != 0 && *006815c0(node) != 0`).
fn has_item(e: &mut Engine, node: u32) -> bool {
    if node == 0 {
        return false;
    }
    let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(item_slot) != 0
}

/// The item of a list node (`*006815c0(node)`).
fn item(e: &mut Engine, node: u32) -> u32 {
    let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(item_slot)
}

// Typed from 00994350
/// Unnamed in the engine map (`thiscall`, `RET 0x10`): checks step `index` (with `action`
/// and `value`) against every later step. For a later step whose action is `action`
/// itself, or one whose list at `+0x14` (`007d6bb0`) has, for each of `action`'s items,
/// an item with the same first word (`00559450`), the step is moved: when it has no parent
/// or its parent's index (`00994270`) is before the later step, the function returns true;
/// otherwise the steps from `index + 1` up to the parent are moved down one place and the
/// step goes just before its parent (returns false). For any other later step, each item
/// of `action`'s list is matched against the later action's second list (`0048d150`):
/// for a pair with the same first word, both items' values (`00726070`, resolved by
/// `fn_009947f0` on `context` with `value` and the later step's value as defaults) are
/// compared; when the later one is not -1 and differs, either the step is moved after
/// the later step (or before its parent, when it has one; not when that is not after
/// `index`), or, when the later action has flag 1 (`00994250`), the step's parent chain
/// reaches the later step, or the move is not possible, a new step is inserted before the
/// later step (`action`, the later value, key 0, parent the step after it; the array is
/// reallocated one longer). Both return false. Returns true when no later step matters.
pub fn fn_00994350(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    action: u32,
    value: u32,
    context: u32,
) -> bool {
    let p = this.addr();
    let mut later = index.wrapping_add(1);
    while later < e.mem.u32(p + 0x4) {
        let later_action = e.mem.u32(step(e, this, later));
        let later_value = e.mem.u32(step(e, this, later) + 0xc);
        let mut same = true;
        if later_action != action {
            let mut node = typed_call!(
                crate::scene::FAMILY,
                0x007d_6bb0,
                crate::scene::frame::member_at_14(e, crate::word_as(action))
            )
            .addr();
            while has_item(e, node) {
                let mut found = false;
                let wanted = item(e, node);
                let mut other = typed_call!(
                    crate::scene::FAMILY,
                    0x007d_6bb0,
                    crate::scene::frame::member_at_14(e, crate::word_as(later_action))
                )
                .addr();
                while has_item(e, other) {
                    let candidate = item(e, other);
                    let wanted_word =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, wanted));
                    if wanted_word
                        == typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, candidate))
                    {
                        found = true;
                        break;
                    }
                    other = engine_core::typed_call!(
                        crate::env::FAMILY,
                        0x0062_d990,
                        crate::env::trap::next_trigger(e, crate::word_as(other))
                    );
                }
                if !found {
                    same = false;
                    break;
                }
                node = engine_core::typed_call!(
                    crate::env::FAMILY,
                    0x0062_d990,
                    crate::env::trap::next_trigger(e, crate::word_as(node))
                );
            }
        }

        if same {
            let parent = e.mem.u32(step(e, this, index) + 0x4);
            if parent == 0 {
                return true;
            }
            let parent_index = typed_call!(
                crate::ai::FAMILY,
                0x0099_4270,
                crate::ai::combat_behavior::combat_plan_get_index_for_step(
                    e,
                    crate::word_as(this),
                    crate::word_as(parent)
                )
            )
            .into_ret()
            .u32();
            if parent_index < later {
                return true;
            }
            let moved = step(e, this, index);
            let size = parent_index
                .wrapping_sub(1)
                .wrapping_sub(index)
                .wrapping_shl(2);
            let source = e
                .mem
                .u32(p)
                .wrapping_add(index.wrapping_mul(4))
                .wrapping_add(4);
            let destination = slot(e, this, index);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(destination),
                    crate::word_as(source),
                    crate::word_as(size)
                )
            );
            let target = e
                .mem
                .u32(p)
                .wrapping_add(parent_index.wrapping_mul(4))
                .wrapping_sub(4);
            e.mem.set_u32(target, moved);
            return false;
        }

        let mut node = typed_call!(
            crate::scene::FAMILY,
            0x007d_6bb0,
            crate::scene::frame::member_at_14(e, crate::word_as(action))
        )
        .addr();
        while has_item(e, node) {
            let wanted = item(e, node);
            let wanted_value = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, wanted));
            let first = typed_call!(
                crate::ai::FAMILY,
                0x0099_47f0,
                crate::ai::components::query_resolve_value(
                    e,
                    crate::word_as(Ptr::<()>::new(context)),
                    crate::word_as(wanted_value as i32),
                    crate::word_as(value as i32)
                )
            )
            .into_ret()
            .i32();
            let mut other = typed_call!(
                crate::animation::FAMILY,
                0x0048_d150,
                crate::animation::transform::rotate_of(e, crate::word_as(later_action))
            )
            .addr();
            while has_item(e, other) {
                let candidate = item(e, other);
                let wanted_word =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, wanted));
                if wanted_word
                    == typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, candidate))
                {
                    let candidate_value =
                        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, candidate));
                    let second = typed_call!(
                        crate::ai::FAMILY,
                        0x0099_47f0,
                        crate::ai::components::query_resolve_value(
                            e,
                            crate::word_as(Ptr::<()>::new(context)),
                            crate::word_as(candidate_value as i32),
                            crate::word_as(later_value as i32)
                        )
                    )
                    .into_ret()
                    .i32();
                    if second != -1 && first != second {
                        let mut insert = false;
                        if typed_call!(
                            crate::ai::FAMILY,
                            0x0099_4250,
                            crate::ai::methods::get_offset_5(
                                e,
                                crate::word_as(later_action),
                                crate::word_as(1u32)
                            )
                        )
                        .into_ret()
                        .u8()
                            != 0
                        {
                            insert = true;
                        } else {
                            let mut ancestor = e.mem.u32(step(e, this, index) + 0x4);
                            while ancestor != 0 {
                                if ancestor == step(e, this, later) {
                                    insert = true;
                                    break;
                                }
                                ancestor = e.mem.u32(ancestor + 0x4);
                            }
                        }
                        if !insert {
                            let moved = step(e, this, index);
                            let mut target = later;
                            let parent = e.mem.u32(step(e, this, index) + 0x4);
                            if parent != 0 {
                                target = typed_call!(
                                    crate::ai::FAMILY,
                                    0x0099_4270,
                                    crate::ai::combat_behavior::combat_plan_get_index_for_step(
                                        e,
                                        crate::word_as(this),
                                        crate::word_as(parent)
                                    )
                                )
                                .into_ret()
                                .u32()
                                .wrapping_sub(1);
                            }
                            if target > index {
                                let size = target.wrapping_sub(index).wrapping_shl(2);
                                let source = e
                                    .mem
                                    .u32(p)
                                    .wrapping_add(index.wrapping_mul(4))
                                    .wrapping_add(4);
                                let destination = slot(e, this, index);
                                typed_call!(
                                    crate::crt::FAMILY,
                                    0x0040_1460,
                                    crate::crt::mem::memcpy_wrapper(
                                        e,
                                        crate::word_as(destination),
                                        crate::word_as(source),
                                        crate::word_as(size)
                                    )
                                );
                                let target_slot = slot(e, this, target);
                                e.mem.set_u32(target_slot, moved);
                            } else {
                                insert = true;
                            }
                        }
                        if insert {
                            let old_length = e.mem.u32(p + 0x4);
                            let old_steps = e.mem.u32(p);
                            e.mem.set_u32(p + 0x4, old_length.wrapping_add(1));
                            let size = array_bytes(e.mem.u32(p + 0x4));
                            let steps = typed_call!(
                                crate::crt::FAMILY,
                                0x0040_1000,
                                crate::crt::crt_a::operator_new(e, crate::word_as(size))
                            )
                            .into_ret()
                            .u32();
                            e.mem.set_u32(p, steps);
                            let steps = e.mem.u32(p);
                            typed_call!(
                                crate::crt::FAMILY,
                                0x0040_1460,
                                crate::crt::mem::memcpy_wrapper(
                                    e,
                                    crate::word_as(steps),
                                    crate::word_as(old_steps),
                                    crate::word_as(later.wrapping_shl(2))
                                )
                            );
                            let size = old_length.wrapping_sub(later).wrapping_shl(2);
                            let source = old_steps.wrapping_add(later.wrapping_mul(4));
                            let destination = e
                                .mem
                                .u32(p)
                                .wrapping_add(later.wrapping_mul(4))
                                .wrapping_add(4);
                            typed_call!(
                                crate::crt::FAMILY,
                                0x0040_1460,
                                crate::crt::mem::memcpy_wrapper(
                                    e,
                                    crate::word_as(destination),
                                    crate::word_as(source),
                                    crate::word_as(size)
                                )
                            );
                            let block = typed_call!(
                                crate::crt::FAMILY,
                                0x0040_1000,
                                crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))
                            )
                            .into_ret()
                            .u32();
                            let later_slot = slot(e, this, later);
                            e.mem.set_u32(later_slot, block);
                            let new_step = step(e, this, later);
                            e.mem.set_u32(new_step, action);
                            let new_step = step(e, this, later);
                            e.mem.set_u32(new_step + 0xc, second as u32);
                            let new_step = step(e, this, later);
                            e.mem.set_u32(new_step + 0x8, 0);
                            let following = e.mem.u32(
                                e.mem
                                    .u32(p)
                                    .wrapping_add(later.wrapping_mul(4))
                                    .wrapping_add(4),
                            );
                            let new_step = step(e, this, later);
                            e.mem.set_u32(new_step + 0x4, following);
                            typed_call!(
                                crate::draw_f::FAMILY,
                                0x0040_1030,
                                crate::draw_f::memory::operator_delete(
                                    e,
                                    crate::word_as(old_steps)
                                )
                            );
                        }
                        return false;
                    }
                }
                other = engine_core::typed_call!(
                    crate::env::FAMILY,
                    0x0062_d990,
                    crate::env::trap::next_trigger(e, crate::word_as(other))
                );
            }
            node = engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_d990,
                crate::env::trap::next_trigger(e, crate::word_as(node))
            );
        }
        later = later.wrapping_add(1);
    }
    true
}

// Typed from 00994830
/// Unnamed in the engine map (`cdecl`, one word): whether `value` (signed) is in
/// `-0xffea..-0xffe7` (`0xffff0016`, `0xffff0017`, `0xffff0018`).
pub fn fn_00994830(_e: &mut Engine, value: i32) -> bool {
    (-0xffea..-0xffe7).contains(&value)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0099_4350, fn_00994350(Ptr, u32, u32, u32, u32) -> bool),
        entry!(0x0099_4830, fn_00994830(i32) -> bool),
    ]
}
