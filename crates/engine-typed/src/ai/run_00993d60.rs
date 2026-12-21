use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `operator new` (`00401000`, `cdecl`, one word: the size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `006a7ad0` (unnamed, `navmeshsearch.cpp` per the engine map): `thiscall`, one index
/// word (`RET 4`); returns the address of that element (it forwards to `00877a30`).
const ARRAY_ELEMENT: u32 = 0x006a_7ad0;
/// `00994a90` (unnamed, `run_009948f0`): `thiscall`, the key of a plan node.
const NODE_KEY: u32 = 0x0099_4a90;
/// `009942d0` (unnamed, `run_009942d0`): `thiscall`, one word (`RET 4`); orders the steps.
const ORDER_STEPS: u32 = 0x0099_42d0;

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

/// The plan's step `index` (`pPlanSteps[index]`).
fn step(e: &Engine, this: Ptr, index: u32) -> u32 {
    let steps = e.mem.u32(this.addr());
    e.mem.u32(steps.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00993db0
/// Unnamed in the engine map (`thiscall`, `RET 0x14`): builds the plan from a search
/// result. Sets the current step to 0, `+0xc` to `goal`, `+0x10` to -1 and `+0x14` to
/// `controller`; allocates one step per element of `links` (`fn_00993fd0` with
/// `0044ddc0`'s count) and fills step `i` from link `length - 1 - i` (its action, and its
/// desired value as `+0xc`) and node `length - i` of `nodes` (its key, `00994a90`, as
/// `+8`), clearing the parent; a link location (`+0xc`, through `00559450`) other than -1
/// becomes `+0x10`. Then each step's parent is the first step whose key is the key of its
/// link's parent node (`+4`), and `009942d0` orders the steps with `order_argument`.
/// Returns `this`.
pub fn fn_00993db0(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    goal: u32,
    nodes: u32,
    links: u32,
    order_argument: u32,
) -> Ptr {
    let p = this.addr();
    e.mem.set_u32(p + 0x8, 0);
    e.mem.set_u32(p + 0xc, goal);
    e.mem.set_u32(p + 0x10, 0xffff_ffff);
    e.mem.set_u32(p + 0x14, controller);
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, links));
    typed_call!(
        crate::ai::FAMILY,
        0x0099_3fd0,
        crate::ai::run_00993d60::fn_00993fd0(e, crate::word_as(this), crate::word_as(count))
    );

    let mut index = 0u32;
    while index < e.mem.u32(p + 0x4) {
        let length = e.mem.u32(p + 0x4);
        let link_slot = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(
                e,
                crate::word_as(links),
                crate::word_as(length.wrapping_sub(index).wrapping_sub(1))
            )
        )
        .into_ret()
        .u32();
        let link = e.mem.u32(link_slot);
        let length = e.mem.u32(p + 0x4);
        let node_slot = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(
                e,
                crate::word_as(nodes),
                crate::word_as(length.wrapping_sub(index))
            )
        )
        .into_ret()
        .u32();
        let node = e.mem.u32(node_slot);
        let action = e.mem.u32(link);
        let target = step(e, this, index);
        e.mem.set_u32(target, action);
        let desired_value = e.mem.u32(link + 0x8);
        let target = step(e, this, index);
        e.mem.set_u32(target + 0xc, desired_value);
        let key = typed_call!(
            crate::ai::FAMILY,
            0x0099_4a90,
            crate::ai::run_009948f0::fn_00994a90(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        let target = step(e, this, index);
        e.mem.set_u32(target + 0x8, key);
        let target = step(e, this, index);
        e.mem.set_u32(target + 0x4, 0);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, link + 0xc)) != 0xffff_ffff {
            let location = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, link + 0xc));
            e.mem.set_u32(p + 0x10, location);
        }
        index = index.wrapping_add(1);
    }

    let mut index = 0u32;
    while index < e.mem.u32(p + 0x4) {
        let length = e.mem.u32(p + 0x4);
        let link_slot = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(
                e,
                crate::word_as(links),
                crate::word_as(length.wrapping_sub(index).wrapping_sub(1))
            )
        )
        .into_ret()
        .u32();
        let link = e.mem.u32(link_slot);
        let parent_node = e.mem.u32(link + 0x4);
        let key = typed_call!(
            crate::ai::FAMILY,
            0x0099_4a90,
            crate::ai::run_009948f0::fn_00994a90(e, crate::word_as(parent_node))
        )
        .into_ret()
        .u32();
        let mut other = 0u32;
        while other < e.mem.u32(p + 0x4) {
            let candidate = step(e, this, other);
            if e.mem.u32(candidate + 0x8) == key {
                let target = step(e, this, index);
                e.mem.set_u32(target + 0x4, candidate);
                break;
            }
            other = other.wrapping_add(1);
        }
        index = index.wrapping_add(1);
    }

    typed_call!(
        crate::ai::FAMILY,
        0x0099_42d0,
        crate::ai::combat_behavior::invoke_offset(
            e,
            crate::word_as(this),
            crate::word_as(order_argument)
        )
    );
    this
}

// Typed from 00993fd0
/// Unnamed in the engine map (`thiscall`, `RET 4`): sets the length (`+4`) to `count`,
/// allocates the step array (`count * 4` bytes, `0xffffffff` on overflow) into `+0` and
/// one 0x10-byte step for each element.
pub fn fn_00993fd0(e: &mut Engine, this: Ptr, count: u32) {
    let p = this.addr();
    e.mem.set_u32(p + 0x4, count);
    let size = array_bytes(e.mem.u32(p + 0x4));
    let steps = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    e.mem.set_u32(p, steps);
    let mut index = 0u32;
    while index < e.mem.u32(p + 0x4) {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))
        )
        .into_ret()
        .u32();
        let steps = e.mem.u32(p);
        e.mem
            .set_u32(steps.wrapping_add(index.wrapping_mul(4)), block);
        index = index.wrapping_add(1);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0099_3db0, fn_00993db0(Ptr, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x0099_3fd0, fn_00993fd0(Ptr, u32)),
    ]
}
