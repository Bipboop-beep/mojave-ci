use crate::ai::run_00979510::drain;
use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `CombatGoal`'s vtable (`0108d440`, named by its RTTI locator).
const COMBAT_GOAL_VTABLE: u32 = 0x0108_d440;
/// Removes the head of a list (`0063f7b0`, `thiscall`).
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// The list destructor (`007b9000`, `thiscall`).
const LIST_DESTRUCT: u32 = 0x007b_9000;
/// `operator delete` (`00401030`, `cdecl(block)`).
const OPERATOR_DELETE: u32 = 0x0040_1030;

// Typed from 00984290
/// `CombatGoal` destructor body: frees every entry of the lists at +0x04 and +0x0C, then destroys
/// the lists.
pub fn fn_00984290(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, COMBAT_GOAL_VTABLE);
    drain(e, base.wrapping_add(4));
    drain(e, base.wrapping_add(0xc));
    typed_call!(
        crate::interface::FAMILY,
        0x007b_9000,
        crate::interface::roulette_menu::fn_007b9000(e, crate::word_as(base.wrapping_add(0xc)))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007b_9000,
        crate::interface::roulette_menu::fn_007b9000(e, crate::word_as(base.wrapping_add(4)))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0098_4290, fn_00984290(Ptr))]
}
