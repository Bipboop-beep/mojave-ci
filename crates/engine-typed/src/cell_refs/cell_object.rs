use super::cell_state::{LoadedCellData, NiTMap, TESObjectCELL};
use crate::cell_refs::cell_state::loaded_data;
use crate::cell_refs::cell_state::loaded_part;
use engine_core::prelude::*;
use engine_core::types::BSSimpleList;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESObjectREFR` (Xbox PDB), 0x68 bytes on the PC; offsets are the Xbox
    /// ones minus 0x10 (see the module notes). The `TESForm` base is the first
    /// 0x18 bytes.
    pub struct TESObjectREFR: 0x68 {
        /// Vtable pointer of the `TESChildCell` base.
        0x18 vfptrTESChildCell: u32,
        /// `pRandomSound` (Xbox PDB): `TESSound*`.
        0x1C pRandomSound: Ptr,
        /// `data` (Xbox PDB): the embedded [`OBJ_REFR`].
        0x20 data: Inline<OBJ_REFR>,
        /// `fRefScale` (Xbox PDB).
        0x3C fRefScale: f32,
        /// `pParentCell` (Xbox PDB): `TESObjectCELL*`.
        0x40 pParentCell: Ptr,
        /// `pLoadedData` (Xbox PDB): `LOADED_REF_DATA*`.
        0x64 pLoadedData: Ptr,
    }
}

layout! {
    /// `OBJ_REFR` (Xbox PDB), 0x1C bytes: the reference's base object,
    /// rotation and position (two `NiPoint3`).
    #[allow(non_camel_case_types)]
    pub struct OBJ_REFR: 0x1c {
        /// `pObjectReference` (Xbox PDB): `TESBoundObject*`.
        0x00 pObjectReference: Ptr,
        /// `Angle` (Xbox PDB), `NiPoint3`.
        0x04 AngleX: f32,
        0x08 AngleY: f32,
        0x0C AngleZ: f32,
        /// `Location` (Xbox PDB), `NiPoint3`.
        0x10 LocationX: f32,
        0x14 LocationY: f32,
        0x18 LocationZ: f32,
    }
}

pub(crate) const LIST_PUSH_FRONT: u32 = 0x005a_e3d0;
/// `BSSimpleList` operations: remove the item whose address is passed, and
/// insert after a node; and `pop front` (removes the head).
pub(crate) const LIST_REMOVE_ITEM: u32 = 0x0090_5330;

/// Calls a list operation that takes the address of an item
/// (`BSSimpleList::AddHead`, `Remove`, `InsertAfter`): the game passes the
/// address of a local holding the item.
pub(crate) fn list_operation(e: &mut Engine, function: u32, list: Ptr, item: Ptr) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item.addr());
        e.call(function, &args![list, slot]);
    });
}

// Typed from 00545560
/// Adds the reference to the front of `ScriptedRefs`.
pub fn fn_00545560(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr<TESObjectREFR>) {
    let loaded = loaded_data(e, this);
    if !loaded.is_null() {
        let list = loaded_part(loaded, LoadedCellData::ScriptedRefs);
        list_operation(e, LIST_PUSH_FRONT, list, reference.cast());
    }
}

// Typed from 00545590
/// Removes the reference from `ScriptedRefs`.
pub fn fn_00545590(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr<TESObjectREFR>) {
    let loaded = loaded_data(e, this);
    if !loaded.is_null() {
        let list = loaded_part(loaded, LoadedCellData::ScriptedRefs);
        list_operation(e, LIST_REMOVE_ITEM, list, reference.cast());
    }
}

// Typed from 005456b0
/// Adds the reference to the front of `WaterRefs`.
pub fn fn_005456b0(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr<TESObjectREFR>) {
    let loaded = loaded_data(e, this);
    if !loaded.is_null() {
        let list = loaded_part(loaded, LoadedCellData::WaterRefs);
        list_operation(e, LIST_PUSH_FRONT, list, reference.cast());
    }
}

// Typed from 005456e0
/// Removes the reference from `WaterRefs`.
pub fn fn_005456e0(e: &mut Engine, this: Ptr<TESObjectCELL>, reference: Ptr<TESObjectREFR>) {
    let loaded = loaded_data(e, this);
    if !loaded.is_null() {
        let list = loaded_part(loaded, LoadedCellData::WaterRefs);
        list_operation(e, LIST_REMOVE_ITEM, list, reference.cast());
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0054_5560,
            fn_00545560(Ptr<TESObjectCELL>, Ptr<TESObjectREFR>)
        ),
        entry!(
            0x0054_5590,
            fn_00545590(Ptr<TESObjectCELL>, Ptr<TESObjectREFR>)
        ),
        entry!(
            0x0054_56b0,
            fn_005456b0(Ptr<TESObjectCELL>, Ptr<TESObjectREFR>)
        ),
        entry!(
            0x0054_56e0,
            fn_005456e0(Ptr<TESObjectCELL>, Ptr<TESObjectREFR>)
        ),
    ]
}
