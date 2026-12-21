use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The `TES` singleton pointer (`ECX` of `005f36f0` and `00457050`).
const TES_POINTER: u32 = 0x011d_ea10;
/// `005f36f0` (`thiscall`, no stack word; the engine map's
/// `ActorMover::GetPreferredMoveMode` is folded code): `TES`'s interior
/// cell, or null.
const INTERIOR_CELL: u32 = 0x005f_36f0;
/// The object `0043d4d0` is asked on (its answer points at the grid size).
const GRID_SETTING: u32 = 0x011c_63cc;
/// `0043d4d0` (`thiscall`, no stack word).
const GRID_SIZE: u32 = 0x0043_d4d0;
/// `00457050` (`thiscall`, `RET 8`: x, y): the address of the loaded cell
/// slot at grid position (x, y).
const CELL_AT: u32 = 0x0045_7050;
/// `TESObjectCELL::Get3D` (engine map, `00545cb0`, `thiscall`).
const CELL_3D: u32 = 0x0054_5cb0;
/// `004aa3a0` (`thiscall`, `RET 0xc`: the cell's 3D, the cell, the flag).
const PROCESS_CELL: u32 = 0x004a_a3a0;

// Typed from 004aabb0
/// Runs `004aa3a0` on the loaded cells (`thiscall`, `RET 4`, a byte flag;
/// the engine map gives it no name): with the cell's 3D (`00545cb0`), the
/// cell and the zero-extended flag. In an interior (`005f36f0` on `TES`)
/// only that cell; otherwise every non-empty slot of the grid (`00457050`)
/// from `size / 2 - 2` to `size / 2 + 2` in both coordinates (`size` the
/// word `0043d4d0` points at; unsigned bounds, x outer).
pub fn fn_004aabb0(e: &mut Engine, this: Ptr, flag: u32) {
    let flag = u32::from(flag as u8);
    let tes = e.mem.u32(TES_POINTER);
    if typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(tes))
    )
    .into_ret()
    .u32()
        != 0
    {
        let tes = e.mem.u32(TES_POINTER);
        let cell = typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(tes))
        )
        .into_ret()
        .u32();
        let cell_3d = typed_call!(
            crate::multibound::FAMILY,
            0x0054_5cb0,
            crate::multibound::getters::cell_3d(e, crate::word_as(cell))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x004a_a3a0,
            crate::forms::operations::update(
                e,
                crate::word_as(this),
                crate::word_as(cell_3d),
                crate::word_as(cell),
                crate::word_as(flag)
            )
        );
        return;
    }
    let size_at = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(GRID_SETTING))
    )
    .into_ret()
    .u32();
    let half = e.mem.u32(size_at) >> 1;
    let low = half.wrapping_sub(2);
    let high = half.wrapping_add(2);
    let mut x = low;
    while x <= high {
        let mut y = low;
        while y <= high {
            let tes = e.mem.u32(TES_POINTER);
            let slot = typed_call!(
                crate::game_update::FAMILY,
                0x0045_7050,
                crate::game_update::tes_helpers::grid_cell(
                    e,
                    crate::word_as(tes),
                    crate::word_as(x),
                    crate::word_as(y)
                )
            )
            .into_ret()
            .u32();
            let cell = e.mem.u32(slot);
            if cell != 0 {
                let cell_3d = typed_call!(
                    crate::multibound::FAMILY,
                    0x0054_5cb0,
                    crate::multibound::getters::cell_3d(e, crate::word_as(cell))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x004a_a3a0,
                    crate::forms::operations::update(
                        e,
                        crate::word_as(this),
                        crate::word_as(cell_3d),
                        crate::word_as(cell),
                        crate::word_as(flag)
                    )
                );
            }
            y = y.wrapping_add(1);
        }
        x = x.wrapping_add(1);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x004a_abb0, fn_004aabb0(Ptr, u32))]
}
