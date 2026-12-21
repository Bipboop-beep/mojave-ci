use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `GridCellArray` (Xbox PDB), 0x28 bytes (`GridArray` is the first 0x10).
    pub struct GridCellArray: 0x28 {
        /// The vtable (`01020698`).
        0x00 vfptr: u32,
        /// `GridArray::iCenterX` (Xbox PDB).
        0x04 iCenterX: i32,
        /// `GridArray::iCenterY` (Xbox PDB).
        0x08 iCenterY: i32,
        /// `GridArray::iDimension` (Xbox PDB).
        0x0C iDimension: u32,
        /// `pGridCellA` (Xbox PDB): the cell slots, `dimension * dimension`
        /// pointers.
        0x10 pGridCellA: Ptr,
        /// `WorldCenter.x` (Xbox PDB: `NiPoint3`).
        0x14 WorldCenterX: f32,
        /// `WorldCenter.y`.
        0x18 WorldCenterY: f32,
        /// `WorldCenter.z`.
        0x1C WorldCenterZ: f32,
        /// `bLandAttached` (Xbox PDB).
        0x20 bLandAttached: bool,
        /// `spTexRendered` (Xbox PDB): `NiPointer<BSRenderedTexture>`.
        0x24 spTexRendered: Ptr,
    }
}

/// Vtable offset of the virtual `ClearItem` (`GridCellArray::ClearItem`).
const SLOT_CLEAR_ITEM: u32 = 0x1c;

/// The cell pointer stored in the slot at `slot`.
fn cell_in(e: &Engine, slot: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(slot.addr()))
}

fn get_slot(e: &mut Engine, this: Ptr<GridCellArray>, x: u32, y: u32) -> Ptr {
    typed_call!(
        crate::multibound::FAMILY,
        0x004b_a490,
        crate::multibound::getters::grid_cell(
            e,
            crate::word_as(this),
            crate::word_as(x),
            crate::word_as(y)
        )
    )
    .into_ret()
    .ptr()
}

// Typed from 004ba6b0
/// `GridCellArray::Detach` (Xbox PDB): when slot `(x, y)` holds a cell,
/// detaches it (`TESObjectCELL::Detach(1)`) and clears the slot through the
/// virtual `ClearItem`.
///
/// With the "cell borders in steps" row (`tes::grid_steps_finish`) the cells a shift left pending (load state 5,
/// never attached) come up first: `TESObjectCELL::Detach` takes state 5 as well as 6, so without that a door or a
/// `coc` to an unloaded place right after a border (`004539a0`'s `GridArray::DetachAll`) would detach a cell whose
/// attach never ran, and xNVSE's OnCellDetach would come without its OnCellAttach.
pub fn grid_cell_array_detach(e: &mut Engine, this: Ptr<GridCellArray>, x: u32, y: u32) {
    crate::cell_refs::tes::grid_steps_finish(e);
    let slot = get_slot(e, this, x, y);
    let cell = cell_in(e, slot);
    if !cell.is_null() {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_2bd0,
            crate::cell_refs::cell_state::tes_object_cell_detach(
                e,
                crate::word_as(cell),
                crate::word_as(1u32)
            )
        );
        e.vcall(this.addr(), SLOT_CLEAR_ITEM, &args![x, y]);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x004b_a6b0,
        grid_cell_array_detach(Ptr<GridCellArray>, u32, u32)
    )]
}
